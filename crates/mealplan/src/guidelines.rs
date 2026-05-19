//! WHO/FAO guideline model.
//!
//! Integer Mifflin-St Jeor energy estimation and macronutrient target
//! ranges, plus scoring a day's totals against them. The numeric ranges
//! are a small hardcoded table; nothing here reads external data.

use crate::food::Macros;
use crate::profile::{Profile, Sex};
use crate::units::{div_round, Bp, Kcal, Mg};

/// kcal per gram for protein and carbohydrate.
const ATWATER_PC: i64 = 4;
/// kcal per gram for fat.
const ATWATER_F: i64 = 9;

/// An inclusive nutrient mass range, in milligrams.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    /// Lower bound.
    pub min: Mg,
    /// Upper bound.
    pub max: Mg,
}

/// Daily targets derived from a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Targets {
    /// Estimated total daily energy (TDEE).
    pub energy: Kcal,
    /// Protein mass range (10-15% E).
    pub protein: Range,
    /// Fat mass range (15-30% E).
    pub fat: Range,
    /// Carbohydrate mass range (55-75% E).
    pub carbs: Range,
    /// Minimum dietary fiber (>= 25 g/day).
    pub fiber_min: Mg,
    /// Maximum sodium (< 2000 mg/day).
    pub sodium_max: Mg,
}

/// Basal metabolic rate, integer Mifflin-St Jeor (computed x4 to clear the
/// 6.25 cm coefficient, then divided back with rounding).
#[must_use]
pub fn bmr(profile: &Profile) -> Kcal {
    let kg = profile.weight_kg;
    let cm = profile.height_cm;
    let age = i64::from(profile.age_years);
    let s4 = match profile.sex {
        Sex::Male => 4 * 5,
        Sex::Female => 4 * -161,
    };
    let bmr_x4 = 40 * kg + 25 * cm - 20 * age + s4;
    Kcal(div_round(bmr_x4, 4))
}

/// Total daily energy expenditure = BMR x activity factor.
#[must_use]
pub fn tdee(profile: &Profile) -> Kcal {
    Kcal(profile.activity.factor_bp().of(bmr(profile).get()))
}

/// Convert an energy allotment to a mass at the given Atwater factor.
fn kcal_to_mg(kcal: i64, atwater_per_g: i64) -> Mg {
    Mg(div_round(kcal.saturating_mul(1000), atwater_per_g))
}

/// The mass range for an energy-fraction band `[lo, hi]` basis points.
fn band(energy: Kcal, lo: i32, hi: i32, atwater: i64) -> Range {
    Range {
        min: kcal_to_mg(Bp(lo).of(energy.get()), atwater),
        max: kcal_to_mg(Bp(hi).of(energy.get()), atwater),
    }
}

/// Derive the full daily target set from a profile (WHO/FAO bands).
#[must_use]
pub fn compute_targets(profile: &Profile) -> Targets {
    let energy = tdee(profile);
    Targets {
        energy,
        protein: band(energy, 1_000, 1_500, ATWATER_PC),
        fat: band(energy, 1_500, 3_000, ATWATER_F),
        carbs: band(energy, 5_500, 7_500, ATWATER_PC),
        fiber_min: Mg::from_grams(25),
        sodium_max: Mg(2_000),
    }
}

/// Which nutrient a status line concerns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nutrient {
    /// Protein.
    Protein,
    /// Fat.
    Fat,
    /// Carbohydrate.
    Carbs,
    /// Dietary fiber.
    Fiber,
    /// Sodium.
    Sodium,
}

/// Where an amount falls relative to its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Below the (minimum) target.
    Below,
    /// Within the target range.
    Within,
    /// Above the (maximum) target.
    Above,
}

/// One nutrient's evaluated status and amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NutrientStatus {
    /// The nutrient.
    pub nutrient: Nutrient,
    /// Below/within/above its target.
    pub status: Status,
    /// The evaluated amount.
    pub amount: Mg,
}

/// A day's evaluation against the targets; lower `score` is closer.
#[derive(Debug, Clone)]
pub struct GuidelineReport {
    /// Modelled energy of the evaluated totals.
    pub energy: Kcal,
    /// Target energy.
    pub energy_target: Kcal,
    /// Per-nutrient statuses.
    pub items: Vec<NutrientStatus>,
    /// Closeness penalty (kcal + grams outside bounds); 0 is ideal.
    pub score: i64,
}

/// Status + out-of-range milligrams for a ranged nutrient.
fn ranged(amount: Mg, range: Range) -> (Status, i64) {
    if amount < range.min {
        (Status::Below, range.min.get() - amount.get())
    } else if amount > range.max {
        (Status::Above, amount.get() - range.max.get())
    } else {
        (Status::Within, 0)
    }
}

/// Push a ranged-nutrient status; return its out-of-range whole grams.
fn push_ranged(
    items: &mut Vec<NutrientStatus>,
    nutrient: Nutrient,
    amount: Mg,
    range: Range,
) -> i64 {
    let (status, out_mg) = ranged(amount, range);
    items.push(NutrientStatus {
        nutrient,
        status,
        amount,
    });
    div_round(out_mg, 1000)
}

/// Push a one-sided-bound nutrient status.
fn push_bound(items: &mut Vec<NutrientStatus>, nutrient: Nutrient, status: Status, amount: Mg) {
    items.push(NutrientStatus {
        nutrient,
        status,
        amount,
    });
}

/// Score a day's totals against the targets.
#[must_use]
pub fn evaluate(totals: &Macros, t: &Targets) -> GuidelineReport {
    let energy = totals.energy();
    let mut items = Vec::new();
    let mut grams_out = 0_i64;
    grams_out += push_ranged(&mut items, Nutrient::Protein, totals.protein, t.protein);
    grams_out += push_ranged(&mut items, Nutrient::Fat, totals.fat, t.fat);
    grams_out += push_ranged(&mut items, Nutrient::Carbs, totals.carbs, t.carbs);
    let fiber = if totals.fiber < t.fiber_min {
        Status::Below
    } else {
        Status::Within
    };
    push_bound(&mut items, Nutrient::Fiber, fiber, totals.fiber);
    let sodium = if totals.sodium > t.sodium_max {
        Status::Above
    } else {
        Status::Within
    };
    push_bound(&mut items, Nutrient::Sodium, sodium, totals.sodium);
    let score = energy.abs_diff(t.energy).get() + grams_out;
    GuidelineReport {
        energy,
        energy_target: t.energy,
        items,
        score,
    }
}
