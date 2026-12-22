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

## Leg 2 — P2 (CLI surface: `docparser parse`, JSON contract, exit codes 0/1/2)

- 2026-12-22 — Slice chosen: SPEC P2 of the renumbered cut (CLI surface — AC2/AC3 are the remaining CLI ACs; P3 hardening has no independent AC beyond AC6 which legs already keep green).
- 2026-12-22 — Red commit 3845b10: `tests/cli_tests.rs` — 11 integration tests pinning the CLI contract for units 02/03: AC2a `parse --help` exit 0 + usage text; AC2b unknown top-level flag exit 2; AC3a fixture `test_performance` → exit 0, `ok:true`, `pattern_index:2`, bindings object; AC3b `--bogusflag` → exit 1, `error:"no_match"`, unknown-flag triage in `message`; vocabulary-word no_match exit 1; declared flag `-v` binds alias `--version`; empty argv matches optional-only pattern (index 0); clap misuse (missing/absent `--usage-file`) exit 2; unreadable file → `io_error` exit 2; no `##?` block → `parse_error` exit 2. `cargo test --test cli_tests` exit 101 (0 passed).
- 2026-12-22 — Green commit 2572bcd: `main.rs` with clap builder API (matches pinned features std/help/error-context/usage — no derive; assumption A2 corrected in decisions.md). `--usage-file`/`-f` required; `[ARGS]...` `trailing_var_arg` + `allow_hyphen_values` so raw argv flags reach the matcher (AC3b stays exit 1 with matcher triage; `--` still passes literal `-h`). One JSON document per outcome (stdout match, stderr error); `try_get_matches` + `err.print()` (swallowing the error left `--help` silent — caught by AC2a). Tests green: 11 cli + 17 matcher + 12 parse = 40.
- 2026-12-22 — Lint hygiene en route to clean gates (no assertion changed): pre-existing P1 test lints fixed (`useless_vec` `&vec![…]` → slices in matcher_tests; unused imports pruned in parse_tests); needless lifetime elided in cli_tests. All workspace gates green at 2572bcd (E13-E15).
- 2026-12-22 — AC receipts on release binary (E14): `parse --help` exit 0; `--usage-file <bash fixture> test_performance` → `{"bindings":{},"matched":"pattern 2","ok":true,"pattern_index":2}` exit 0; `--bogusflag` → `{"error":"no_match","message":"unknown flag: --bogusflag (no usage pattern matched)"}` exit 1. NFR perf 0.002 s ≤ 50 ms. Repo gate (lint + static_analysis) exit 0 pre-commit.
- 2026-12-22 — Runner validators (E15): `phase-lint` PASS 4/4 (fingerprint 0c38152d…) · `unit-route 01` next P3 · `scaffold-contract` SCAFFOLD OK. Note: bunx-published agentic-workflow (5.0.0/5.0.3) lacks the `lane` family — runner calls go through the session's codemode `agentic_workflow_*` tools, which resolve the pinned runner.
- Commits: 3845b10, 2572bcd, 82e26a6 (docs: SPEC Log P3/E12-E15 + decisions A2 correction). Cargo.lock unchanged.
- Next: relay handoff leg 3 dispatched.
