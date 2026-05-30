//! Plan tab: list, generate, revise, favorite-from-meal.

use eframe::egui;

use crate::error::MealError;
use crate::food::Meal;
use crate::gui::app::App;
use crate::gui::task;
use crate::guidelines::{GuidelineReport, Nutrient, Status};
use crate::plan::{self, DayPlan, WeekPlan};
use crate::profile::Profile;
use crate::service;

/// Render the Plan tab body.
pub fn view(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    toolbar(app, ui, ctx);
    revise_window(app, ctx);
    ui.separator();
    let plan = app.load_plan();
    let profile = app.load_profile();
    render_body(app, ui, &plan, &profile);
}

/// Generate / Revise buttons and busy indicator.
fn toolbar(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.horizontal(|ui| {
        ui.add_enabled_ui(!app.busy, |ui| {
            if ui.button("Generate").clicked() {
                dispatch_generate(app, ctx);
            }
            if ui.button("Revise").clicked() {
                app.revise_modal_open = true;
            }
        });
        if app.busy {
            ui.spinner();
            ui.label("generating…");
        }
    });
}

/// Spawn a generate worker and arm the app for polling.
fn dispatch_generate(app: &mut App, ctx: &egui::Context) {
    let rx = task::spawn_generate(
        ctx.clone(),
        app.state_path.clone(),
        app.ideator_kind.clone(),
        app.prompts_dir.clone(),
    );
    app.worker_rx = Some(rx);
    app.busy = true;
}

/// Spawn a revise worker with the current feedback and close the modal.
fn dispatch_revise(app: &mut App, ctx: &egui::Context) {
    let rx = task::spawn_revise(
        ctx.clone(),
        app.state_path.clone(),
        app.ideator_kind.clone(),
        app.prompts_dir.clone(),
        app.revise_feedback.clone(),
    );
    app.worker_rx = Some(rx);
    app.busy = true;
    app.revise_feedback.clear();
    app.revise_modal_open = false;
}

/// Modal for entering revise feedback.
fn revise_window(app: &mut App, ctx: &egui::Context) {
    let mut open = app.revise_modal_open;
    if !open {
        return;
    }
    let mut submit_clicked = false;
    egui::Window::new("Revise plan")
        .open(&mut open)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label("Feedback");
            ui.add_sized(
                [320.0, 80.0],
                egui::TextEdit::multiline(&mut app.revise_feedback),
            );
            if ui.button("Submit").clicked() && !app.revise_feedback.trim().is_empty() {
                submit_clicked = true;
            }
        });
    app.revise_modal_open = open;
    if submit_clicked {
        dispatch_revise(app, ctx);
    }
}

/// Render the plan body or an appropriate empty / error state.
fn render_body(
    app: &mut App,
    ui: &mut egui::Ui,
    plan: &Result<WeekPlan, MealError>,
    profile: &Result<Profile, MealError>,
) {
    let week = match plan {
        Ok(w) => w,
        Err(MealError::Plan(_)) => {
            ui.label("No plan yet. Click Generate to make one.");
            return;
        },
        Err(e) => {
            ui.colored_label(egui::Color32::LIGHT_RED, format!("error: {e}"));
            return;
        },
    };
    let reports = profile.as_ref().ok().map(|p| plan::report(p, week));
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (idx, day) in week.days.iter().enumerate() {
            let report = reports.as_ref().and_then(|rs| rs.get(idx));
            day_section(app, ui, idx, day, report);
        }
    });
}

/// One collapsible day section with its meal rows and status line.
fn day_section(
    app: &mut App,
    ui: &mut egui::Ui,
    day_idx: usize,
    day: &DayPlan,
    report: Option<&GuidelineReport>,
) {
    let header = day_header(day_idx, report);
    egui::CollapsingHeader::new(header)
        .default_open(day_idx == 0)
        .show(ui, |ui| {
            if let Some(r) = report {
                ui.label(status_line(r));
            }
            for (slot_idx, meal) in day.meals.iter().enumerate() {
                meal_row(app, ui, day_idx, slot_idx, meal);
            }
        });
}

/// The collapsible-header line for a day.
fn day_header(day_idx: usize, report: Option<&GuidelineReport>) -> String {
    report.map_or_else(
        || format!("day {}: (no profile, no targets)", day_idx + 1),
        |r| {
            format!(
                "day {}: {} kcal (target {}); score {}",
                day_idx + 1,
                r.energy.get(),
                r.energy_target.get(),
                r.score,
            )
        },
    )
}

/// Single-line status of a day's nutrient evaluation.
fn status_line(r: &GuidelineReport) -> String {
    let mut parts = String::new();
    for item in &r.items {
        if !parts.is_empty() {
            parts.push(' ');
        }
        parts.push_str(nutrient_label(item.nutrient));
        parts.push('=');
        parts.push_str(status_label(item.status));
    }
    parts
}

/// Render a single meal row with a Favorite button.
fn meal_row(app: &mut App, ui: &mut egui::Ui, day: usize, slot_idx: usize, meal: &Meal) {
    ui.horizontal(|ui| {
        ui.label(meal.slot.label());
        ui.label(&meal.name);
        ui.label(format!("{} kcal", meal.energy().get()));
        if ui.button("Favorite").clicked() {
            match service::add_favorite(&app.store(), day, slot_idx) {
                Ok(_) => app.last_error = None,
                Err(e) => app.report(&e),
            }
        }
    });
}

/// Label for a nutrient.
const fn nutrient_label(n: Nutrient) -> &'static str {
    match n {
        Nutrient::Protein => "protein",
        Nutrient::Fat => "fat",
        Nutrient::Carbs => "carbs",
        Nutrient::Fiber => "fiber",
        Nutrient::Sodium => "sodium",
    }
}

/// Label for a status.
const fn status_label(s: Status) -> &'static str {
    match s {
        Status::Below => "below",
        Status::Within => "within",
        Status::Above => "above",
    }
}
