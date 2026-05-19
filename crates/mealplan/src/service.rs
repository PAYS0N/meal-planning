//! High-level operations over a [`Store`] and a [`MealIdeator`].
//!
//! This is the library's public task surface; the CLI is a thin adapter
//! over it and other consumers can use it directly.

use crate::error::MealError;
use crate::food::Meal;
use crate::ideator::MealIdeator;
use crate::plan::{self, WeekPlan};
use crate::profile::Profile;
use crate::shopping::{self, ShoppingItem};
use crate::store::{AppState, Store};

/// Persist `profile`, replacing any previous one.
///
/// # Errors
///
/// Storage/codec errors from the [`Store`].
pub fn set_profile<S: Store>(store: &S, profile: Profile) -> Result<(), MealError> {
    let mut state = store.load()?;
    state.profile = Some(profile);
    store.save(&state)
}

/// The current profile.
///
/// # Errors
///
/// [`MealError::NoProfile`] if none is set; storage errors otherwise.
pub fn get_profile<S: Store>(store: &S) -> Result<Profile, MealError> {
    store.load()?.profile.ok_or(MealError::NoProfile)
}

/// Generate a plan, append it to saved plans, and return it.
///
/// # Errors
///
/// [`MealError::NoProfile`], ideator, or storage errors.
pub fn generate<S: Store, I: MealIdeator>(store: &S, ideator: &I) -> Result<WeekPlan, MealError> {
    let mut state = store.load()?;
    let profile = state.profile.clone().ok_or(MealError::NoProfile)?;
    let week = plan::generate(&profile, ideator, &state.favorites)?;
    state.plans.push(week.clone());
    store.save(&state)?;
    Ok(week)
}

/// The most recently saved plan.
///
/// # Errors
///
/// [`MealError::Plan`] if no plan has been generated yet.
pub fn latest_plan<S: Store>(store: &S) -> Result<WeekPlan, MealError> {
    store
        .load()?
        .plans
        .last()
        .cloned()
        .ok_or_else(|| MealError::Plan("no plan generated yet".to_owned()))
}

/// Revise the latest plan from feedback, append, and return it.
///
/// # Errors
///
/// [`MealError::NoProfile`], [`MealError::Plan`], ideator, or storage.
pub fn revise<S: Store, I: MealIdeator>(
    store: &S,
    ideator: &I,
    feedback: &str,
) -> Result<WeekPlan, MealError> {
    let mut state = store.load()?;
    let profile = state.profile.clone().ok_or(MealError::NoProfile)?;
    let base = state
        .plans
        .last()
        .cloned()
        .ok_or_else(|| MealError::Plan("no plan to revise".to_owned()))?;
    let revised = plan::revise(&profile, &base, feedback, ideator, &state.favorites)?;
    state.plans.push(revised.clone());
    store.save(&state)?;
    Ok(revised)
}

/// Save the meal at `day`/`slot_index` of the latest plan as a favorite.
///
/// # Errors
///
/// [`MealError::Plan`] for an out-of-range day/slot; storage errors.
pub fn add_favorite<S: Store>(store: &S, day: usize, slot_index: usize) -> Result<Meal, MealError> {
    let mut state = store.load()?;
    let week = state
        .plans
        .last()
        .ok_or_else(|| MealError::Plan("no plan to pick from".to_owned()))?;
    let meal = week
        .days
        .get(day)
        .and_then(|d| d.meals.get(slot_index))
        .cloned()
        .ok_or_else(|| MealError::Plan("day/slot out of range".to_owned()))?;
    state.favorites.push(meal.clone());
    store.save(&state)?;
    Ok(meal)
}

/// All saved favorites.
///
/// # Errors
///
/// Storage errors.
pub fn favorites<S: Store>(store: &S) -> Result<Vec<Meal>, MealError> {
    Ok(store.load()?.favorites)
}

/// The shopping list for the latest plan.
///
/// # Errors
///
/// [`MealError::Plan`] if no plan exists; storage errors.
pub fn shopping_list<S: Store>(store: &S) -> Result<Vec<ShoppingItem>, MealError> {
    Ok(shopping::aggregate(&latest_plan(store)?))
}

/// Raw state accessor (used by `profile show`).
///
/// # Errors
///
/// Storage errors.
pub fn snapshot<S: Store>(store: &S) -> Result<AppState, MealError> {
    store.load()
}
