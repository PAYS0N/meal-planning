//! Argv parsing and dispatch — a thin adapter over [`crate::service`].
//!
//! Split into submodules so each file stays within the file-length tier:
//! a render module formats plans, a handlers module executes
//! subcommands. No `println!`; output goes through a writer.

mod handlers;
mod render;

use std::io::Write;

use clap::{Args, Parser, Subcommand};

use crate::error::MealError;
use crate::ideator::{AnyIdeator, FixedIdeator, SubprocessIdeator};
use crate::profile::{Activity, Profile, Sex};
use crate::store::Store;

/// The meal planner CLI.
#[derive(Debug, Parser)]
#[command(name = "mealplan", about = "WHO/FAO-aligned weekly meal planner")]
pub struct Cli {
    /// What to do.
    #[command(subcommand)]
    command: Command,
    /// Ideator backend: `fixed` (offline, deterministic) or `agent`.
    #[arg(long, default_value = "fixed", global = true)]
    ideator: String,
    /// Directory holding `meal-ideator.md` (for `--ideator agent`).
    #[arg(long, default_value = "prompts", global = true)]
    prompts: String,
    /// Path to the JSON state file.
    #[arg(long, default_value = "meal-state.json", global = true)]
    state: String,
}

impl Cli {
    /// The configured state-file path.
    #[must_use]
    pub fn state_path(&self) -> std::path::PathBuf {
        std::path::PathBuf::from(&self.state)
    }
}

/// Top-level operations.
#[derive(Debug, Subcommand)]
enum Command {
    /// Profile management.
    #[command(subcommand)]
    Profile(ProfileCmd),
    /// Plan generation/inspection/revision.
    #[command(subcommand)]
    Plan(PlanCmd),
    /// Favorite-meal management.
    #[command(subcommand)]
    Favorite(FavCmd),
    /// Print the shopping list for the latest plan.
    Shopping,
}

/// Flags for `profile set` (flattened so the variant stays small).
#[derive(Debug, Args)]
pub(crate) struct ProfileArgs {
    /// Age in years.
    #[arg(long)]
    age: u32,
    /// `male` or `female`.
    #[arg(long)]
    sex: String,
    /// Body mass, kilograms.
    #[arg(long)]
    weight_kg: i64,
    /// Height, centimetres.
    #[arg(long)]
    height_cm: i64,
    /// sedentary|light|moderate|active|very-active.
    #[arg(long)]
    activity: String,
    /// Allergen to exclude (repeatable).
    #[arg(long = "allergy")]
    allergies: Vec<String>,
    /// Restriction tag (repeatable).
    #[arg(long = "restrict")]
    restrictions: Vec<String>,
}

/// Flags for `profile edit`; all fields optional — omitted fields keep their current value.
#[derive(Debug, Args)]
pub(crate) struct EditProfileArgs {
    /// Age in years.
    #[arg(long)]
    age: Option<u32>,
    /// `male` or `female`.
    #[arg(long)]
    sex: Option<String>,
    /// Body mass, kilograms.
    #[arg(long)]
    weight_kg: Option<i64>,
    /// Height, centimetres.
    #[arg(long)]
    height_cm: Option<i64>,
    /// sedentary|light|moderate|active|very-active.
    #[arg(long)]
    activity: Option<String>,
    /// Allergen to exclude (repeatable; replaces the list when any are supplied).
    #[arg(long = "allergy")]
    allergies: Vec<String>,
    /// Restriction tag (repeatable; replaces the list when any are supplied).
    #[arg(long = "restrict")]
    restrictions: Vec<String>,
}

/// Profile subcommands.
#[derive(Debug, Subcommand)]
pub(crate) enum ProfileCmd {
    /// Set (replace) the profile.
    Set {
        /// The profile fields.
        #[command(flatten)]
        args: ProfileArgs,
    },
    /// Edit individual fields of the current profile.
    Edit {
        /// The fields to change.
        #[command(flatten)]
        args: EditProfileArgs,
    },
    /// Show the current profile.
    Show,
}

/// Plan subcommands.
#[derive(Debug, Subcommand)]
pub(crate) enum PlanCmd {
    /// Generate a new seven-day plan.
    Generate,
    /// Show the latest plan with guideline status.
    Show,
    /// Revise the latest plan from feedback.
    Revise {
        /// Free-text feedback.
        #[arg(long)]
        feedback: String,
    },
}

/// Favorite subcommands.
#[derive(Debug, Subcommand)]
pub(crate) enum FavCmd {
    /// Save a meal from the latest plan (0-based day and slot index).
    Add {
        /// Day index 0-6.
        #[arg(long)]
        day: usize,
        /// Slot index 0-3 (breakfast..snack).
        #[arg(long)]
        slot: usize,
    },
    /// List saved favorites.
    List,
}

/// Map a `--sex` string to [`Sex`].
pub(crate) fn parse_sex(s: &str) -> Result<Sex, MealError> {
    match s.trim().to_lowercase().as_str() {
        "male" => Ok(Sex::Male),
        "female" => Ok(Sex::Female),
        other => Err(MealError::Profile(format!("unknown sex {other:?}"))),
    }
}

/// Map an `--activity` string to [`Activity`].
pub(crate) fn parse_activity(s: &str) -> Result<Activity, MealError> {
    match s.trim().to_lowercase().as_str() {
        "sedentary" => Ok(Activity::Sedentary),
        "light" => Ok(Activity::Light),
        "moderate" => Ok(Activity::Moderate),
        "active" => Ok(Activity::Active),
        "very-active" | "very_active" => Ok(Activity::VeryActive),
        other => Err(MealError::Profile(format!("unknown activity {other:?}"))),
    }
}

/// Build a validated profile from the parsed `profile set` fields.
///
/// # Errors
///
/// [`MealError::Profile`] for an unknown sex/activity or invalid field.
pub(crate) fn build_profile(args: &ProfileArgs) -> Result<Profile, MealError> {
    Profile::new(
        args.age,
        parse_sex(&args.sex)?,
        args.weight_kg,
        args.height_cm,
        parse_activity(&args.activity)?,
        &args.allergies,
        &args.restrictions,
    )
}

/// Build the selected ideator.
///
/// # Errors
///
/// [`MealError::Ideator`] if `agent` is selected but `CTX_AGENT_CMD` or
/// the prompt file is unavailable.
pub(crate) fn build_ideator(kind: &str, prompts_dir: &str) -> Result<AnyIdeator, MealError> {
    match kind {
        "fixed" => Ok(AnyIdeator::Fixed(FixedIdeator)),
        "agent" => {
            let cmd = std::env::var("CTX_AGENT_CMD")
                .map_err(|_| MealError::Ideator("CTX_AGENT_CMD not set".to_owned()))?;
            let prompt = std::fs::read_to_string(format!("{prompts_dir}/meal-ideator.md"))
                .map_err(|e| MealError::Ideator(format!("prompt unreadable: {e}")))?;
            Ok(AnyIdeator::Subprocess(SubprocessIdeator::new(cmd, prompt)))
        },
        other => Err(MealError::Ideator(format!("unknown ideator {other:?}"))),
    }
}

/// Execute the parsed command.
///
/// # Errors
///
/// Propagates any [`MealError`] from the service layer or writer.
pub fn run<S: Store, W: Write>(store: &S, cli: &Cli, out: &mut W) -> Result<(), MealError> {
    let ideator = build_ideator(&cli.ideator, &cli.prompts)?;
    match &cli.command {
        Command::Profile(p) => handlers::run_profile(store, p, out),
        Command::Plan(p) => handlers::run_plan(store, &ideator, p, out),
        Command::Favorite(f) => handlers::run_favorite(store, f, out),
        Command::Shopping => handlers::run_shopping(store, out),
    }
}
