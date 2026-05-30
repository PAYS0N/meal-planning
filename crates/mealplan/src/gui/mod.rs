//! Native desktop GUI for the meal planner.
//!
//! Mirrors the CLI's surface: profile management, plan
//! generate/show/revise, favorite add/list, and shopping list. Backed by
//! the same [`crate::service`] facade and [`crate::store::JsonFileStore`]
//! the CLI uses; the GUI is a thin egui front-end.
//!
//! Architectural invariants:
//!
//! - No floating-point arithmetic anywhere — only `f32` *literals* are
//!   passed to egui APIs. Layout uses egui's helpers (`columns`,
//!   `add_sized`, `Grid`) rather than computed sizes.
//! - Long-running ideator calls (`generate`, `revise`) run on a background
//!   thread; the UI polls a channel each frame. Other service calls are
//!   fast and run synchronously on the UI thread.
//! - The GUI shares the JSON state file with the CLI. Running both
//!   simultaneously can race on writes; out of scope here.

mod app;
mod config;
mod task;
mod views;

use std::path::PathBuf;

pub use app::App;
pub use config::Cli;

use crate::error::MealError;

/// Configuration for a GUI session, mirroring the CLI globals.
#[derive(Debug, Clone)]
pub struct Config {
    /// Path to the JSON state file.
    pub state_path: PathBuf,
    /// Ideator backend identifier (`fixed` or `agent`).
    pub ideator_kind: String,
    /// Prompts directory holding `meal-ideator.md`.
    pub prompts_dir: String,
}

/// Launch the GUI event loop until the window closes.
///
/// # Errors
///
/// [`MealError::Ideator`] for window/backend creation or runtime failures
/// reported by `eframe`.
pub fn run(cfg: Config) -> Result<(), MealError> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "mealplan",
        native_options,
        Box::new(move |_cc| {
            let app: Box<dyn eframe::App> = Box::new(App::new(cfg));
            Ok(app)
        }),
    )
    .map_err(|e| MealError::Ideator(format!("gui: {e}")))
}
