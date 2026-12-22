# Baton — 01-rust-tooling

State: Active
Legs: 2 done → 3
Phase: P2 done (renumbered cut: P1-P3 of 4; P3 hardening next)
Location: branch `feat/01-rust-tooling` @ 82e26a6
Worktree: /home/agent/projects/dotSloth/.git/worktrees/feat-01-rust-tooling

Progress:
- SPEC P1 landed and verified (leg 1): `rust/` Cargo workspace (resolver 3,
  edition 2024), crate `docparser`; 7 verbatim usage fixtures; parser +
  matcher tests-first. Details in SPEC E5-E11.
- SPEC P2 landed and verified (leg 2, tests-first): clap (builder API, no
  derive) subcommand `parse` with `--usage-file`/`-f` (required) and
  `[ARGS]...` trailing pass-through (allow_hyphen_values) — argv flags reach
  the matcher, so unknown-flag triage keeps exit 1; literal `-h` passes via
  `--`. JSON contract: match → one stdout document
  `{ok:true,pattern_index,matched,bindings}`; no_match (incl. UnknownFlag
  triage) → one stderr document `{ok:false,error:"no_match",message}`;
  input errors (`io_error`, `parse_error`) → stderr JSON, exit 2; clap
  diagnostics → exit 2. 11 CLI integration tests; 40 workspace total.
- Roadmap rows 01-03 correct (#236/#237/#238, row 01 in-progress) — S3
  satisfied.
- A2 correction recorded in `docs/features/01-rust-tooling/decisions.md`:
  clap builder API, not derive (matches the P1 pin E11).

Remaining gaps (renumbered cut):
- P3 — hardening + `rust/README.md` (build/test steps; `docparser parse`
  contract for units 02/03 — the JSON shape is now implemented, document it
  1:1 from src/main.rs; degenerate blocks, repeated flags).
- P4 — PR against main with `Closes #236`; gate receipt.
- Then: coherence-review leg, close-out ladder.

Checks (all exit 0 at 82e26a6 unless noted):
`cargo test` (40/40: 11 cli, 17 matcher, 12 parse) ·
`cargo clippy --all-targets -- -D warnings` · `cargo fmt --check` ·
`cargo build --release` · AC receipts E14 (`parse --help` exit 0; fixture
`test_performance` → JSON match exit 0; `--bogusflag` → no_match JSON exit 1;
NFR perf 0.002 s ≤ 50 ms) · repo gate lint + static_analysis ·
`runner phase-lint` PASS 4/4 (fingerprint 0c38152d…) · `runner unit-route 01`
(next P3) · `runner scaffold-contract` SCAFFOLD OK

Environment notes:
- Repo gate needs `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles` and
  shfmt+shellcheck on PATH (provisioned in ~/.local/bin; toolstate).
- `runner <sub>` in pi sessions = codemode `agentic_workflow_run` /
  `agentic_workflow_phase_lint` tools. The bunx-published package (5.0.x)
  lacks the `lane` family — do not switch the runner pin for it.
- `runner unit-route` prints `relay: active (leg )` with empty leg id —
  cosmetic; packet + dispatch_relay carry leg identity.

Evidence: docs/features/01-rust-tooling/SPEC.md `## Log` lines P3, E12-E15
(plus leg-1 E5-E11, L2); A2 correction in decisions.md.

Review: pending (final review after P4 per relay-runner budget)
Blockers: none
