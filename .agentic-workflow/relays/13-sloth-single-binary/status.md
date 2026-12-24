# Baton — 13-sloth-single-binary

State: Active
Legs: 6 → 7
Phase: done
Location: branch `feat/13-sloth-single-binary` @ 1bff0c7 (review-attempt-1
findings commit, pushed to origin) — PR #348 open, delivery head still
4e259e5 (code); worktree `../dotSloth-feat/13-sloth-single-binary`
Progress: P1 + P2 + P3 + P4 + P5 complete; PR #348 (`Closes #342`); roadmap
row 13 → `done · [#348]`; obligations 8/8 verified (`relay obligations` PASS).
Coherence review **attempt 1 of 3 done: REVIEW-FAIL (cycle 1)** — findings
R1–R7 persisted in the unit doc `## Findings`; typed `review-change:fail`
verdict receipt posted at 1bff0c7 (`review-receipt verify` exit 0).
- Review coverage: fused axes session (code/security/perf/brand/docs) +
  isolated review-verify session (live AC re-verification); topology
  `fused-inline` per `ceremony review topology` (standard tier). Battery
  re-run at the review head (E39): 209 pass / fmt 0 / clippy 0 / release
  build 0 / repo gate 0. AC9-literal, AC5, AC6, AC7-negative, AC1/AC11/AC12
  re-verified live (E40); ac-hash re-derives exactly (`scaffold-contract
  authoring` OK); diff-guard exceptions G1/G2/G3 reviewed and accepted
  (tests-first doubles counts; the phase contracts hold).
Evidence: SPEC Log E24–E40, G1–G4; findings table R1–R7; PR receipt comment
(`review-change:fail` cycle 1, findings 3) at the head of PR #348.
Checks: `relay check` PASS; `relay obligations` 8/8 PASS; battery E39 all
green; verdict receipt current at 1bff0c7.
Review: attempt 1 of 3 → REVIEW-FAIL. Remaining attempts: 2 (post-correction
reviews only), corrections must land before attempt 2; attempt 2 focuses on
the corrections + changed evidence.
Blockers: none — the fail route is the normal ladder: fold + re-review.

Open findings (SPEC `## Findings`, full impact text there):
- **R1 (high, AC4, fix-now)** — `sloth sloth <script> -v` oracle parity:
  version pick sorts lexicographically vs the oracle's `sort -Vr` (live
  divergence: `1.9.0` wins over `1.10.0`); the `SCRIPT_NAME` prefix the
  oracle emits (docs.sh:24-27) is dropped despite runner.rs:128's docstring
  promising it; multi-line `#?` headers space-join where the oracle echoes
  lines; mid-line `SCRIPT_VERSION` matches shell awk but not `strip_prefix`.
  The P2 oracle receipt (runner_tests `version_matches_the_bash_oracle_...`,
  E16) pins only the single-line fixture — receipts overstate parity.
- **R2 (low, AC2, fix-now)** — unresolvable-install path: `sloth dot` prints
  `Could not find where the .Sloth is installed.` while `bin/dot` prints
  `Could not find the .Sloth source code.` (live-verified, both `-h` and an
  unresolved `<ctx> <script>`; exit codes match).
- **R3 (low, decision-required, owner)** — clap's built-in `help` subcommand
  falls through to the unknown-argv arm: `sloth help` / `sloth help dot`
  render help but exit 2. AC9's literal wording (`--help`) is satisfied;
  needs the owner's call (clap convention is 0) or a battery-line fix.
- **R4–R7 (low, proposals)** — redundant `is_some_and` re-check in `run_dot`;
  three-step `kept.append` dance in `run_up` (one `extend` suffices, order
  verified); dead `up_env` with a misleading docstring; dead
  `OpenOutcome::argv()` + `clipboard::plan`'s discarded `self_dir` with a
  false "symmetry" docstring claim.

Next leg (7): fold the fix-now rows R1+R2 (and cheaply R4/R5/R6/R7) with
tests-first batteries covering each live-verified oracle divergence, gate,
commit, push; then leg 8 performs re-review attempt 2 of 3 over the
corrections + changed evidence. Attempt count and receipts carry forward.
R3 needs an owner decision on `help`'s exit code (option: keep exit 2 and
record it in `decisions.md` as the deliberate clap fall-through, or special-
case `help` → exit 0 in main.rs) — the deciding leg records the decision in
the unit doc Log (`D<n>`) and resolves the row's route.
