//! Food model: macronutrient bundles, ingredients, and meals.
//!
//! Energy is derived from mass via integer Atwater factors (4 kcal/g for
//! protein and carbohydrate, 9 kcal/g for fat); fiber and sodium carry no
//! modelled energy.

use serde::{Deserialize, Serialize};

use crate::units::{div_round, Kcal, Mg};

/// A macronutrient bundle, every component in integer milligrams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Macros {
    /// Protein mass.
    pub protein: Mg,
    /// Fat mass.
    pub fat: Mg,
    /// Carbohydrate mass.
    pub carbs: Mg,
    /// Dietary fiber mass.
    pub fiber: Mg,
    /// Sodium mass.
    pub sodium: Mg,
}

impl Macros {
    /// Component-wise saturating sum.
    #[must_use]
    pub const fn add(self, other: Self) -> Self {
        Self {
            protein: self.protein.add(other.protein),
            fat: self.fat.add(other.fat),
            carbs: self.carbs.add(other.carbs),
            fiber: self.fiber.add(other.fiber),
            sodium: self.sodium.add(other.sodium),
        }
    }

    /// Sum an iterator of bundles.
    pub fn sum<I: IntoIterator<Item = Self>>(iter: I) -> Self {
        iter.into_iter().fold(Self::default(), Self::add)
    }

    /// Modelled food energy via integer Atwater factors.
    #[must_use]
    pub fn energy(self) -> Kcal {
        let milli = 4 * self.protein.get() + 4 * self.carbs.get() + 9 * self.fat.get();
        Kcal(div_round(milli, 1000))
    }
}

/// Where a meal sits in the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    /// Morning meal.
    Breakfast,
    /// Midday meal.
    Lunch,
    /// Evening meal.
    Dinner,
    /// Between-meal snack.
    Snack,
}

impl Slot {
    /// The four slots in day order.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [Self::Breakfast, Self::Lunch, Self::Dinner, Self::Snack]
    }

    /// Lowercase label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Breakfast => "breakfast",
            Self::Lunch => "lunch",
            Self::Dinner => "dinner",
            Self::Snack => "snack",
        }
    }

    /// Title-case display string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Breakfast => "Breakfast",
            Self::Lunch => "Lunch",
            Self::Dinner => "Dinner",
            Self::Snack => "Snack",
        }
    }
}

/// One ingredient as used in a meal: a quantity and its absolute
/// macronutrient contribution at that quantity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ingredient {
    /// Display name (e.g. "rolled oats").
    pub name: String,
    /// Quantity used.
    pub quantity: Mg,
    /// Macro contribution of `quantity` of this ingredient.
    pub macros: Macros,
}

/// A named meal occupying one slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meal {
    /// Display name (e.g. "oatmeal with berries").
    pub name: String,
    /// Slot this meal occupies.
    pub slot: Slot,
    /// Ingredients composing the meal.
    pub ingredients: Vec<Ingredient>,
}

impl Meal {
    /// Total macros across all ingredients.
    #[must_use]
    pub fn totals(&self) -> Macros {
        Macros::sum(self.ingredients.iter().map(|i| i.macros))
    }

    /// Modelled energy of the meal.
    #[must_use]
    pub fn energy(&self) -> Kcal {
        self.totals().energy()
    }
}
