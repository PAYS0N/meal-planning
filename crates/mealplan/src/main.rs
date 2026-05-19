//! `mealplan` binary entry point.
//!
//! Thin shell: parse argv, build the JSON file store from `--state`, run
//! the command, map errors to an exit code. Output goes through stdout's
//! handle; this `main.rs` is the only place print-style IO is permitted.

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;
use mealplan::cli::{run, Cli};
use mealplan::store::JsonFileStore;

/// Best-effort stderr line, then exit `code`.
fn fail(msg: &str, code: u8) -> ExitCode {
    // Best-effort: nothing actionable if the error channel itself fails.
    let _: Result<(), std::io::Error> = writeln!(std::io::stderr().lock(), "{msg}");
    ExitCode::from(code)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let store = JsonFileStore::new(cli.state_path());
    let mut out = std::io::stdout().lock();
    match run(&store, &cli, &mut out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(&format!("error: {e}"), 1),
    }
}
