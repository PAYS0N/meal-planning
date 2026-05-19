//! Human-readable rendering of plans and guideline reports.

use std::io::Write;

use crate::error::MealError;
use crate::guidelines::{GuidelineReport, Nutrient, Status};
use crate::plan::{self, WeekPlan};
use crate::profile::Profile;

/// Label for a nutrient.
const fn nutrient_label(n: Nutrient) -> &'static str {
    match n {
        Nutrient::Protein => "protein",
        Nutrient::Fat => "fat",
        Nutrient::Carbs => "carbs",
        Nutrient::Fiber => "fiber",
        Nutrient::Sodium => "sodium",
    }
}

/// Label for a status.
const fn status_label(s: Status) -> &'static str {
    match s {
        Status::Below => "below",
        Status::Within => "within",
        Status::Above => "above",
    }
}

/// Map a writer error to [`MealError`].
pub fn werr(e: &std::io::Error) -> MealError {
    MealError::Store(e.to_string())
}

/// Write one day's guideline line.
fn write_day<W: Write>(out: &mut W, idx: usize, r: &GuidelineReport) -> Result<(), MealError> {
    let mut parts = String::new();
    for item in &r.items {
        parts.push(' ');
        parts.push_str(nutrient_label(item.nutrient));
        parts.push('=');
        parts.push_str(status_label(item.status));
    }
    writeln!(
        out,
        "day {}: {} kcal (target {}); score {};{}",
        idx + 1,
        r.energy.get(),
        r.energy_target.get(),
        r.score,
        parts
    )
    .map_err(|e| werr(&e))
}

/// Render every day of `plan` with its guideline status.
///
/// # Errors
///
/// Writer failures as [`MealError::Store`].
pub fn render_plan<W: Write>(
    out: &mut W,
    profile: &Profile,
    plan: &WeekPlan,
) -> Result<(), MealError> {
    for (idx, report) in plan::report(profile, plan).iter().enumerate() {
        write_day(out, idx, report)?;
    }
    Ok(())
}
