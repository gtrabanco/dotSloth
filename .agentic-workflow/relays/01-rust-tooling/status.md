# Baton — 01-rust-tooling

State: Active
Legs: 4 done → 5
Phase: P4 done (renumbered cut P1-P4 all landed; PR open) — remaining: PR CI
verdict + coherence-review leg
Location: branch `feat/01-rust-tooling` @ 9f3f82c (pushed to origin, tracking)
PR: #343 https://github.com/gtrabanco/dotSloth/pull/343 (base `main`, head
`feat/01-rust-tooling`, MERGEABLE, 24 commits, +1135 −26, body carries
`Closes #236` + AI signature)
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
- SPEC P4 landed (leg 4): branch pushed (1934097) and PR #343 opened against
  `main` with `Closes #236` — body via `--body-file`, rendered body verified;
  #236 closed by owner 2026-07-08 (commits 29f8d77/6aeaceb) so the keyword is
  inert, kept per P4 task/repo convention. Repo gate green pre-create (G4);
  obligations O1-O4 all `verified`. No merge performed (repo hard rule).
- Roadmap rows 01-03 correct (#236/#237/#238, row 01 in-progress) — S3
  satisfied.
- A2 correction recorded in `docs/features/01-rust-tooling/decisions.md`:
  clap builder API, not derive (matches the P1 pin E11).

Remaining gaps:
- PR #343 CI verdict: run 51131987520 attempt 1 — ubuntu 5/5 pass, macOS 3
  jobs cancelled at 15 m (hosted-runner capacity: "not acquired by Runner of
  type hosted", arm64 queue-timeout notice); rerun (attempt 2) repeated the
  same macOS cancellations before handoff — environment, not code (full
  ubuntu matrix green). Successor: read the verdict at
  <https://github.com/gtrabanco/dotSloth/actions/runs/51131987520>; if macOS
  ever lands green, PR state = CI-clean + mergeable. If macOS cancels again
  on a later push, it is the same environment — surface to the owner rather
  than rerun-looping; the ubuntu matrix is the code-accurate signal.
- Coherence-review leg (charter): whole-relay final review, then close-out.
- Close-out ladder after review: roadmap row 01 stays in-progress until merge;
  merging #343 is the owner's call (merge gate per CLAUDE.md).

Checks (recent leg-4 evidence; earlier at LEGS 3 baton of ce8db09):
Pre-PR at 1934097: `cargo test` 50/50 (11 cli, 10 hardening, 17 matcher,
12 parse) · `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings`
· `cargo build --release` — all exit 0 (E21). Repo gate `SLOTH_PATH=$PWD
DOTFILES_PATH=$HOME/.dotfiles ./scripts/core/lint` + `static_analysis` exit 0
(G4, E9 toolstate: shfmt 3.12.0 + shellcheck 0.10.0 in ~/.local/bin). AC
receipts live at E19. Post-push PR #343 checks run 51131987520: ubuntu
Format/Build/Lint/Static analysis/Tests pass; macOS cancelled by capacity →
rerun issued (E22). Runner at ce8db09: `phase-lint` PASS 4/4 (fingerprint
0c38152d…) · `unit-route 01` next P4 · `unit-doc 01-rust-tooling validate`
ok · `scaffold-contract` SCAFFOLD OK.

Environment notes:
- Repo gate needs `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles` and
  shfmt+shellcheck on PATH (provisioned in ~/.local/bin; toolstate).
- cargo commands run from `rust/` (workspace manifest), repo gate from root.
- `runner <sub>` in pi sessions = codemode `agentic_workflow_run` with
  `{subcommand, args[]}` (bare `args` string is rejected by validation). The
  bunx-published package (5.0.x) lacks the `lane` family — do not switch the
  runner pin for it.
- `runner unit-route` prints `relay: active (leg )` with empty leg id —
  cosmetic; packet + dispatch_relay carry leg identity.
- Obligation ledger statuses use the closed vocabulary (`verified`); the
  plan-done guard rejects free-form wording like `done — E…`.
- `gh` CLI emits verbose hint blocks on many calls; they are noise, not
  errors — check exit codes and JSON payloads.

Evidence: docs/features/01-rust-tooling/SPEC.md `## Log` lines P1-P5, E1-E22,
G1-G4, L1/L2 (PR receipts: P5, E21, E22, G4; references carry the #343 link);
A2 correction in decisions.md.

Review: pending (coherence-review leg is next; final-review budget: 0 of 3
attempts used)
Blockers: none
