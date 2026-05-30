//! Argv parsing for the `mealplan-gui` binary.
//!
//! Mirrors the global CLI flags (`--state`, `--ideator`, `--prompts`);
//! the GUI has no subcommands.

use std::path::PathBuf;

use clap::Parser;

/// Argv for the GUI binary.
#[derive(Debug, Parser)]
#[command(name = "mealplan-gui", about = "Native GUI for the meal planner")]
pub struct Cli {
    /// Ideator backend: `fixed` (offline, deterministic) or `agent`.
    #[arg(long, default_value = "fixed")]
    pub ideator: String,
    /// Directory holding `meal-ideator.md` (for `--ideator agent`).
    #[arg(long, default_value = "prompts")]
    pub prompts: String,
    /// Path to the JSON state file.
    #[arg(long, default_value = "meal-state.json")]
    pub state: String,
}

impl Cli {
    /// The configured state-file path.
    #[must_use]
    pub fn state_path(&self) -> PathBuf {
        PathBuf::from(&self.state)
    }
}
