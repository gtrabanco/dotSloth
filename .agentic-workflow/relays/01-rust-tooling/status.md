# Baton — 01-rust-tooling

State: Active
Legs: 1 done → 2
Phase: P1 done (renumbered cut: P1-P3 of 4; P2 CLI next)
Location: branch `feat/01-rust-tooling` @ 9b8c58d
Worktree: /home/agent/projects/dotSloth/.git/worktrees/feat-01-rust-tooling

Progress:
- SPEC P1 landed and verified. `rust/` Cargo workspace (resolver 3, edition
  2024) with crate `docparser`; 7 verbatim usage fixtures from real scripts;
  parser + matcher implemented tests-first (red b7ed249 → green 61e930f,
  discriminating run recorded in SPEC Log E5/E6). 29 tests green; clippy
  `-D warnings` and `fmt --check` clean; `cargo build --release` exit 0.
- Roadmap rows 01-03 correct (#236/#237/#238, row 01 in-progress) — S3
  satisfied.
- Repo gate (AC5) verified green this leg: `./scripts/core/lint` and
  `./scripts/core/static_analysis` exit 0 (SPEC E9).
- Unit-doc Tasks renumbered to one-bullet-per-phase (P1-P4) after phase-lint
  blocked on the pre-existing duplicate-phase cut; validators and S-links
  preserved; SPEC L2 records the repair with receipts.

Remaining gaps (renumbered cut):
- P2 — CLI surface: clap subcommand `parse`, JSON match/error shape, exit
  codes 0/1/2, integration tests for AC2/AC3 (assert_cmd/predicates already
  in dev-deps; main.rs is a stub).
- P3 — hardening + `rust/README.md` (build/test steps; `docparser parse`
  contract for units 02/03; degenerate blocks, repeated flags).
- P4 — PR against main with `Closes #236`; gate receipt.
- Then: coherence-review leg, close-out ladder.

Checks (all exit 0 at 9b8c58d unless noted):
`cargo test` (29/29) · `cargo clippy -- -D warnings` · `cargo fmt --check` ·
`cargo build --release` · `runner phase-lint docs/features/01-rust-tooling/SPEC.md`
(4/4 PASS) · `runner scaffold-contract` SCAFFOLD OK · `runner unit-route 01`
(next P3, relay: active leg 1) · repo gate lint + static_analysis

Environment notes:
- Repo gate needs `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles` and
  shfmt+shellcheck on PATH (E9; gate auto-install is interactive — provision
  in ~/.local/bin or equivalent before running P4's gate receipt).
- crate API: `docparser::parse(text) -> Usage { spec, description }`,
  `matcher::match_argv(&spec, argv) -> Result<MatchResult::Match{bindings}, MatchError>`.

Evidence: docs/features/01-rust-tooling/SPEC.md `## Log` lines L2, P2, E5-E11
(decisions D1/D2, assumptions A1-A3 in decisions.md remain current).

Review: pending (final review after P4 per relay-runner budget)
Blockers: none
