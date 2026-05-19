//! Storage seam and end-to-end service flow.

use mealplan::error::MealError;
use mealplan::ideator::FixedIdeator;
use mealplan::profile::{Activity, Profile, Sex};
use mealplan::service;
use mealplan::store::{AppState, JsonFileStore, MemStore, Store};

fn profile() -> Profile {
    Profile {
        age_years: 28,
        sex: Sex::Female,
        weight_kg: 62,
        height_cm: 168,
        activity: Activity::Light,
        allergies: vec!["peanut".to_owned()],
        restrictions: vec![],
    }
}

#[test]
fn memstore_round_trips_state() {
    let store = MemStore::new();
    let state = AppState {
        profile: Some(profile()),
        ..AppState::default()
    };
    store.save(&state).expect("save");
    assert_eq!(store.load().expect("load"), state);
}

#[test]
fn json_file_store_round_trips_via_a_temp_file() {
    let path = std::env::temp_dir().join(format!("mealplan-{}.json", std::process::id()));
    let store = JsonFileStore::new(path.clone());
    assert_eq!(store.load().expect("empty load"), AppState::default());
    let state = AppState {
        profile: Some(profile()),
        ..AppState::default()
    };
    store.save(&state).expect("save");
    assert_eq!(store.load().expect("reload"), state);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn missing_profile_is_a_typed_error() {
    let store = MemStore::new();
    assert!(matches!(
        service::get_profile(&store),
        Err(MealError::NoProfile)
    ));
}

// rationale: one end-to-end lifecycle (set -> generate -> revise -> favorite -> shop) asserting state transitions in sequence; splitting hides the flow.
#[test]
fn full_service_lifecycle() {
    let store = MemStore::new();
    service::set_profile(&store, profile()).expect("set");
    assert_eq!(service::get_profile(&store).expect("get").age_years, 28);

    let gen = service::generate(&store, &FixedIdeator).expect("generate");
    assert_eq!(service::latest_plan(&store).expect("latest"), gen);

    service::revise(&store, &FixedIdeator, "more vegetables").expect("revise");
    assert_eq!(service::snapshot(&store).expect("snap").plans.len(), 2);

    let fav = service::add_favorite(&store, 0, 0).expect("favorite");
    assert_eq!(service::favorites(&store).expect("favs"), vec![fav]);

    assert!(!service::shopping_list(&store).expect("shopping").is_empty());
}
