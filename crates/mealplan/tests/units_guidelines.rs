//! Integer-math and guideline-model tests.

use mealplan::food::Macros;
use mealplan::guidelines::{bmr, compute_targets, evaluate, tdee, Nutrient, Status};
use mealplan::profile::{Activity, Profile, Sex};
use mealplan::units::{Bp, Kcal, Mg};

const fn male_80_180_30() -> Profile {
    Profile {
        age_years: 30,
        sex: Sex::Male,
        weight_kg: 80,
        height_cm: 180,
        activity: Activity::Sedentary,
        allergies: vec![],
        restrictions: vec![],
    }
}

#[test]
fn fixed_point_helpers_round_half_away_from_zero() {
    assert_eq!(Mg::from_grams(2).to_grams_round(), 2);
    assert_eq!(Mg(1500).to_grams_round(), 2); // 1.5 -> 2
    assert_eq!(Mg(1499).to_grams_round(), 1);
    assert_eq!(Bp(2500).of(1000), 250); // 25%
    assert_eq!(Bp::ratio(250, 1000), Bp(2500));
    assert_eq!(Bp::ratio(1, 0), Bp(0)); // divide-by-zero is defensive 0
    assert_eq!(Kcal::sum([Kcal(10), Kcal(5)]), Kcal(15));
}

#[test]
fn bmr_and_tdee_are_exact_integers() {
    // Mifflin-St Jeor: 10*80 + 6.25*180 - 5*30 + 5 = 1780.
    assert_eq!(bmr(&male_80_180_30()), Kcal(1780));
    // Sedentary factor 1.2 -> 1780 * 12000 / 10000 = 2136.
    assert_eq!(tdee(&male_80_180_30()), Kcal(2136));
}

#[test]
fn atwater_energy_is_integer_milligram_math() {
    let m = Macros {
        protein: Mg::from_grams(100),
        fat: Mg::from_grams(20),
        carbs: Mg::from_grams(50),
        fiber: Mg::from_grams(8),
        sodium: Mg(120),
    };
    // (4*100 + 4*50 + 9*20) = 780 kcal.
    assert_eq!(m.energy(), Kcal(780));
}

#[test]
fn targets_form_valid_bands_and_evaluate_flags_correctly() {
    let t = compute_targets(&male_80_180_30());
    assert!(t.protein.min < t.protein.max);
    assert!(t.carbs.min < t.carbs.max);
    assert_eq!(t.fiber_min, Mg::from_grams(25));
    assert_eq!(t.sodium_max, Mg(2000));

    // All-zero intake: protein/fat/carbs below, fiber below, sodium ok.
    let report = evaluate(&Macros::default(), &t);
    let find = |n: Nutrient| {
        report
            .items
            .iter()
            .find(|i| i.nutrient == n)
            .expect("present")
            .status
    };
    assert_eq!(find(Nutrient::Protein), Status::Below);
    assert_eq!(find(Nutrient::Fiber), Status::Below);
    assert_eq!(find(Nutrient::Sodium), Status::Within);
    assert!(report.score > 0);
}
