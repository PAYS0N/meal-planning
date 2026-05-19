# Working here

You are extending the `mealplan` crate. There is **no source on disk** —
do not `cat`/`ls`/`wc`/`find`/edit files for source; those paths are
empty. Source is reachable ONLY through the tools on your PATH:

- `ctx-access read <repo-path> --task-id <id>` — the ONLY way to see a
  file. The served output *is* the file (including one you just wrote);
  re-`read` a path after writing it to see current content.
- `ctx-access write <repo-path> <content> --task-id <id>` — replaces the
  whole file. REQUIRES a prior `read` of that exact path in this task;
  after ANY write, `read` the path again before writing it again.
- `ctx-verify [package]` — formats, builds, lints, and tests in one
  shot. The task is done when it prints `{"status":"pass"}`. It does
  **not** take `--task-id`; scope by package name, e.g.
  `ctx-verify mealplan`.

Lint regime (fix by **refactoring first**, not by suppressing):

- `#[allow(...)]` is banned anywhere.
- Function ≥30 lines (hard ≥80) / file ≥250 lines (hard ≥400): extract
  or split to get under the tier. Only if genuinely irreducible, a
  single-line `// rationale: <why>` directly above the `fn` (or atop the
  file, after the `//!` block) clears the *soft* tier. Multi-line
  rationale is not recognized; the hard tier never clears.
- `unwrap`/`expect`/`panic` only in `#[test]`/`#[cfg(test)]` code; build
  test fixtures from public struct literals, not `Ctor::new(..).expect()`.
- Mirror the existing module/command structure.

Do only the task in your launch prompt. Finish when `ctx-verify`
(scoped to the package) is `{"status":"pass"}`.
