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

## Leg 3 — P3 (hardening: degenerate blocks + repeated flags; `rust/README.md`)

- 2026-12-22 — Slice chosen: SPEC P3 (renumbered cut — hardening + README), the
  only remaining pre-PR gap (`unit-route 01` next P4; `rust/README.md` absent).
- 2026-12-22 — Tests FIRST (red commit e2ae5a4): `tests/hardening_tests.rs`
  (10 tests): 5 degenerate-block rejections (program mismatch between usage
  lines → new `ParseError::ProgramMismatch`; pattern without program token →
  `NoProgramToken`; unbalanced bracket, lone `...`, multi-element repeated
  group `[−f foo]...` → `UnhandledConstruct`) + binding-contract pins (repeated
  value flag keeps last value under all three keys) + CLI hardening (`-f`
  short spelling; repeated flag binds count; degenerate block → `parse_error`
  exit 2; empty argv vs all-required-flags block → `no_match` exit 1). Red:
  `cargo test` compile error E0599 (`ProgramMismatch` absent) — tests-first
  proof.
- 2026-12-22 — Green commit 185f4b1: parser `ProgramMismatch` variant +
  program-consistency loop replacing first-pattern extraction; `append_plain`
  rejects bare `...`; new `take_group_repeat` handles `[-v]...` /
  `(-v | -q)...` ellipsis-after-group as a repeating flag group (single-flag
  branches only — anything else stays `UnhandledConstruct`). Finding en route:
  `repeated_flag_lands_in_the_repeated_key` regressed — the old parser
  smuggled the dangling `...` of `[-v]...` into a fake `Program("...")`
  element it never noticed; fixed to the model's `Group.repeat` field (no
  assertion weakened; semantics corrected to the fixture grammar). All gates
  green: `cargo test` 50/50 (11 cli + 10 hardening + 17 matcher + 12 parse),
  fmt/clippy/release clean (E17/E18).
- 2026-12-22 — `rust/README.md` (docs commit 9a84e7e): build/test steps;
  `docparser parse` contract documented 1:1 from `src/main.rs` — synopsis,
  reserved options vs `[ARGS]` pass-through (`--` for literal `-h`), binding
  policy (vocabulary, aliases, value flags last-wins, repeat counts,
  first-match-wins, strict adjacency), output/exit-code table (0/1/2, JSON
  shapes, clap diagnostics on misuse), examples, typed parser/matcher errors;
  library-use snippet for units 02/03. Link typo fixed in-file (#238). Tier:
  passive (readback).
- 2026-12-22 — Runner validators (E20): `phase-lint` PASS 4/4 (fingerprint
  0c38152d…, unchanged) · `unit-route 01` → next P4 · `scaffold-contract`
  SCAFFOLD OK · `unit-doc 01-rust-tooling validate` ok, no violations · repo
  gate lint + static_analysis exit 0 (E9 env). AC receipts re-run on the
  release binary (E19), NFR perf 0.004 s ≤ 50 ms.
- Commits: e2ae5a4 (red), 185f4b1 (green), 9a84e7e (README), ce8db09 (SPEC
  evidence: P4 log line, E16-E20, obligations O1/O2/O4 → verified; ledger
  first edit attempt used unledgered status wording `done — E…`, rejected by
  the plan-done guard, flipped to the closed `verified` vocabulary instead).
- Next: relay handoff leg 4 dispatched (P4 = PR against main with
  `Closes #236`).

## Leg 4 — P4 (push, PR #343 against main with `Closes #236`, gate receipt)

- 2026-12-22 — Slice chosen: SPEC P4, the last task row (`unit-route 01`
  next P4; O3 the one remaining obligation, status `planned`). All ACs were
  re-verified green before any forge action (E21) so the PR lands with every
  receipt fresh.
- 2026-12-22 — Reality check: `origin/main` (f01a6ec) == merge-base, so the
  24-commit branch is cleanly mergeable; no PR existed for the head; `gh`
  authenticated as gtrabanco.
- 2026-12-22 — Branch pushed (`git push -u origin feat/01-rust-tooling`, HEAD
  1934097 → origin). PR #343 opened against `main`: title
  `feat(01-rust-tooling): Rust CLI tooling workspace — docparser (Closes
  #236)`; body written to a mktemp Markdown file, passed via `--body-file`
  (never shell-escaped), rendered body verified after creation — signature
  line present, `Closes #236` verbatim, AC receipt table E to G. Body discloses
  honestly: #236 was closed by the owner 2026-07-08 (referencing commits
  29f8d77/6aeaceb), so the auto-close keyword is inert; kept verbatim per the
  P4 task. No merge performed — repo hard rule: merging requires explicit
  human permission.
- 2026-12-22 — CI receipt, run 51131987520 attempt 1: ubuntu matrix 5/5 pass
  (Format 12 s, Lint 22 s, Static analysis 10 s, Build 50 s, Tests 28 s);
  macOS jobs completed/cancelled at 15 m — check-run annotations: "The job
  was not acquired by Runner of type hosted even after multiple attempts" and
  notice "Due to capacity constraints, jobs targeting macOS arm64 runners may
  experience longer queue times" → hosted-runner capacity, not code. Diagnosed
  before recording; `gh run rerun 51131987520 --failed` issued; macOS jobs
  re-queued at leg end. `mergeable=MERGEABLE` throughout; mergeState BLOCKED
  pending re-queued checks only.
- 2026-12-22 — Repo verification gate re-run at the spec-evidence commit
  (G4): `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles ./scripts/core/lint` ·
  exit 0 · `./scripts/core/static_analysis` · exit 0 (E9 toolstate).
- 2026-12-22 — Runner validators (post-record commit): `phase-lint` PASS 4/4
  (6/6 boxes per phase, per-phase fingerprints) · `unit-doc 01-rust-tooling
  validate` ok, no violations · `scaffold-contract authoring
  docs/features/01-rust-tooling/SPEC.md --workspace .` → SCAFFOLD OK
  (ACCEPTANCE ABSENT note, informational — matches E20's receipt form) ·
  `unit-route 01` exit 1: "all phases recorded but status is 'in-progress'
  (not 'done') — settle the index or roadmap status before routing to
  close-out" — semantically correct while PR #343 is unmerged; the index row
  settles at merge, not before. (First `unit-route` attempt also flagged the
  pre-existing template mismatches via `scaffold-contract check` form —
  `_TEMPLATE/SPEC.md` shape, not this unit's doc; `authoring` form is the
  receipt used since G1.)
- 2026-12-22 — CI addendum before handoff: rerun attempt 2 repeats the
  environment pattern (Build macos-latest queued; Tests/Format macos-latest
  completed/cancelled again — same hosted-runner acquisition failure). Full
  ubuntu matrix stays green. Successor guidance in baton stands; evidence cap
  reached for this leg.
- Commits: 7e35a53 (SPEC evidence P5/E21/E22/G4, O3 → verified, #343 link in
  References), 35cfe8b (relay leg-4 record), 9f3f82c (runner receipts). Forge:
  pushed branch, PR #343 created, one `rerun --failed`.
- Next: relay handoff leg 5 dispatched — CI verdict + coherence review;
  merging #343 stays with the owner.

## Leg 5 — coherence review attempt 1 (whole relay, 0→1 of 3 review budget)

- 2026-12-22 — Slice chosen: the charter's coherence-review leg (status said
  review pending, so leg 5 performs it). CI verdict read first: PR #343 run
  51139615706 (triggered by leg-4 doc pushes) — ubuntu matrix 5/5 pass;
  macOS 3 jobs queued at check time (not cancelled this attempt), same
  hosted-capacity environment pattern per E22; PR MERGEABLE. No rerun-loop —
  ubuntu is the code-accurate signal; record only.
- 2026-12-22 — ac-hash integrity re-verified (E23): declared cfbbfa97…
  reproduces at HEAD and at the freeze commit (cd5422e) with the E4 recipe
  (content-after-header → next-header−2 + "\n\n"); AC text byte-identical
  across the relay. First naive slice mismatched — recipe replication before
  verdict, no AC change ever occurred.
- 2026-12-22 — Coherence battery on HEAD (E24): AC1-AC6 all green (build,
  --help, unknown-flag exit 2, fixture match pattern 2, --bogusflag no_match
  exit 1, cargo test 50/50, repo gate, fmt, clippy -D warnings); README
  examples reproduce verbatim; no panics/unwrap on user input in library
  code (main.rs expect/unreachable are clap-structure-guaranteed); deps
  pinned in workspace manifest; commit hygiene clean (no AI stamps); runner
  validators: phase-lint PASS 4/4 (fp 0c38152d…), unit-doc validate ok,
  scaffold-contract SCAFFOLD OK, unit-route correctly refuses close-out
  pre-merge; non-goals honored (0 files under .github/, scripts/, shell/,
  bin/).
- 2026-12-22 — Verdict APPROVAL WITHHELD: F1 (medium, fix-now) — legacy
  `docs/features/ROADMAP.md` rows 01-03 still `planned` with stale links
  #203/#204/#205, contradicting the corrected `docs/ROADMAP.md` and the
  unit's own Impact claim; CLAUDE.md names the legacy file the discovery
  roadmap. F2 (low, fix-now) — `docs/ROADMAP.md:45` fix row 268 has `done ·
  [#324]` in the Depends-on column. Both persisted in
  `docs/features/01-rust-tooling/review-findings.md` (fix-now route). F3/D3
  (decision-required, owner): two files both claim
  "single source of truth" — governance decision outside unit 01, recorded in
  unit decisions.md as D3. Corrections stay out of this review to keep it
  independent (relay skill).
- Commits: 14c2bd2 (review-findings.md + SPEC P6/E23/E24 + D3). Gate green.
- Next: correction leg 6 folds F1+F2 (root-cause fix, gate, commit/push,
  folded: yes rows) — then post-correction review (attempt 2, fresh leg 7)
  folds remaining rows and can approve; attempt budget 1 of 3 used. Merge of
  #343 remains the owner's call.
