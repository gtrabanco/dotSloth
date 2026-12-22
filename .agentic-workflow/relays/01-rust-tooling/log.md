# Relay log — 01-rust-tooling

## Leg 0 — bootstrap (lane conductor)

- Scope: lane open turn — no phase executed. Unit doc, ledgers, index, triage. Owner answered relay legs; baton Active, leg 1 pending.
- Checks: scaffold-contract OK · needs-input Pending none · turn-contract ok · relay check pending.

## Bootstrap

- 2026-12-22 — lane conductor opened the unit: worktree `.git/worktrees/feat-01-rust-tooling` on branch `feat/01-rust-tooling`; unit doc + ledgers committed (3766b12, 4e58b49, 78671db, cd5422e, 102e48f, 19b1c46); triage + risk tier receipts in SPEC `## Log`.
- 2026-12-22 — owner answered **relay legs** at the `ask` seam (question f9a46610); baton set `State: Active`, `Legs: none → 1`, `Phase: P1`.

## Leg 1 — P1 (rust workspace + docparser, tests-first)

- 2026-12-22 — Slice chosen: SPEC P1 (scaffold + fixtures + tests-first + roadmap fix). Roadmap rows 01-03 were already correct from lane open; verified via `runner unit-route 01` and row inspection (#236/#237/#238, row 01 in-progress).
- 2026-12-22 — Red commit b7ed249: `rust/` Cargo workspace (resolver 3, edition 2024, pins clap 4.6.10 / serde 1.0.230 / serde_json 1.0.157), `crates/docparser` with 7 verbatim fixtures (scripts shell bash/zsh, package add, core lint/loader, bin dot/up) and 29 tests (12 parse + 17 matcher). `cargo test` exit 101 (14 unresolved-import errors: API absent).
- 2026-12-22 — Green commit 61e930f: parser (usage lines → UsageSpec: program normalization, positionals with `...`, flags, optional/required groups, `[<x>...]` repeats; parse-time option-arg enrichment from usage-line adjacency), matcher (word-stream + flag vocabulary; pairs from the options table; first-match-wins; strict no-clap-rescue adjacency; UnknownFlag triage). `cargo test` 29/29 green; clippy -D warnings 0; fmt --check 0; release build 0. Discriminating run recorded (mutated unknown-flag triage → 1 test FAILED, restored green).
- 2026-12-22 — Cut repair (L2 in unit Log): `## Tasks` carried duplicate P1/P2 bullets (pre-existing defect from lane open: unit-doc grammar is one bullet per phase number; box-4 also flagged two-file task). Renumbered P1-P4, validators/S-links preserved verbatim; phase-lint PASS 4/4, scaffold-contract SCAFFOLD OK, unit-route exit 0 (next P3, relay: active leg 1). No AC text changed; ac-hash untouched.
- 2026-12-22 — Repo gate green (AC5 default satisfied early): lint + static_analysis exit 0 with `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles`; shfmt 3.12.0 + shellcheck 0.10.0 provisioned via ~/.local/bin toolstate (PATH-dependent, documented in SPEC E9).
- Commits: b7ed249, 61e930f, a4568ad (E5-E11 receipts), 6268712 (Tasks renumber), 9b8c58d (log P-line note). Doc receipts: SPEC.md L2, P2, E5-E11.
- Next: phase P2/P3/P4 per renumbered cut (CLI surface → hardening/README → PR); relay handoff leg 2 dispatched.
