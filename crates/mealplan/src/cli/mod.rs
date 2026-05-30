//! Desktop GUI front-end for the meal planner.
//!
//! Entry point is `MealPlanApp`, an `eframe::App` implementor.
//! Tab rendering is handled by the private `tabs` submodule;
//! shared state and widget helpers live in the private `widgets` submodule.

#[path = "handlers.rs"]
mod tabs;
#[path = "render.rs"]
mod widgets;

use eframe::egui;

/// Currently visible tab in the main window.
#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub(in crate::gui) enum Tab {
    /// Profile management form.
    #[default]
    Profile,
    /// Weekly meal plan view.
    Plan,
    /// Saved favourite meals.
    Favorites,
    /// Aggregated shopping list.
    Shopping,
}

/// Root egui application struct.
pub struct MealPlanApp {
    /// All mutable GUI state.
    state: widgets::GuiState,
}

impl Default for MealPlanApp {
    /// Creates the app, loading persisted state from the default store path.
    fn default() -> Self {
        Self {
            state: widgets::GuiState::new(),
        }
    }
}

impl eframe::App for MealPlanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("tab_bar").show(ctx, |ui| {
            render_tab_bar(ui, &mut self.state.tab);
        });
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            widgets::render_status_bar(
                ui,
                self.state.status.as_deref(),
                self.state.status_is_error,
            );
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            render_active_tab(ui, &mut self.state);
        });
    }
}

/// Renders the horizontal tab selector bar.
fn render_tab_bar(ui: &mut egui::Ui, current: &mut Tab) {
    ui.horizontal(|ui| {
        ui.selectable_value(current, Tab::Profile, "Profile");
        ui.selectable_value(current, Tab::Plan, "Plan");
        ui.selectable_value(current, Tab::Favorites, "Favorites");
        ui.selectable_value(current, Tab::Shopping, "Shopping");
    });
}

/// Dispatches the central panel to the active tab.
fn render_active_tab(ui: &mut egui::Ui, state: &mut widgets::GuiState) {
    match state.tab {
        Tab::Profile => tabs::render_profile_tab(ui, state),
        Tab::Plan => tabs::render_plan_tab(ui, state),
        Tab::Favorites => tabs::render_favorites_tab(ui, state),
        Tab::Shopping => tabs::render_shopping_tab(ui, state),
    }
}
