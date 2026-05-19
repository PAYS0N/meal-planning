//! Shopping-list aggregation: collapse every ingredient across a plan
//! into one quantity per distinct (case-insensitive) name.

use std::collections::BTreeMap;

use crate::food::Meal;
use crate::plan::WeekPlan;
use crate::units::Mg;

/// One consolidated shopping entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShoppingItem {
    /// Display name (first spelling encountered).
    pub name: String,
    /// Total quantity required across the plan.
    pub quantity: Mg,
}

impl ShoppingItem {
    /// Quantity in whole grams, rounded.
    #[must_use]
    pub fn grams(&self) -> i64 {
        self.quantity.to_grams_round()
    }
}

/// Aggregate every ingredient in `plan`, summing quantities by
/// case-insensitive name and returning entries sorted by that key.
#[must_use]
pub fn aggregate(plan: &WeekPlan) -> Vec<ShoppingItem> {
    let mut by_key: BTreeMap<String, ShoppingItem> = BTreeMap::new();
    let meals = plan.days.iter().flat_map(|d| &d.meals);
    for ingredient in meals.flat_map(|m: &Meal| &m.ingredients) {
        let key = ingredient.name.trim().to_lowercase();
        by_key
            .entry(key)
            .and_modify(|item| item.quantity = item.quantity.add(ingredient.quantity))
            .or_insert_with(|| ShoppingItem {
                name: ingredient.name.trim().to_owned(),
                quantity: ingredient.quantity,
            });
    }
    by_key.into_values().collect()
}
