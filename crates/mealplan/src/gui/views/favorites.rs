//! Favorites tab.

use eframe::egui;

use crate::gui::app::App;

/// Render the Favorites tab body.
pub fn view(app: &App, ui: &mut egui::Ui) {
    ui.heading("Favorites");
    match app.load_favorites() {
        Ok(favorites) if favorites.is_empty() => {
            ui.label("No favorites yet. Use the Favorite button on a meal in the Plan tab.");
        },
        Ok(favorites) => {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("favorites")
                    .num_columns(2)
                    .show(ui, |ui| {
                        for meal in &favorites {
                            ui.label(&meal.name);
                            ui.label(meal.slot.label());
                            ui.end_row();
                        }
                    });
            });
        },
        Err(e) => {
            ui.colored_label(egui::Color32::LIGHT_RED, format!("error: {e}"));
        },
    }
}
