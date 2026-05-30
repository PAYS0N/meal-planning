//! User nutritional profile and its validation.

use serde::{Deserialize, Serialize};

use crate::error::MealError;
use crate::units::Bp;

/// Biological sex (selects the Mifflin-St Jeor constant).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    /// Male constant (+5).
    Male,
    /// Female constant (-161).
    Female,
}

impl Sex {
    /// Returns a short display string for this sex.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Male => "Male",
            Self::Female => "Female",
        }
    }
}

/// Physical activity level (selects the TDEE multiplier).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    /// Little or no exercise.
    Sedentary,
    /// Light exercise 1-3 days/week.
    Light,
    /// Moderate exercise 3-5 days/week.
    Moderate,
    /// Hard exercise 6-7 days/week.
    Active,
    /// Very hard exercise / physical job.
    VeryActive,
}

impl Activity {
    /// TDEE multiplier in basis points (e.g. 1.55 -> 15500 bp).
    #[must_use]
    pub const fn factor_bp(self) -> Bp {
        match self {
            Self::Sedentary => Bp(12_000),
            Self::Light => Bp(13_750),
            Self::Moderate => Bp(15_500),
            Self::Active => Bp(17_250),
            Self::VeryActive => Bp(19_000),
        }
    }

    /// Returns a short display string for this activity level.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sedentary => "Sedentary",
            Self::Light => "Light",
            Self::Moderate => "Moderate",
            Self::Active => "Active",
            Self::VeryActive => "Very Active",
        }
    }
}

/// A persisted nutritional profile. All measures are integers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    /// Age in whole years.
    pub age_years: u32,
    /// Biological sex.
    pub sex: Sex,
    /// Body mass in whole kilograms.
    pub weight_kg: i64,
    /// Height in whole centimetres.
    pub height_cm: i64,
    /// Activity level.
    pub activity: Activity,
    /// Allergen names to exclude (lowercased on construction).
    pub allergies: Vec<String>,
    /// Dietary restriction tags (e.g. "vegetarian"), lowercased.
    pub restrictions: Vec<String>,
}

impl Profile {
    /// Construct and validate a profile.
    ///
    /// # Errors
    ///
    /// [`MealError::Profile`] if age/weight/height are outside sane
    /// physiological bounds.
    pub fn new(
        age_years: u32,
        sex: Sex,
        weight_kg: i64,
        height_cm: i64,
        activity: Activity,
        allergies: &[String],
        restrictions: &[String],
    ) -> Result<Self, MealError> {
        let profile = Self {
            age_years,
            sex,
            weight_kg,
            height_cm,
            activity,
            allergies: allergies.iter().map(|a| a.trim().to_lowercase()).collect(),
            restrictions: restrictions
                .iter()
                .map(|r| r.trim().to_lowercase())
                .collect(),
        };
        profile.validate()?;
        Ok(profile)
    }

    /// Reject physiologically impossible inputs.
    ///
    /// # Errors
    ///
    /// [`MealError::Profile`] with the offending field.
    pub fn validate(&self) -> Result<(), MealError> {
        if !(1..=120).contains(&self.age_years) {
            return Err(MealError::Profile("age must be 1-120 years".to_owned()));
        }
        if !(1..=500).contains(&self.weight_kg) {
            return Err(MealError::Profile("weight must be 1-500 kg".to_owned()));
        }
        if !(30..=275).contains(&self.height_cm) {
            return Err(MealError::Profile("height must be 30-275 cm".to_owned()));
        }
        Ok(())
    }

    /// Whether any allergy or restriction names `term` (case-insensitive).
    #[must_use]
    pub fn excludes(&self, term: &str) -> bool {
        let needle = term.trim().to_lowercase();
        self.allergies
            .iter()
            .chain(&self.restrictions)
            .any(|x| x == &needle)
    }
}
