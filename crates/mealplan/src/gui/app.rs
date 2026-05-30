//! The eframe application: state container and frame dispatcher.
//!
//! Holds the shared session config (state path, ideator, prompts), the
//! current tab, modal-draft state, and the worker-channel handle used by
//! `task::spawn_*`. Per-frame rendering delegates to the `views::*`
//! modules.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use eframe::egui;

use crate::error::MealError;
use crate::food::Meal;
use crate::plan::WeekPlan;
use crate::profile::{Activity, Profile, Sex};
use crate::service;
use crate::shopping::ShoppingItem;
use crate::store::JsonFileStore;

use super::task::WorkerMsg;
use super::views::{self, Tab};
use super::Config;

/// String-typed mirror of profile fields, edited via `TextEdit`.
#[derive(Debug, Default, Clone)]
pub struct ProfileForm {
    /// Age (whole years), as text.
    pub age: String,
    /// `male` or `female`.
    pub sex: String,
    /// Weight (whole kilograms), as text.
    pub weight_kg: String,
    /// Height (whole centimetres), as text.
    pub height_cm: String,
    /// One of sedentary|light|moderate|active|very-active.
    pub activity: String,
    /// Allergies, comma-separated.
    pub allergies: String,
    /// Restrictions, comma-separated.
    pub restrictions: String,
}

impl ProfileForm {
    /// Build a blank form with sensible default selectors.
    #[must_use]
    pub fn blank() -> Self {
        Self {
            sex: "male".to_owned(),
            activity: "moderate".to_owned(),
            ..Self::default()
        }
    }

    /// Populate the form from an existing profile.
    #[must_use]
    pub fn from_profile(p: &Profile) -> Self {
        Self {
            age: p.age_years.to_string(),
            sex: sex_label(p.sex).to_owned(),
            weight_kg: p.weight_kg.to_string(),
            height_cm: p.height_cm.to_string(),
            activity: activity_label(p.activity).to_owned(),
            allergies: p.allergies.join(", "),
            restrictions: p.restrictions.join(", "),
        }
    }
}

/// Lowercase label for a sex enum.
#[must_use]
pub const fn sex_label(s: Sex) -> &'static str {
    match s {
        Sex::Male => "male",
        Sex::Female => "female",
    }
}

/// Lowercase label for an activity enum.
#[must_use]
pub const fn activity_label(a: Activity) -> &'static str {
    match a {
        Activity::Sedentary => "sedentary",
        Activity::Light => "light",
        Activity::Moderate => "moderate",
        Activity::Active => "active",
        Activity::VeryActive => "very-active",
    }
}

/// The application state.
pub struct App {
    /// Path to the JSON state file.
    pub(crate) state_path: PathBuf,
    /// Ideator backend identifier.
    pub(crate) ideator_kind: String,
    /// Prompts directory.
    pub(crate) prompts_dir: String,
    /// Currently selected tab.
    pub(crate) tab: Tab,
    /// True while a background job is in flight.
    pub(crate) busy: bool,
    /// Pending background result, if any.
    pub(crate) worker_rx: Option<Receiver<WorkerMsg>>,
    /// Last surfaced error, shown as a banner.
    pub(crate) last_error: Option<String>,
    /// Draft of the profile editor.
    pub(crate) profile_draft: ProfileForm,
    /// Whether the profile-edit modal is open.
    pub(crate) profile_editor_open: bool,
    /// Whether the revise modal is open.
    pub(crate) revise_modal_open: bool,
    /// Feedback text for revise.
    pub(crate) revise_feedback: String,
}

impl App {
    /// Construct from configuration.
    #[must_use]
    pub fn new(cfg: Config) -> Self {
        Self {
            state_path: cfg.state_path,
            ideator_kind: cfg.ideator_kind,
            prompts_dir: cfg.prompts_dir,
            tab: Tab::Profile,
            busy: false,
            worker_rx: None,
            last_error: None,
            profile_draft: ProfileForm::blank(),
            profile_editor_open: false,
            revise_modal_open: false,
            revise_feedback: String::new(),
        }
    }

    /// A fresh JSON file store backed by this app's state path.
    pub(crate) fn store(&self) -> JsonFileStore {
        JsonFileStore::new(self.state_path.clone())
    }

    /// Load the current profile, or [`MealError::NoProfile`].
    pub(crate) fn load_profile(&self) -> Result<Profile, MealError> {
        service::get_profile(&self.store())
    }

    /// Load the latest plan, or [`MealError::Plan`] if none.
    pub(crate) fn load_plan(&self) -> Result<WeekPlan, MealError> {
        service::latest_plan(&self.store())
    }

    /// Load all saved favorites.
    pub(crate) fn load_favorites(&self) -> Result<Vec<Meal>, MealError> {
        service::favorites(&self.store())
    }

    /// Load the shopping list for the latest plan.
    pub(crate) fn load_shopping(&self) -> Result<Vec<ShoppingItem>, MealError> {
        service::shopping_list(&self.store())
    }

    /// Record `err` for display in the error banner.
    pub(crate) fn report(&mut self, err: &MealError) {
        self.last_error = Some(err.to_string());
    }

    /// Drain a pending worker reply, if any, and update busy/error state.
    fn poll_worker(&mut self) {
        let Some(rx) = self.worker_rx.as_ref() else {
            return;
        };
        let Ok(msg) = rx.try_recv() else {
            return;
        };
        self.worker_rx = None;
        self.busy = false;
        let WorkerMsg::PlanReady(result) = msg;
        match result {
            Ok(_) => self.last_error = None,
            Err(e) => self.report(&e),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker();
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            views::tab_bar(ui, &mut self.tab, self.busy);
        });
        let err = self.last_error.clone();
        if let Some(text) = err {
            egui::TopBottomPanel::top("error").show(ctx, |ui| {
                ui.colored_label(egui::Color32::LIGHT_RED, text);
            });
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            views::draw(self, ui, ctx);
        });
    }
}
