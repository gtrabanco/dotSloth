# Baton — 01-rust-tooling

State: Active
Legs: 5 done → 6
Phase: coherence review attempt 1 done (APPROVAL WITHHELD — F1+F2 fix-now) —
next: correction leg 6 (fold F1+F2), then post-correction review (attempt 2)
Location: branch `feat/01-rust-tooling` @ 4681111 (pushed to origin; head
commits: 14c2bd2 review-findings, 84f73d7 relay record + baton, 4681111
SPEC/decisions receipts; origin also carries concurrent owner-automation
commits ac8608f, 82896a4, 71c4a1f — LOGS bookkeeping + pi-toolstate gitignore
only, left intact)
PR: #343 https://github.com/gtrabanco/dotSloth/pull/343 (base `main`, head
`feat/01-rust-tooling`, MERGEABLE, ubuntu CI matrix 5/5 green on runs
51131987520 + 51139615706; macOS jobs cancelled/queued — hosted-runner
capacity, environment not code; merge is the owner's call, repo hard rule)
Worktree: /home/agent/projects/dotSloth/.git/worktrees/feat-01-rust-tooling

Progress:
- SPEC P1-P4 all landed (legs 1-4). Coherence review attempt 1 ran this leg
  (status said review pending — leg 5 performed it, not a pass-on): whole
  relay vs charter + CLAUDE.md at 762e314.
- Review receipts (unit SPEC Log P6, E23-E24): ac-hash intact (cfbbfa97…
  reproduces with the E4 recipe; AC text byte-identical since cd5422e);
  AC1-AC6 all green at HEAD; README examples reproduce verbatim; library
  code panic-free on user input; deps pinned; commit hygiene clean; runner
  validators green (phase-lint PASS 4/4 fp 0c38152d…, unit-doc validate ok,
  scaffold-contract SCAFFOLD OK; unit-route refusal pre-merge is correct);
  non-goals honored (0 files under .github/, scripts/, shell/, bin/).
- Findings persisted in `docs/features/01-rust-tooling/review-findings.md`
  (review-change schema):
  - F1 (medium, fix-now) — legacy `docs/features/ROADMAP.md` rows 01-03 still
    `planned` with stale links #203/#204/#205 and docpars wording, directly
    contradicting the corrected `docs/ROADMAP.md` (#236/#237/#238,
    `in-progress`) this unit ships; CLAUDE.md names the legacy file the
    discovery roadmap and source of truth. Fix: sync rows 01-03 in
    `docs/features/ROADMAP.md` to the corrected consolidated rows — the
    unit's declared docs-index surface. Do not touch rows 04-12 (governance
    is F3/owner).
  - F2 (low, fix-now) — `docs/ROADMAP.md:45` Fixes row 268: PR link [#324]
    sits in the Depends-on column. Move to Description/status suffix.
  - F3/D3 (decision-required, owner, non-blocking) — two files both claim
    "single source of truth" (`docs/ROADMAP.md` vs `docs/features/ROADMAP.md`);
    repo-wide governance call, recorded in unit decisions.md D3. Not unit-01
    scope; do not resolve in this relay.
- CI verdict recorded: ubuntu matrix code-accurate green (two runs); macOS
  hosted-capacity environment pattern — surface to owner, no rerun-looping.
- Roadmap row 01 stays `in-progress` until merge (S3 satisfied pre-merge).

Remaining gaps:
- Correction leg 6: fold F1+F2 (`fold-findings` route — root-cause fix, gate
  green, commit/push, `folded: yes` rows; never reclassify). Then post-
  correction coherence review (fresh leg 7, attempt 2 of 3) verifies the
  folded rows and can approve → close-out.
- Close-out ladder after review approval: roadmap row 01 stays in-progress
  until merge; merging #343 is the owner's call (merge gate per CLAUDE.md).

Checks (leg-5 evidence; earlier at LEGS 3/4 batons):- Review battery E24: `cargo build --release` · `parse --help` · unknown-flag
  exit 2 · fixture test_performance → pattern 2 · --bogusflag → no_match
  exit 1 · `cargo test` 50/50 · repo gate lint+static_analysis exit 0 ·
  `cargo fmt --check` + `cargo clippy --all-targets -- -D warnings` exit 0 —
  all green at HEAD. ac-hash E23 reproduces (freeze recipe). phase-lint PASS
  4/4 fp 0c38152d… · unit-doc validate ok · scaffold-contract SCAFFOLD OK ·
  unit-route exit 1 (correct pre-merge refusal). PR CI: ubuntu 8/8 job matrix
  green across runs 51131987520 + 51139615706; macOS hosted-capacity
  (E22/E24). Post-record repo gate re-run at 14c2bd2: lint + static_analysis
  exit 0.

Environment notes (carried):
- Repo gate needs `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles` and
  shfmt+shellcheck on PATH (~/.local/bin toolstate).
- Cargo commands from `rust/`; repo gate from root.
- `runner <sub>` = codemode `agentic_workflow_run` with `{subcommand, args[]}`;
  `phase-lint` takes the plan path (`docs/features/01-rust-tooling/SPEC.md`)
  — passing a bare unit id yields a missing-plan BLOCKED with empty-slate
  fingerprint e3b0c44…; `unit-doc` op order is `<unit> <op>`.
- `gh` hint blocks are noise; check exit codes and JSON payloads.
- macOS CI: hosted-capacity environment pattern; ubuntu matrix is the
  code-accurate signal; surface to owner rather than rerun-looping.

Evidence: unit SPEC Log P6, E23-E24; review-findings.md (F1/F2/F3, verdict);
relay log leg 5; decisions.md D3. Prior legs: SPEC E1-E22, G1-G4.

Review: attempt 1 done, APPROVAL WITHHELD (budget 1 of 3 used) — next leg
corrects F1+F2, then attempt 2 (fresh leg) verifies folds; only concrete
corrections re-review.
Blockers: none (review verdict is the expected correction loop, not a stall)
