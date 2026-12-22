# Baton — 01-rust-tooling

State: Active
Legs: 3 done → 4
Phase: P3 done (renumbered cut: P1-P3 of 4; P4 = PR next)
Location: branch `feat/01-rust-tooling` @ ce8db09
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
- SPEC P3 landed and verified (leg 3, tests-first): degenerate usage blocks
  rejected — patterns with conflicting program tokens are a new
  `ParseError::ProgramMismatch`, bare `...` and multi-element repeated groups
  (`[-f foo]...`) are `UnhandledConstruct`; `[-v]...` / `(-v | -q)...`
  ellipsis-after-group parses as a repeating flag group (`take_group_repeat`),
  replacing the old smuggled `Program("...")` encoding. 10 hardening tests;
  `rust/README.md` documents the `docparser parse` contract 1:1 from
  `src/main.rs` (JSON shapes, exit 0/1/2, `--` pass-through, binding policy)
  for units 02/03. 50 workspace tests.
- Roadmap rows 01-03 correct (#236/#237/#238, row 01 in-progress) — S3
  satisfied.
- A2 correction recorded in `docs/features/01-rust-tooling/decisions.md`:
  clap builder API, not derive (matches the P1 pin E11).

Remaining gaps (renumbered cut):
- P4 — PR against main with `Closes #236`; gate receipt (O3 is the one
  obligation still `planned`; push + `gh pr create --body-file`, repo gate
  green pre-create).
- Then: coherence-review leg, close-out ladder.

Checks (all exit 0 at ce8db09 unless noted):
`cargo test` (50/50: 11 cli, 10 hardening, 17 matcher, 12 parse) ·
`cargo clippy --all-targets -- -D warnings` · `cargo fmt --check` ·
`cargo build --release` · AC receipts E19 (`parse --help` exit 0; fixture
`test_performance` → JSON match exit 0; `--bogusflag` → no_match JSON exit 1;
NFR perf 0.004 s ≤ 50 ms) · repo gate lint + static_analysis ·
`runner phase-lint` PASS 4/4 (fingerprint 0c38152d…) · `runner unit-route 01`
(next P4) · `runner unit-doc 01-rust-tooling validate` ok ·
`runner scaffold-contract` SCAFFOLD OK

Environment notes:
- Repo gate needs `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles` and
  shfmt+shellcheck on PATH (provisioned in ~/.local/bin; toolstate).
- `runner <sub>` in pi sessions = codemode `agentic_workflow_run` with
  `{subcommand, args[]}` (bare `args` string is rejected by validation). The
  bunx-published package (5.0.x) lacks the `lane` family — do not switch the
  runner pin for it.
- `runner unit-route` prints `relay: active (leg )` with empty leg id —
  cosmetic; packet + dispatch_relay carry leg identity.
- Obligation ledger statuses use the closed vocabulary (`verified`); the
  plan-done guard rejects free-form wording like `done — E…`.

Evidence: docs/features/01-rust-tooling/SPEC.md `## Log` lines P4, E16-E20
(plus leg-1 E5-E11, leg-2 E12-E15, L2); A2 correction in decisions.md.

Review: pending (final review after P4 per relay-runner budget)
Blockers: none
