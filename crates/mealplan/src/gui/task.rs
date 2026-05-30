//! Background-thread plumbing for blocking service calls.
//!
//! `service::generate` and `service::revise` may spawn subprocesses and
//! take seconds. They run in a worker thread that owns its own
//! [`JsonFileStore`] and [`AnyIdeator`] (both stateless / cheaply built
//! per call); the UI polls a channel each frame and calls
//! [`egui::Context::request_repaint`] on the worker to wake the event
//! loop.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use eframe::egui;

use crate::cli;
use crate::error::MealError;
use crate::plan::WeekPlan;
use crate::service;
use crate::store::JsonFileStore;

/// A reply from the worker thread to the UI.
pub enum WorkerMsg {
    /// Result of a `generate` or `revise` request.
    PlanReady(Result<WeekPlan, MealError>),
}

/// Spawn a worker that runs `service::generate` and returns the receiver.
pub fn spawn_generate(
    ctx: egui::Context,
    state_path: PathBuf,
    ideator_kind: String,
    prompts_dir: String,
) -> Receiver<WorkerMsg> {
    spawn_plan(ctx, state_path, ideator_kind, prompts_dir, None)
}

/// Spawn a worker that runs `service::revise` with `feedback`.
pub fn spawn_revise(
    ctx: egui::Context,
    state_path: PathBuf,
    ideator_kind: String,
    prompts_dir: String,
    feedback: String,
) -> Receiver<WorkerMsg> {
    spawn_plan(ctx, state_path, ideator_kind, prompts_dir, Some(feedback))
}

/// Shared spawner: `feedback = None` -> generate, `Some(_)` -> revise.
fn spawn_plan(
    ctx: egui::Context,
    state_path: PathBuf,
    ideator_kind: String,
    prompts_dir: String,
    feedback: Option<String>,
) -> Receiver<WorkerMsg> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = run_job(&state_path, &ideator_kind, &prompts_dir, feedback.as_deref());
        ctx.request_repaint();
        let _: Result<(), _> = tx.send(WorkerMsg::PlanReady(result));
    });
    rx
}

/// Synchronous body of a plan job.
fn run_job(
    state_path: &Path,
    ideator_kind: &str,
    prompts_dir: &str,
    feedback: Option<&str>,
) -> Result<WeekPlan, MealError> {
    let store = JsonFileStore::new(state_path.to_path_buf());
    let ideator = cli::build_ideator(ideator_kind, prompts_dir)?;
    feedback.map_or_else(
        || service::generate(&store, &ideator),
        |text| service::revise(&store, &ideator, text),
    )
}
