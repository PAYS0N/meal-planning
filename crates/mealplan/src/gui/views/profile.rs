//! Profile tab: show / create / edit.

use eframe::egui;

use crate::cli;
use crate::error::MealError;
use crate::gui::app::{activity_label, sex_label, App, ProfileForm};
use crate::profile::Profile;
use crate::service;

/// Render the Profile tab body.
pub fn view(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    let current = app.load_profile();
    render_current(app, ui, &current);
    edit_window(app, ctx);
}

/// Dispatch on the current profile state to the appropriate body.
fn render_current(app: &mut App, ui: &mut egui::Ui, current: &Result<Profile, MealError>) {
    match current {
        Ok(p) => render_existing(app, ui, p),
        Err(MealError::NoProfile) => render_missing(app, ui),
        Err(e) => {
            ui.colored_label(egui::Color32::LIGHT_RED, format!("error: {e}"));
        },
    }
}

/// Render an existing profile with an "Edit" button.
fn render_existing(app: &mut App, ui: &mut egui::Ui, p: &Profile) {
    ui.heading("Profile");
    ui.label(format!(
        "age {} sex {} {}kg {}cm activity {}",
        p.age_years,
        sex_label(p.sex),
        p.weight_kg,
        p.height_cm,
        activity_label(p.activity),
    ));
    if !p.allergies.is_empty() {
        ui.label(format!("allergies: {}", p.allergies.join(", ")));
    }
    if !p.restrictions.is_empty() {
        ui.label(format!("restrictions: {}", p.restrictions.join(", ")));
    }
    if ui.button("Edit profile").clicked() {
        app.profile_draft = ProfileForm::from_profile(p);
        app.profile_editor_open = true;
    }
}

/// Render the empty state with a "Create profile" button.
fn render_missing(app: &mut App, ui: &mut egui::Ui) {
    ui.heading("No profile yet");
    ui.label("Create a profile to start planning meals.");
    if ui.button("Create profile").clicked() {
        app.profile_draft = ProfileForm::blank();
        app.profile_editor_open = true;
    }
}

/// Modal window for editing the profile.
fn edit_window(app: &mut App, ctx: &egui::Context) {
    let mut open = app.profile_editor_open;
    if !open {
        return;
    }
    let mut save_clicked = false;
    egui::Window::new("Edit profile")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            edit_form(ui, &mut app.profile_draft);
            ui.separator();
            if ui.button("Save").clicked() {
                save_clicked = true;
            }
        });
    app.profile_editor_open = open;
    if save_clicked {
        commit_or_report(app);
    }
}

/// Commit the form on Save; on success close the modal, on error report.
fn commit_or_report(app: &mut App) {
    match commit_profile(app) {
        Ok(()) => {
            app.profile_editor_open = false;
            app.last_error = None;
        },
        Err(e) => app.report(&e),
    }
}

/// Render the form widgets bound to `draft`.
fn edit_form(ui: &mut egui::Ui, draft: &mut ProfileForm) {
    egui::Grid::new("profile_form")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("age");
            ui.text_edit_singleline(&mut draft.age);
            ui.end_row();
            ui.label("sex");
            sex_picker(ui, &mut draft.sex);
            ui.end_row();
            ui.label("weight (kg)");
            ui.text_edit_singleline(&mut draft.weight_kg);
            ui.end_row();
            ui.label("height (cm)");
            ui.text_edit_singleline(&mut draft.height_cm);
            ui.end_row();
            ui.label("activity");
            activity_picker(ui, &mut draft.activity);
            ui.end_row();
            ui.label("allergies");
            ui.text_edit_singleline(&mut draft.allergies);
            ui.end_row();
            ui.label("restrictions");
            ui.text_edit_singleline(&mut draft.restrictions);
            ui.end_row();
        });
}

/// Toggle buttons for sex.
fn sex_picker(ui: &mut egui::Ui, sex: &mut String) {
    ui.horizontal(|ui| {
        for option in ["male", "female"] {
            if ui
                .selectable_label(sex.as_str() == option, option)
                .clicked()
            {
                option.clone_into(sex);
            }
        }
    });
}

/// Toggle buttons for activity.
fn activity_picker(ui: &mut egui::Ui, activity: &mut String) {
    ui.horizontal_wrapped(|ui| {
        for option in ["sedentary", "light", "moderate", "active", "very-active"] {
            if ui
                .selectable_label(activity.as_str() == option, option)
                .clicked()
            {
                option.clone_into(activity);
            }
        }
    });
}

/// Parse the draft into a [`Profile`] and persist it.
fn commit_profile(app: &App) -> Result<(), MealError> {
    let profile = build_from_draft(&app.profile_draft)?;
    service::set_profile(&app.store(), profile)
}

/// Parse a [`ProfileForm`] into a validated [`Profile`].
fn build_from_draft(draft: &ProfileForm) -> Result<Profile, MealError> {
    let age = parse_field(&draft.age, "age")?;
    let weight = parse_field(&draft.weight_kg, "weight")?;
    let height = parse_field(&draft.height_cm, "height")?;
    let sex = cli::parse_sex(&draft.sex)?;
    let activity = cli::parse_activity(&draft.activity)?;
    let allergies = split_terms(&draft.allergies);
    let restrictions = split_terms(&draft.restrictions);
    Profile::new(
        age,
        sex,
        weight,
        height,
        activity,
        &allergies,
        &restrictions,
    )
}

/// Parse `text` into `T`, wrapping any parse error as [`MealError::Profile`].
fn parse_field<T>(text: &str, field: &str) -> Result<T, MealError>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    text.trim()
        .parse::<T>()
        .map_err(|e| MealError::Profile(format!("{field}: {e}")))
}

/// Split a comma-separated list into trimmed non-empty terms.
fn split_terms(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}
