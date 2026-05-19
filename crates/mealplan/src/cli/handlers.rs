//! Subcommand handlers, one thin function per command group.

use std::io::Write;

use super::render::{render_plan, werr};
use super::{build_profile, FavCmd, PlanCmd, ProfileCmd};
use crate::error::MealError;
use crate::ideator::AnyIdeator;
use crate::service;
use crate::store::Store;

/// Handle `profile` subcommands.
pub fn run_profile<S: Store, W: Write>(
    store: &S,
    cmd: &ProfileCmd,
    out: &mut W,
) -> Result<(), MealError> {
    match cmd {
        ProfileCmd::Set { args } => {
            service::set_profile(store, build_profile(args)?)?;
            writeln!(out, "profile saved").map_err(|e| werr(&e))
        },
        ProfileCmd::Show => {
            let p = service::get_profile(store)?;
            writeln!(
                out,
                "age {} sex {:?} {}kg {}cm activity {:?}",
                p.age_years, p.sex, p.weight_kg, p.height_cm, p.activity
            )
            .map_err(|e| werr(&e))
        },
    }
}

/// Handle `plan` subcommands.
pub fn run_plan<S: Store, W: Write>(
    store: &S,
    ideator: &AnyIdeator,
    cmd: &PlanCmd,
    out: &mut W,
) -> Result<(), MealError> {
    let plan = match cmd {
        PlanCmd::Generate => service::generate(store, ideator)?,
        PlanCmd::Show => service::latest_plan(store)?,
        PlanCmd::Revise { feedback } => service::revise(store, ideator, feedback)?,
    };
    render_plan(out, &service::get_profile(store)?, &plan)
}

/// Handle `favorite` subcommands.
pub fn run_favorite<S: Store, W: Write>(
    store: &S,
    cmd: &FavCmd,
    out: &mut W,
) -> Result<(), MealError> {
    match cmd {
        FavCmd::Add { day, slot } => {
            let meal = service::add_favorite(store, *day, *slot)?;
            writeln!(out, "favorited: {}", meal.name).map_err(|e| werr(&e))
        },
        FavCmd::List => {
            for meal in service::favorites(store)? {
                writeln!(out, "{} ({})", meal.name, meal.slot.label()).map_err(|e| werr(&e))?;
            }
            Ok(())
        },
    }
}

/// Handle `shopping`.
pub fn run_shopping<S: Store, W: Write>(store: &S, out: &mut W) -> Result<(), MealError> {
    for item in service::shopping_list(store)? {
        writeln!(out, "{}: {} g", item.name, item.grams()).map_err(|e| werr(&e))?;
    }
    Ok(())
}
