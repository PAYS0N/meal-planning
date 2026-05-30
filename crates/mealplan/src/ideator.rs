//! Meal ideation seam.
//!
//! The only LLM dependency in the system, reached solely through the
//! [`MealIdeator`] trait. [`FixedIdeator`] is a deterministic,
//! guideline-satisfying fake (used by tests and as the offline default);
//! [`SubprocessIdeator`] speaks the project-wide `CTX_AGENT_CMD` JSON
//! contract. Core logic never depends on a network or a model.

use std::io::Write as _;
use std::process::{Command, Stdio};

use crate::error::MealError;
use crate::food::{Ingredient, Macros, Meal, Slot};
use crate::guidelines::Targets;
use crate::units::{Bp, Mg};

/// What the ideator is asked to fill for one day.
#[derive(Debug, Clone)]
pub struct DayRequest {
    /// The day's nutritional targets.
    pub targets: Targets,
    /// Allergen / restriction terms to avoid.
    pub exclude: Vec<String>,
    /// Saved favorite meals the user wants folded in when sensible.
    pub favorites: Vec<Meal>,
    /// Free-text revision feedback, when revising an existing plan.
    pub feedback: Option<String>,
}

/// Proposes one day's meals for a request.
pub trait MealIdeator {
    /// Propose meals covering the day.
    ///
    /// # Errors
    ///
    /// [`MealError::Ideator`] if no usable proposal can be produced.
    fn propose_day(&self, req: &DayRequest) -> Result<Vec<Meal>, MealError>;
}

/// Midpoint of a milligram range, rounded.
fn mid(range: crate::guidelines::Range) -> Mg {
    Mg(crate::units::div_round(
        range.min.get() + range.max.get(),
        2,
    ))
}

/// Per-slot share of the day, in basis points (sums to 10000).
const fn slot_share(slot: Slot) -> Bp {
    match slot {
        Slot::Breakfast => Bp(2_500),
        Slot::Lunch => Bp(3_000),
        Slot::Dinner => Bp(3_500),
        Slot::Snack => Bp(1_000),
    }
}

/// Deterministic ideator: splits the target midpoints across the four
/// slots so the day lands inside every guideline band. No randomness, no
/// network — the offline default and the test oracle.
#[derive(Debug, Clone, Copy)]
pub struct FixedIdeator;

/// One slot's meal: `slot_share(slot)` of the day's macro envelope.
fn slot_meal(slot: Slot, day: &Macros) -> Meal {
    let s = slot_share(slot);
    let macros = Macros {
        protein: Mg(s.of(day.protein.get())),
        fat: Mg(s.of(day.fat.get())),
        carbs: Mg(s.of(day.carbs.get())),
        fiber: Mg(s.of(day.fiber.get())),
        sodium: Mg(s.of(day.sodium.get())),
    };
    Meal {
        name: format!("balanced {}", slot.label()),
        slot,
        ingredients: vec![Ingredient {
            name: format!("{} base", slot.label()),
            quantity: macros.protein.add(macros.fat).add(macros.carbs),
            macros,
        }],
    }
}

impl MealIdeator for FixedIdeator {
    fn propose_day(&self, req: &DayRequest) -> Result<Vec<Meal>, MealError> {
        let t = &req.targets;
        let day = Macros {
            protein: mid(t.protein),
            fat: mid(t.fat),
            carbs: mid(t.carbs),
            fiber: t.fiber_min,
            sodium: Mg(crate::units::div_round(t.sodium_max.get(), 2)),
        };
        Ok(Slot::all()
            .into_iter()
            .map(|slot| slot_meal(slot, &day))
            .collect())
    }
}

/// Ideator backed by the deployment `CTX_AGENT_CMD` (same contract as the
/// summarizer): a JSON `{"system","user"}` request on stdin, the model's
/// meal JSON on stdout.
#[derive(Debug, Clone)]
pub struct SubprocessIdeator {
    /// Command run via `sh -c`.
    command: String,
    /// Verbatim ideation prompt (loaded by the caller from a prompt file).
    system_prompt: String,
}

impl SubprocessIdeator {
    /// Build from an explicit command and the verbatim prompt text.
    #[must_use]
    pub const fn new(command: String, system_prompt: String) -> Self {
        Self {
            command,
            system_prompt,
        }
    }

    /// Run the agent command, returning its stdout.
    ///
    /// # Errors
    ///
    /// [`MealError::Ideator`] on spawn failure, non-zero exit, or empty
    /// output.
    fn run_agent(&self, user: &str) -> Result<String, MealError> {
        let payload = serde_json::json!({ "system": self.system_prompt, "user": user }).to_string();
        let out = self.invoke(&payload)?;
        if !out.status.success() {
            return Err(MealError::Ideator(format!(
                "agent exit {:?}",
                out.status.code()
            )));
        }
        let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if text.is_empty() {
            return Err(MealError::Ideator("empty agent output".to_owned()));
        }
        Ok(text)
    }

    /// Spawn the command, feed `payload` on stdin, collect its output.
    ///
    /// # Errors
    ///
    /// [`MealError::Ideator`] on spawn/IO failure.
    fn invoke(&self, payload: &str) -> Result<std::process::Output, MealError> {
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(&self.command)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| MealError::Ideator(e.to_string()))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(payload.as_bytes())
                .map_err(|e| MealError::Ideator(e.to_string()))?;
        }
        child
            .wait_with_output()
            .map_err(|e| MealError::Ideator(e.to_string()))
    }
}

impl MealIdeator for SubprocessIdeator {
    fn propose_day(&self, req: &DayRequest) -> Result<Vec<Meal>, MealError> {
        let user = serde_json::to_string(&request_payload(req))
            .map_err(|e| MealError::Ideator(e.to_string()))?;
        parse_day(&self.run_agent(&user)?)
    }
}

/// Static dispatch over the concrete ideators, so the service layer is
/// not generic over a trait object.
#[derive(Debug, Clone)]
pub enum AnyIdeator {
    /// The deterministic offline ideator.
    Fixed(FixedIdeator),
    /// The `CTX_AGENT_CMD`-backed ideator.
    Subprocess(SubprocessIdeator),
}

impl Default for AnyIdeator {
    /// Returns the deterministic offline ideator as the default.
    fn default() -> Self {
        Self::Fixed(FixedIdeator)
    }
}

impl MealIdeator for AnyIdeator {
    fn propose_day(&self, req: &DayRequest) -> Result<Vec<Meal>, MealError> {
        match self {
            Self::Fixed(i) => i.propose_day(req),
            Self::Subprocess(i) => i.propose_day(req),
        }
    }
}

/// The JSON the agent receives as its user message.
fn request_payload(req: &DayRequest) -> serde_json::Value {
    serde_json::json!({
        "energy_kcal": req.targets.energy.get(),
        "protein_mg": [req.targets.protein.min.get(), req.targets.protein.max.get()],
        "fat_mg": [req.targets.fat.min.get(), req.targets.fat.max.get()],
        "carbs_mg": [req.targets.carbs.min.get(), req.targets.carbs.max.get()],
        "fiber_min_mg": req.targets.fiber_min.get(),
        "sodium_max_mg": req.targets.sodium_max.get(),
        "exclude": req.exclude,
        "feedback": req.feedback,
    })
}

/// Parse the agent's day proposal (a JSON array of [`Meal`]).
///
/// # Errors
///
/// [`MealError::Ideator`] if the output is not the expected JSON.
pub fn parse_day(json: &str) -> Result<Vec<Meal>, MealError> {
    serde_json::from_str::<Vec<Meal>>(json)
        .map_err(|e| MealError::Ideator(format!("bad meal JSON: {e}")))
}
