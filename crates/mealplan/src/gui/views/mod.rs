//! Top-level view dispatch and the tab bar.

mod favorites;
mod plan;
mod profile;
mod shopping;

use eframe::egui;

use super::app::App;

/// The four top-level tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Profile view + editor.
    Profile,
    /// Plan view + generate/revise.
    Plan,
    /// Favorites list.
    Favorites,
    /// Shopping list.
    Shopping,
}

/// Render the top-row tab selector. Disabled while a worker is busy.
pub fn tab_bar(ui: &mut egui::Ui, tab: &mut Tab, busy: bool) {
    ui.add_enabled_ui(!busy, |ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(tab, Tab::Profile, "Profile");
            ui.selectable_value(tab, Tab::Plan, "Plan");
            ui.selectable_value(tab, Tab::Favorites, "Favorites");
            ui.selectable_value(tab, Tab::Shopping, "Shopping");
        });
    });
}

/// Render the body for the selected tab.
pub fn draw(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    match app.tab {
        Tab::Profile => profile::view(app, ui, ctx),
        Tab::Plan => plan::view(app, ui, ctx),
        Tab::Favorites => favorites::view(app, ui),
        Tab::Shopping => shopping::view(app, ui),
    }
}
