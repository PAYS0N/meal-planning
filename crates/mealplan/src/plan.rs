//! Weekly plan construction, revision, and guideline reporting.

use serde::{Deserialize, Serialize};

use crate::error::MealError;
use crate::food::{Macros, Meal};
use crate::guidelines::{compute_targets, evaluate, GuidelineReport};
use crate::ideator::{DayRequest, MealIdeator};
use crate::profile::Profile;
use crate::units::Kcal;

/// Days in a plan.
pub const DAYS: usize = 7;

/// One day's meals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayPlan {
    /// Meals composing the day.
    pub meals: Vec<Meal>,
}

impl DayPlan {
    /// Summed macros across the day's meals.
    #[must_use]
    pub fn totals(&self) -> Macros {
        Macros::sum(self.meals.iter().map(Meal::totals))
    }

    /// Modelled energy for the day.
    #[must_use]
    pub fn energy(&self) -> Kcal {
        self.totals().energy()
    }
}

/// A seven-day plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeekPlan {
    /// Exactly [`DAYS`] day plans.
    pub days: Vec<DayPlan>,
}

/// Build the per-day ideation request for `profile`.
fn day_request(profile: &Profile, favorites: &[Meal], feedback: Option<String>) -> DayRequest {
    let exclude = profile
        .allergies
        .iter()
        .chain(&profile.restrictions)
        .cloned()
        .collect();
    DayRequest {
        targets: compute_targets(profile),
        exclude,
        favorites: favorites.to_vec(),
        feedback,
    }
}

/// Generate a fresh seven-day plan via `ideator`.
///
/// # Errors
///
/// Propagates [`MealError::Ideator`] from the ideation step.
pub fn generate<I: MealIdeator>(
    profile: &Profile,
    ideator: &I,
    favorites: &[Meal],
) -> Result<WeekPlan, MealError> {
    let req = day_request(profile, favorites, None);
    let mut days = Vec::with_capacity(DAYS);
    for _ in 0..DAYS {
        days.push(DayPlan {
            meals: ideator.propose_day(&req)?,
        });
    }
    Ok(WeekPlan { days })
}

/// Revise an existing plan from free-text feedback.
///
/// # Errors
///
/// [`MealError::Plan`] if `plan` is not [`DAYS`] days; propagates
/// [`MealError::Ideator`].
pub fn revise<I: MealIdeator>(
    profile: &Profile,
    plan: &WeekPlan,
    feedback: &str,
    ideator: &I,
    favorites: &[Meal],
) -> Result<WeekPlan, MealError> {
    if plan.days.len() != DAYS {
        return Err(MealError::Plan(format!("plan must have {DAYS} days")));
    }
    let req = day_request(profile, favorites, Some(feedback.to_owned()));
    let mut days = Vec::with_capacity(DAYS);
    for _ in 0..DAYS {
        days.push(DayPlan {
            meals: ideator.propose_day(&req)?,
        });
    }
    Ok(WeekPlan { days })
}

/// Evaluate every day against the profile's WHO/FAO targets.
#[must_use]
pub fn report(profile: &Profile, plan: &WeekPlan) -> Vec<GuidelineReport> {
    let targets = compute_targets(profile);
    plan.days
        .iter()
        .map(|d| evaluate(&d.totals(), &targets))
        .collect()
}
