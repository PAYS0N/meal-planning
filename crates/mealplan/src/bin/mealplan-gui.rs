//! `mealplan-gui` binary entry point.
//!
//! Thin shell mirroring [`crate::main`]: parse argv, build a GUI
//! [`mealplan::gui::Config`], run the event loop, map any error to a
//! stderr line and an exit code.

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;
use mealplan::gui::{self, Cli, Config};

/// Best-effort stderr line, then exit with `code`.
fn fail(msg: &str, code: u8) -> ExitCode {
    // Best-effort: nothing actionable if the error channel itself fails.
    let _: Result<(), std::io::Error> = writeln!(std::io::stderr().lock(), "{msg}");
    ExitCode::from(code)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let cfg = Config {
        state_path: cli.state_path(),
        ideator_kind: cli.ideator,
        prompts_dir: cli.prompts,
    };
    match gui::run(cfg) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(&format!("error: {e}"), 1),
    }
}
