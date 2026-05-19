# Reference Project — CLI Meal Planner

Placeholder until `ctx-access` (done) and `ctx-check` are working and the
summarization runner exists. This is the system's end-to-end smoke test:
it is built entirely through `ctx-access`, verified through `ctx-check`,
and summarized by the summarizer agent. See `docs/SPEC.md` § Reference
project for the sealed definition (rev 3).

## Scope

A CLI meal planner that:

- Captures a user nutritional profile (weight, age, gender, activity,
  allergies, dietary restrictions) and persists it permanently.
- Generates a one-week meal plan close to the WHO/FAO dietary guidelines.
- Saves favorite meals and incorporates them into future plans.
- Revises an existing plan from free-text user feedback.
- Emits a full shopping list aggregated from a plan.

The core ideation step (proposing meals for a profile + constraints) is an
LLM call.

## Hard design constraints

These are not negotiable; they are what make this a valid test of the
rule set rather than just an app.

1. **Integer / fixed-point numerics only.** kcal as integers, nutrients
   as integer milligrams, energy ratios as basis points (1% = 100 bp),
   explicit documented rounding at every boundary. `float_arithmetic` is
   denied and stays denied. Capture where this is clean and where it is
   genuinely painful — that judgement is a primary output.
2. **LLM behind a `MealIdeator` trait**, with a deterministic in-memory
   fake for all tests. Same seam pattern as `Env`/`Summarizer` in
   `ctx-access`. The non-deterministic boundary never enters the testable
   core.
3. **Network/client quarantined** behind that trait. Expect to widen
   `deny.toml` (license allowlist, `multiple-versions`/`skip-tree`)
   deliberately; that exercise is wanted.
4. Persistence is local file IO (profile + favorites + saved plans),
   typed errors (no `Box<dyn Error>` in library modules).

Target ~2000-4000 LoC across multiple modules so the context tree has
several levels and the lint thresholds bite.

## Procedure

1. Initialize the project from `template/`.
2. Write `intent.md` describing the planner's purpose and the constraints
   above.
3. Run agent tasks under `ctx-access` to add modules; verify each via
   `ctx-check`.
4. Run the summarization agent; inspect `.ctx`/`rollup.ctx`; revise
   prompts. Repeat. Note what is intolerable.

## Findings (first build, 2026-05-18)

Built end-to-end under the full regime: `ctx-check` PASS on all six gates
(clippy pedantic/nursery/restriction, fmt, doc, rationale,
workspace-lints, no-allow); 13 hermetic tests pass; CLI verified offline
(every generated day scores 0 — all macros within WHO/FAO bands, energy
exact). `ctx-summarize` generated the mirrored `.context` tree, closing
the loop.

- **Integer/fixed-point — the central question — is a clear YES.** The
  whole domain (Mifflin-St Jeor, Atwater 4/4/9, WHO/FAO % bands → mg)
  closed cleanly with `i64` milligrams + basis points and a single
  `div_round` (i128 internally, round-half-away-from-zero). Total cost of
  the float ban: ~one helper. The only non-obvious move was scaling
  Mifflin-St Jeor ×4 to clear the 6.25 coefficient (one documented line).
  Result is *more* auditable than floats, and exactness fell out (score
  0). Not intolerable; arguably clarifying.
- **Most-triggered / highest-tax lint: `clippy::missing_const_for_fn`**
  (nursery) — fired repeatedly on pure constructors/helpers; pure churn,
  low signal, but mechanical. Next: `redundant_pub_crate`,
  `needless_pass_by_value`, `too_long_first_doc_paragraph`,
  `field_reassign_with_default`, `format_push_string`. None
  *counterproductive*, but `missing_const_for_fn` is the one that most
  earns a "soft tier" reconsideration.
- **`// rationale:` vs smaller functions:** every 30+ line non-test
  function was genuinely reducible by extraction (no rationale needed in
  library code). The escape hatch was used only twice, both for linear
  test scenarios that are legitimately irreducible. The 250-line
  file-length tier correctly forced `cli.rs` into a 3-file module — a
  real structural improvement, not a workaround. The soft tiers worked
  as intended.
- **Dependency friction did NOT materialize** — quarantining the LLM
  behind the subprocess-contract seam meant `mealplan` pulls only
  clap/serde/serde_json/thiserror. This validates the seam decision; the
  anticipated `cargo-deny` blast radius never happened (and cargo-deny
  is still uninstalled, unchanged).
- **New lint-interaction finding:** clippy's
  `allow-unwrap/expect-in-tests` exempt only `#[test]`/`#[cfg(test)]`
  bodies — NOT free helper fns in integration `tests/` files. Test
  helpers had to construct via public struct literals instead of
  `Constructor::new(...).expect(...)`. Non-obvious; worth a documented
  test convention.
- **Still open (need a real agent loop, not this build):** whether the
  chain-read access pattern slows agents intolerably, and whether
  generated summaries are usable vs. correct-but-useless. Both require
  running real `ctx-access`/`ctx-summarize` tasks with a real
  `CTX_AGENT_CMD`; the stub demo only proved the wiring composes.

## Findings (caged real agent, 2026-05-19)

The open item above is now closed. A **blinded billed Sonnet agent**
ran inside the CTX cage (no source on disk; only brokered
`ctx-access`/`ctx-verify`; no CTX context) and implemented the
`profile edit` subcommand — `ctx-verify mealplan` → `{"status":"pass"}`,
independently re-verified host-side (CTX ADR-031).

- **The chain-read pattern was tolerable.** The agent completed a
  multi-file feature (`cli/mod.rs`, `cli/handlers.rs`) reading only via
  `ctx-access read`; the served chain (summaries + source) was
  sufficient context.
- **The source jail held under a real agent**, at a cost of a few
  turns: it tried `cat`/`wc` (got nothing — the jail), then settled on
  re-`read`. Pre-empted now by a project `CLAUDE.md`.
- **Doctrine worked on a cold agent.** With no prior CTX exposure it
  refactored to the length tiers instead of reaching for
  `// rationale:`, and recovered correctly from write-requires-prior-
  read. The lint regime and access invariants are self-evident enough
  to follow.
- **Tooling friction:** `ctx-verify` takes a package name, not
  `--task-id` (the agent assumed parity with `ctx-access`, then
  self-corrected). Now documented in `CLAUDE.md`; a tolerant flag or
  clearer error is a candidate improvement.
