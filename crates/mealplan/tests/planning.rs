//! Ideator + plan + shopping behaviour.

use mealplan::food::Slot;
use mealplan::guidelines::{compute_targets, Nutrient, Status};
use mealplan::ideator::{parse_day, DayRequest, FixedIdeator, MealIdeator, SubprocessIdeator};
use mealplan::plan::{self, generate};
use mealplan::profile::{Activity, Profile, Sex};
use mealplan::shopping;

const fn profile() -> Profile {
    Profile {
        age_years: 30,
        sex: Sex::Male,
        weight_kg: 80,
        height_cm: 180,
        activity: Activity::Moderate,
        allergies: vec![],
        restrictions: vec![],
    }
}

#[test]
fn fixed_ideator_fills_four_slots() {
    let req = DayRequest {
        targets: compute_targets(&profile()),
        exclude: vec![],
        favorites: vec![],
        feedback: None,
    };
    let meals = FixedIdeator.propose_day(&req).expect("propose");
    let slots: Vec<Slot> = meals.iter().map(|m| m.slot).collect();
    assert_eq!(slots, Slot::all().to_vec());
}

// rationale: one linear pipeline check (generate -> per-day report -> assert every macro Within and energy close); splitting fragments the property under test.
#[test]
fn generated_week_lands_inside_guideline_bands() {
    let p = profile();
    let week = generate(&p, &FixedIdeator, &[]).expect("generate");
    assert_eq!(week.days.len(), 7);
    let target = compute_targets(&p).energy.get();
    for report in plan::report(&p, &week) {
        for item in &report.items {
            match item.nutrient {
                Nutrient::Protein | Nutrient::Fat | Nutrient::Carbs => {
                    assert_eq!(item.status, Status::Within, "{:?}", item.nutrient);
                },
                Nutrient::Sodium => assert_ne!(item.status, Status::Above),
                Nutrient::Fiber => {},
            }
        }
        assert!(
            (report.energy.get() - target).abs() < 300,
            "energy off: {}",
            report.energy.get()
        );
    }
}

#[test]
fn shopping_list_aggregates_across_the_week() {
    let week = generate(&profile(), &FixedIdeator, &[]).expect("generate");
    let items = shopping::aggregate(&week);
    assert!(!items.is_empty());
    let breakfast = items
        .iter()
        .find(|i| i.name == "breakfast base")
        .expect("breakfast base present");
    assert!(breakfast.grams() > 0);
}

#[test]
fn parse_day_accepts_valid_json_and_rejects_garbage() {
    let json = r#"[{"name":"oats","slot":"breakfast","ingredients":[
        {"name":"oats","quantity":80000,"macros":
        {"protein":10000,"fat":7000,"carbs":54000,"fiber":8000,"sodium":120}}]}]"#;
    let meals = parse_day(json).expect("valid");
    assert_eq!(meals.len(), 1);
    assert!(parse_day("not json").is_err());
}

#[test]
fn subprocess_ideator_round_trips_through_a_real_shell() {
    let canned = r#"[{"name":"x","slot":"lunch","ingredients":[
        {"name":"rice","quantity":100000,"macros":
        {"protein":5000,"fat":1000,"carbs":40000,"fiber":2000,"sodium":10}}]}]"#;
    // Ignores stdin, prints the canned proposal — exercises the real
    // spawn/contract path with no network.
    let cmd = format!("cat >/dev/null; printf '%s' '{canned}'");
    let ideator = SubprocessIdeator::new(cmd, "PROMPT".to_owned());
    let req = DayRequest {
        targets: compute_targets(&profile()),
        exclude: vec![],
        favorites: vec![],
        feedback: None,
    };
    let meals = ideator.propose_day(&req).expect("propose");
    assert_eq!(meals.len(), 1);
    assert_eq!(meals.first().expect("one meal").slot, Slot::Lunch);
}
