//! Integer / fixed-point quantity types. No floating point anywhere.
//!
//! Energy is whole kilocalories ([`Kcal`]); nutrient and food mass is
//! integer milligrams ([`Mg`]); ratios are basis points ([`Bp`], where
//! 10000 = 100%). All scaling goes through `div_round`, which rounds
//! half away from zero with an explicit, documented rule so rounding is
//! never accidental.

use serde::{Deserialize, Serialize};

/// Integer division rounding half away from zero.
///
/// Computed in `i128` so the doubled remainder cannot overflow for any
/// `i64` inputs. `den == 0` yields `0` (a defensive default; callers in
/// this crate never divide by zero), and an out-of-range result clamps to
/// `0` rather than panicking.
pub(crate) fn div_round(num: i64, den: i64) -> i64 {
    if den == 0 {
        return 0;
    }
    let n = i128::from(num);
    let d = i128::from(den);
    let quotient = n / d;
    let remainder = n % d;
    let bump = if (remainder * 2).abs() >= d.abs() {
        if (n < 0) ^ (d < 0) {
            -1
        } else {
            1
        }
    } else {
        0
    };
    i64::try_from(quotient + bump).unwrap_or(0)
}

/// Whole kilocalories of food energy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Kcal(pub i64);

impl Kcal {
    /// The underlying integer kilocalorie count.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }

    /// Saturating sum with another energy value.
    #[must_use]
    pub const fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    /// Sum an iterator of energies (saturating).
    pub fn sum<I: IntoIterator<Item = Self>>(iter: I) -> Self {
        iter.into_iter().fold(Self(0), Self::add)
    }

    /// Absolute difference from `other`.
    #[must_use]
    pub const fn abs_diff(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0).saturating_abs())
    }
}

/// Integer milligrams — used for both nutrient mass and food quantity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Mg(pub i64);

impl Mg {
    /// The underlying milligram count.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }

    /// Construct from whole grams.
    #[must_use]
    pub const fn from_grams(grams: i64) -> Self {
        Self(grams.saturating_mul(1000))
    }

    /// Whole grams, rounded half away from zero.
    #[must_use]
    pub fn to_grams_round(self) -> i64 {
        div_round(self.0, 1000)
    }

    /// Saturating sum.
    #[must_use]
    pub const fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    /// Sum an iterator of masses (saturating).
    pub fn sum<I: IntoIterator<Item = Self>>(iter: I) -> Self {
        iter.into_iter().fold(Self(0), Self::add)
    }

    /// Scale by a count (e.g. servings).
    #[must_use]
    pub const fn times(self, n: i64) -> Self {
        Self(self.0.saturating_mul(n))
    }
}

/// Basis points: `10000` = 100%.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bp(pub i32);

impl Bp {
    /// One hundred percent.
    pub const FULL: Self = Self(10_000);

    /// The underlying basis-point count.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }

    /// `value * self`, rounded — i.e. this fraction of `value`.
    #[must_use]
    pub fn of(self, value: i64) -> i64 {
        div_round(value.saturating_mul(i64::from(self.0)), 10_000)
    }

    /// `part / whole` expressed in basis points (rounded); `0` if
    /// `whole == 0`.
    #[must_use]
    pub fn ratio(part: i64, whole: i64) -> Self {
        Self(i32::try_from(div_round(part.saturating_mul(10_000), whole)).unwrap_or(0))
    }
}
