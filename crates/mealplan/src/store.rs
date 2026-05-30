//! Persistence seam.
//!
//! The core never assumes a filesystem: it operates on [`AppState`]
//! through the [`Store`] trait. [`JsonFileStore`] is the real local-file
//! implementation; [`MemStore`] is the in-memory one used by tests.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::MealError;
use crate::food::Meal;
use crate::plan::WeekPlan;
use crate::profile::Profile;

/// The complete persisted document.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppState {
    /// The user's profile, once set.
    pub profile: Option<Profile>,
    /// Saved favorite meals.
    pub favorites: Vec<Meal>,
    /// Saved plans (most recent last).
    pub plans: Vec<WeekPlan>,
}

/// Load and save the whole application state atomically per call.
pub trait Store {
    /// Load state, or [`AppState::default`] when none exists yet.
    ///
    /// # Errors
    ///
    /// [`MealError::Store`] on IO failure; [`MealError::Codec`] on a
    /// corrupt document.
    fn load(&self) -> Result<AppState, MealError>;

    /// Persist `state`, replacing any prior document.
    ///
    /// # Errors
    ///
    /// [`MealError::Store`] on IO failure; [`MealError::Codec`] on
    /// serialization failure.
    fn save(&self, state: &AppState) -> Result<(), MealError>;
}

/// JSON file at a fixed path.
#[derive(Debug, Clone)]
pub struct JsonFileStore {
    /// Absolute or relative path to the state file.
    path: PathBuf,
}

impl JsonFileStore {
    /// Use the state file at `path`.
    #[must_use]
    pub const fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

/// Resolves the default data-file path.
///
/// Uses `MEALPLAN_DATA` env var when set; otherwise `$HOME/.mealplan/data.json`.
fn default_store_path() -> PathBuf {
    if let Ok(val) = std::env::var("MEALPLAN_DATA") {
        return PathBuf::from(val);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_owned());
    let mut p = PathBuf::from(home);
    p.push(".mealplan");
    p.push("data.json");
    p
}

impl Default for JsonFileStore {
    /// Constructs a store at the default path (`MEALPLAN_DATA` or `~/.mealplan/data.json`).
    fn default() -> Self {
        Self::new(default_store_path())
    }
}

impl Store for JsonFileStore {
    fn load(&self) -> Result<AppState, MealError> {
        if !self.path.exists() {
            return Ok(AppState::default());
        }
        let bytes = fs::read(&self.path).map_err(|e| MealError::Store(e.to_string()))?;
        serde_json::from_slice(&bytes).map_err(|e| MealError::Codec(e.to_string()))
    }

    fn save(&self, state: &AppState) -> Result<(), MealError> {
        let bytes =
            serde_json::to_vec_pretty(state).map_err(|e| MealError::Codec(e.to_string()))?;
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| MealError::Store(e.to_string()))?;
            }
        }
        fs::write(&self.path, bytes).map_err(|e| MealError::Store(e.to_string()))
    }
}

/// In-memory store for tests.
#[derive(Debug, Default)]
pub struct MemStore {
    /// The held state.
    state: RefCell<AppState>,
}

impl MemStore {
    /// An empty in-memory store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Store for MemStore {
    fn load(&self) -> Result<AppState, MealError> {
        Ok(self.state.borrow().clone())
    }

    fn save(&self, state: &AppState) -> Result<(), MealError> {
        *self.state.borrow_mut() = state.clone();
        Ok(())
    }
}
