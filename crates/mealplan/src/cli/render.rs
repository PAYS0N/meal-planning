//! Application state and shared GUI widget helpers.
//!
//! [`GuiState`] holds all mutable runtime state for the meal-planner GUI.
//! Free-standing helpers (`render_status_bar`, `split_csv`) are consumed
//! by multiple tab modules.

use eframe::egui;

use crate::food::Meal;
use crate::ideator::{AnyIdeator, FixedIdeator, SubprocessIdeator};
use crate::plan::WeekPlan;
use crate::profile::{Activity, Sex};
use crate::service;
use crate::shopping::ShoppingItem;
use crate::store::JsonFileStore;

use super::Tab;

/// Resolve the meal-ideator prompt file: `$MEALPLAN_PROMPTS_DIR/meal-ideator.md`
/// or `prompts/meal-ideator.md` relative to the working directory.
fn ideator_prompt_path() -> std::path::PathBuf {
    std::env::var("MEALPLAN_PROMPTS_DIR")
        .map_or_else(
            |_| std::path::PathBuf::from("prompts"),
            std::path::PathBuf::from,
        )
        .join("meal-ideator.md")
}

/// Build the active ideator.
///
/// Uses `SubprocessIdeator` when `CTX_AGENT_CMD` is set and the prompt file
/// is readable; falls back to the deterministic `FixedIdeator` otherwise.
fn build_ideator() -> AnyIdeator {
    std::env::var("CTX_AGENT_CMD").map_or(AnyIdeator::Fixed(FixedIdeator), |cmd| {
        std::fs::read_to_string(ideator_prompt_path())
            .map_or(AnyIdeator::Fixed(FixedIdeator), |prompt| {
                AnyIdeator::Subprocess(SubprocessIdeator::new(cmd, prompt))
            })
    })
}

/// All mutable runtime state for the meal-planner window.
pub(in crate::gui) struct GuiState {
    /// Currently visible tab.
    pub(in crate::gui) tab: Tab,
    /// Persistent JSON-file store.
    pub(in crate::gui) store: JsonFileStore,
    /// Active meal ideator.
    pub(in crate::gui) ideator: AnyIdeator,
    /// Last status line text (`None` = hidden).
    pub(in crate::gui) status: Option<String>,
    /// `true` when the status is an error (shown red).
    pub(in crate::gui) status_is_error: bool,
    /// Profile form: age (text buffer).
    pub(in crate::gui) prof_age: String,
    /// Profile form: weight in kg (text buffer).
    pub(in crate::gui) prof_weight: String,
    /// Profile form: height in cm (text buffer).
    pub(in crate::gui) prof_height: String,
    /// Profile form: selected sex.
    pub(in crate::gui) prof_sex: Sex,
    /// Profile form: selected activity level.
    pub(in crate::gui) prof_activity: Activity,
    /// Profile form: allergies, comma-separated (text buffer).
    pub(in crate::gui) prof_allergies: String,
    /// Profile form: dietary restrictions, comma-separated (text buffer).
    pub(in crate::gui) prof_restrictions: String,
    /// Most recently generated or loaded plan.
    pub(in crate::gui) plan: Option<WeekPlan>,
    /// Plan tab: free-text revision feedback.
    pub(in crate::gui) revision_feedback: String,
    /// Favorites tab: cached list of saved favorite meals.
    pub(in crate::gui) favorites: Vec<Meal>,
    /// Shopping tab: cached aggregated shopping list.
    pub(in crate::gui) shopping: Vec<ShoppingItem>,
}

impl GuiState {
    /// Constructs state and pre-loads persisted profile and plan.
    pub(in crate::gui) fn new() -> Self {
        let mut s = Self {
            tab: Tab::default(),
            store: JsonFileStore::default(),
            ideator: build_ideator(),
            status: None,
            status_is_error: false,
            prof_age: String::new(),
            prof_weight: String::new(),
            prof_height: String::new(),
            prof_sex: Sex::Male,
            prof_activity: Activity::Moderate,
            prof_allergies: String::new(),
            prof_restrictions: String::new(),
            plan: None,
            revision_feedback: String::new(),
            favorites: Vec::new(),
            shopping: Vec::new(),
        };
        s.load_profile_from_store();
        s.load_plan_from_store();
        s
    }

    /// Sets a success message in the status bar.
    pub(in crate::gui) fn set_status_ok(&mut self, msg: &str) {
        self.status = Some(msg.to_owned());
        self.status_is_error = false;
    }

    /// Sets an error message in the status bar.
    pub(in crate::gui) fn set_status_err(&mut self, msg: &str) {
        self.status = Some(msg.to_owned());
        self.status_is_error = true;
    }

    /// Populates the profile text buffers from the persisted profile, if any.
    fn load_profile_from_store(&mut self) {
        if let Ok(p) = service::get_profile(&self.store) {
            self.prof_age = p.age_years.to_string();
            self.prof_weight = p.weight_kg.to_string();
            self.prof_height = p.height_cm.to_string();
            self.prof_sex = p.sex;
            self.prof_activity = p.activity;
            self.prof_allergies = p.allergies.join(", ");
            self.prof_restrictions = p.restrictions.join(", ");
        }
    }

    /// Loads the most recent plan from the store, if one exists.
    fn load_plan_from_store(&mut self) {
        if let Ok(plan) = service::latest_plan(&self.store) {
            self.plan = Some(plan);
        }
    }
}

/// Renders the status bar: green for success, red for error.
pub(in crate::gui) fn render_status_bar(ui: &mut egui::Ui, msg: Option<&str>, is_error: bool) {
    match msg {
        None => {
            ui.label("");
        },
        Some(text) => {
            let color = status_color(is_error);
            ui.label(egui::RichText::new(text).color(color));
        },
    }
}

/// Returns the appropriate display color for a status message.
const fn status_color(is_error: bool) -> egui::Color32 {
    if is_error {
        egui::Color32::from_rgb(200, 60, 60)
    } else {
        egui::Color32::from_rgb(60, 160, 60)
    }
}

/// Splits `s` on commas, trimming whitespace and discarding empty parts.
pub(in crate::gui) fn split_csv(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}
