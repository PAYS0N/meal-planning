//! Shopping tab.

use eframe::egui;

use crate::error::MealError;
use crate::gui::app::App;

/// Render the Shopping tab body.
pub fn view(app: &App, ui: &mut egui::Ui) {
    ui.heading("Shopping list");
    match app.load_shopping() {
        Ok(items) if items.is_empty() => {
            ui.label("No items. Generate a plan first.");
        },
        Ok(items) => {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for item in &items {
                    ui.label(format!("{}: {} g", item.name, item.grams()));
                }
            });
        },
        Err(MealError::Plan(_)) => {
            ui.label("No plan yet. Generate one first.");
        },
        Err(e) => {
            ui.colored_label(egui::Color32::LIGHT_RED, format!("error: {e}"));
        },
    }
}
