//! `mealplan-gui` binary entry point.
//!
//! Constructs the native window and starts the egui event loop.

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([900.0_f32, 650.0_f32])
            .with_min_inner_size([700.0_f32, 500.0_f32])
            .with_title("Meal Planner"),
        ..Default::default()
    };
    eframe::run_native(
        "mealplan-gui",
        options,
        Box::new(|_cc| Ok(Box::new(mealplan::gui::MealPlanApp::default()))),
    )
}
