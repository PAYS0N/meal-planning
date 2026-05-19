//! Typed error taxonomy for the meal planner.
//!
//! Concrete variants only — no `Box<dyn Error>`/`anyhow` in the library,
//! so callers can match specific failure modes.

use thiserror::Error;

/// Every failure surfaced by the `mealplan` library.
#[derive(Debug, Error)]
pub enum MealError {
    /// A profile field failed validation.
    #[error("invalid profile: {0}")]
    Profile(String),
    /// Loading or saving persisted state failed.
    #[error("storage error: {0}")]
    Store(String),
    /// Encoding or decoding persisted state failed.
    #[error("state encode/decode failed: {0}")]
    Codec(String),
    /// The ideation agent failed or returned unusable output.
    #[error("ideator error: {0}")]
    Ideator(String),
    /// A plan request could not be satisfied.
    #[error("planning error: {0}")]
    Plan(String),
    /// An operation needs a profile but none has been set.
    #[error("no profile set; run `mealplan profile set` first")]
    NoProfile,
}
