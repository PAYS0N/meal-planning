//! Per-tab render and action functions for the meal-planner GUI.
// rationale: four tab render groups; every function is within the 30-line soft limit

use eframe::egui;

use crate::profile::{Activity, Profile, Sex};
use crate::service;

use super::widgets::{split_csv, GuiState};

// ── Profile tab ─────────────────────────────────────────────────────────────

/// Entry point for the Profile tab.
pub(super) fn render_profile_tab(ui: &mut egui::Ui, state: &mut GuiState) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        render_profile_form(ui, state);
    });
}

/// Lays out the profile form grid and save button.
fn render_profile_form(ui: &mut egui::Ui, state: &mut GuiState) {
    egui::Grid::new("profile_grid")
        .num_columns(2)
        .spacing([40.0, 8.0])
        .show(ui, |ui| {
            render_profile_fields(ui, state);
        });
    ui.add_space(12.0);
    if ui.button("Save Profile").clicked() {
        handle_save_profile(state);
    }
}

/// Renders each label/input row inside the profile grid.
fn render_profile_fields(ui: &mut egui::Ui, state: &mut GuiState) {
    render_numeric_row(ui, "Age (years):", &mut state.prof_age);
    render_numeric_row(ui, "Weight (kg):", &mut state.prof_weight);
    render_numeric_row(ui, "Height (cm):", &mut state.prof_height);
    render_sex_row(ui, state);
    render_activity_row(ui, state);
    render_text_row(
        ui,
        "Allergies (comma-separated):",
        &mut state.prof_allergies,
    );
    render_text_row(
        ui,
        "Restrictions (comma-separated):",
        &mut state.prof_restrictions,
    );
}

/// Renders a label + single-line text-edit row in the profile grid.
fn render_numeric_row(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.label(label);
    ui.text_edit_singleline(value);
    ui.end_row();
}

/// Renders a label + full-width text-edit row in the profile grid.
fn render_text_row(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.label(label);
    ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY));
    ui.end_row();
}

/// Renders the Sex combo-box row in the profile grid.
fn render_sex_row(ui: &mut egui::Ui, state: &mut GuiState) {
    ui.label("Sex:");
    egui::ComboBox::from_id_salt("sex_combo")
        .selected_text(state.prof_sex.as_str())
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut state.prof_sex, Sex::Male, "Male");
            ui.selectable_value(&mut state.prof_sex, Sex::Female, "Female");
        });
    ui.end_row();
}

/// Renders the Activity combo-box row in the profile grid.
fn render_activity_row(ui: &mut egui::Ui, state: &mut GuiState) {
    ui.label("Activity:");
    egui::ComboBox::from_id_salt("activity_combo")
        .selected_text(state.prof_activity.as_str())
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut state.prof_activity, Activity::Sedentary, "Sedentary");
            ui.selectable_value(&mut state.prof_activity, Activity::Light, "Light");
            ui.selectable_value(&mut state.prof_activity, Activity::Moderate, "Moderate");
            ui.selectable_value(&mut state.prof_activity, Activity::Active, "Active");
            ui.selectable_value(
                &mut state.prof_activity,
                Activity::VeryActive,
                "Very Active",
            );
        });
    ui.end_row();
}

/// Parses the profile form text buffers into a validated `Profile`.
fn parse_profile(state: &GuiState) -> Result<Profile, String> {
    let age = state
        .prof_age
        .trim()
        .parse::<u32>()
        .map_err(|_| "Age must be a whole number.".to_owned())?;
    let weight = state
        .prof_weight
        .trim()
        .parse::<i64>()
        .map_err(|_| "Weight must be a whole number (kg).".to_owned())?;
    let height = state
        .prof_height
        .trim()
        .parse::<i64>()
        .map_err(|_| "Height must be a whole number (cm).".to_owned())?;
    Profile::new(
        age,
        state.prof_sex,
        weight,
        height,
        state.prof_activity,
        &split_csv(&state.prof_allergies),
        &split_csv(&state.prof_restrictions),
    )
    .map_err(|e| e.to_string())
}

/// Saves the current profile form values to the store.
fn handle_save_profile(state: &mut GuiState) {
    match parse_profile(state) {
        Ok(profile) => match service::set_profile(&state.store, profile) {
            Ok(()) => state.set_status_ok("Profile saved."),
            Err(e) => state.set_status_err(&e.to_string()),
        },
        Err(msg) => state.set_status_err(&msg),
    }
}

// ── Plan tab ─────────────────────────────────────────────────────────────────

/// Entry point for the Plan tab.
pub(super) fn render_plan_tab(ui: &mut egui::Ui, state: &mut GuiState) {
    render_plan_actions(ui, state);
    ui.separator();
    match state.plan.clone() {
        None => {
            ui.label("No plan yet — click \"Generate New Plan\".");
        },
        Some(plan) => render_plan_grid(ui, &plan),
    }
}

/// Renders the action row: generate button, feedback input, revise button.
fn render_plan_actions(ui: &mut egui::Ui, state: &mut GuiState) {
    ui.horizontal(|ui| {
        if ui.button("Generate New Plan").clicked() {
            handle_generate(state);
        }
        ui.label("Feedback:");
        ui.text_edit_singleline(&mut state.revision_feedback);
        if ui.button("Revise Plan").clicked() {
            handle_revise(state);
        }
    });
}

/// Renders the 7-column scrollable plan grid.
fn render_plan_grid(ui: &mut egui::Ui, plan: &crate::plan::WeekPlan) {
    egui::ScrollArea::both().show(ui, |ui| {
        ui.columns(7, |cols| {
            for (idx, day) in plan.days.iter().enumerate() {
                if let Some(col) = cols.get_mut(idx) {
                    render_day_column(col, day, idx);
                }
            }
        });
    });
}

/// Renders one day column: header name then each meal card.
fn render_day_column(ui: &mut egui::Ui, day: &crate::plan::DayPlan, idx: usize) {
    const NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let name = NAMES.get(idx).copied().unwrap_or("?");
    ui.strong(name);
    for meal in &day.meals {
        render_meal_card(ui, meal);
    }
}

/// Renders a single meal as slot name + meal name with spacing.
fn render_meal_card(ui: &mut egui::Ui, meal: &crate::food::Meal) {
    ui.label(egui::RichText::new(meal.slot.as_str()).italics());
    ui.label(&meal.name);
    ui.add_space(4.0);
}

/// Calls the service to generate a new plan and stores it in state.
fn handle_generate(state: &mut GuiState) {
    match service::generate(&state.store, &state.ideator) {
        Ok(plan) => {
            state.plan = Some(plan);
            state.set_status_ok("Plan generated.");
        },
        Err(e) => state.set_status_err(&e.to_string()),
    }
}

/// Calls the service to revise the current plan from feedback.
fn handle_revise(state: &mut GuiState) {
    let feedback = state.revision_feedback.trim().to_owned();
    match service::revise(&state.store, &state.ideator, &feedback) {
        Ok(plan) => {
            state.plan = Some(plan);
            state.revision_feedback.clear();
            state.set_status_ok("Plan revised.");
        },
        Err(e) => state.set_status_err(&e.to_string()),
    }
}

// ── Favorites tab ─────────────────────────────────────────────────────────────

/// Entry point for the Favorites tab.
pub(super) fn render_favorites_tab(ui: &mut egui::Ui, state: &mut GuiState) {
    if ui.button("Refresh Favorites").clicked() {
        handle_refresh_favorites(state);
    }
    ui.separator();
    if state.favorites.is_empty() {
        ui.label("No favorites saved yet.");
        return;
    }
    let meals = state.favorites.clone();
    egui::ScrollArea::vertical().show(ui, |ui| {
        for meal in &meals {
            render_favorite_row(ui, meal);
        }
    });
}

/// Renders one favorite meal row: colored bullet, name, and slot label.
fn render_favorite_row(ui: &mut egui::Ui, meal: &crate::food::Meal) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("\u{25CF}").color(egui::Color32::GOLD));
        ui.label(&meal.name);
        ui.label(
            egui::RichText::new(meal.slot.as_str())
                .small()
                .color(egui::Color32::GRAY),
        );
    });
}

/// Loads favorites from the store and caches them in state.
fn handle_refresh_favorites(state: &mut GuiState) {
    match service::favorites(&state.store) {
        Ok(favs) => {
            state.favorites = favs;
            state.set_status_ok("Favorites loaded.");
        },
        Err(e) => state.set_status_err(&e.to_string()),
    }
}

// ── Shopping tab ─────────────────────────────────────────────────────────────

/// Entry point for the Shopping List tab.
pub(super) fn render_shopping_tab(ui: &mut egui::Ui, state: &mut GuiState) {
    if ui.button("Refresh Shopping List").clicked() {
        handle_refresh_shopping(state);
    }
    ui.separator();
    if state.shopping.is_empty() {
        ui.label("No shopping list yet — generate a plan first.");
        return;
    }
    let items = state.shopping.clone();
    egui::ScrollArea::vertical().show(ui, |ui| {
        render_shopping_grid(ui, &items);
    });
}

/// Renders the two-column striped shopping grid.
fn render_shopping_grid(ui: &mut egui::Ui, items: &[crate::shopping::ShoppingItem]) {
    egui::Grid::new("shopping_grid")
        .num_columns(2)
        .striped(true)
        .show(ui, |ui| {
            render_shopping_header(ui);
            for item in items {
                render_shopping_row(ui, item);
            }
        });
}

/// Renders the bold header row of the shopping grid.
fn render_shopping_header(ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Ingredient").strong());
    ui.label(egui::RichText::new("Amount").strong());
    ui.end_row();
}

/// Renders one ingredient row: name and rounded gram quantity.
fn render_shopping_row(ui: &mut egui::Ui, item: &crate::shopping::ShoppingItem) {
    ui.label(&item.name);
    ui.label(format!("{} g", item.grams()));
    ui.end_row();
}

/// Loads the shopping list from the store and caches it in state.
fn handle_refresh_shopping(state: &mut GuiState) {
    match service::shopping_list(&state.store) {
        Ok(items) => {
            state.shopping = items;
            state.set_status_ok("Shopping list loaded.");
        },
        Err(e) => state.set_status_err(&e.to_string()),
    }
}
