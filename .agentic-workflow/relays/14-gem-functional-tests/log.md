# Log — 14-gem-functional-tests

## Leg 0 — bootstrap (conductor session, 2026-12-25)

- Owner invoked `unit-lane --from-issue 273`. Pre-spec written at
  `docs/pre-spec/2026-12-25-gem-functional-tests.md`; claims verified at base
  `b021803`: dependency feature 09 (mock-harness) merged via PR #303,
  `tests/helpers/mock.sh` provides `mock_command`/`clear_mocks` (verified live);
  grep-guard tests 5-6 present in `tests/package/gem.bats`; suite green pre-change
  (6 ok, bats 1.14.0).
- Feature folder `docs/features/14-gem-functional-tests/` from `_TEMPLATE`,
  triage block pasted verbatim into Evidence, obligations O1–O5 in Tasks,
  phase-lint PASS ×2 (fingerprint 5583c0c4…).
- Branch `feat/14-gem-functional-tests` + worktree `../dotSloth-14-gem-functional-tests`
  created; base for diff-guard: `b021803`.
- Relay-seam question asked the owner; owner answered **relay legs** (2026-12-25).
  Baton set Active; leg 1 seeds phase P1. Transport resolved at dispatch by
  `agentic_workflow_dispatch_relay`.
- Next: ~~on owner answer "relay" → set `State: Active`, dispatch leg 1~~ → **done**:
  `State: Active` set, leg 1 (P1 functional rewrite) dispatched as the session's
  final operational action. Leg 1: run P1 under `/execute-phase`'s contract,
  commit, record evidence + progress in the unit doc, refresh the baton, append
  `## Leg 1`, dispatch leg 2 (P2) as its final operational action.

## Leg 1 — P1 (functional rewrite of tests 5-6 in tests/package/gem.bats)

- Slice: P1 per the charter leg order — convert the two grep-based regression
  guards (tests 5-6) into functional tests of `gem::update_apps` using
  `mock_command` (exit 1 empty; exit 0 empty; exit 0 populated), keep the #265
  false-positive and stderr-discard regressions, remove the grep bodies.
- Implemented at 8fbc2c2: `tests/package/gem.bats` now 9 tests — `setup()`
  clears mocks, binds `DOTLY_LOG_FILE` to `$BATS_TEST_TMPDIR/dotly.log`,
  sources `gem.sh` + `log.sh` + `output.sh`; `_strip_ansi` strips colour codes
  before text assertions. Three scenario tests + two regression tests:
  (a) exit 1 empty → status 1 + "Error checking for updates (exit code 1)",
  never "Already up-to-date"; (b) exit 0 empty → status 0 + "Already
  up-to-date"; (c) exit 0 `rails (7.1.0 < 7.2.1)` → status 0 + `♦️  rails` /
  `└ 7.1.0 -> 7.2.1` + `log::file` records "Updating ♦️ gem app: rails";
  false-positive (exit 1 + error text on stdout never parsed); stderr-discard
  (exit 0 + stderr text never parsed). `gem.sh` byte-identical at 8fbc2c2 vs
  b021803.
- Records: SPEC `### Obligations` O1–O4 → `verified` (O5 P2 `planned`),
  Evidence rows AC1–AC6 + G1 diff-guard exception (466 lines > 400 · 10 files
  > 8 — dominated by unit-doc/evidence carriers and mandated tests; no
  production code touched; not shrunk per anti-gaming), Progress entry dated
  22:05, section order fixed so `unit-doc validate` → ok (was misordered since
  bootstrap). `decisions.md` gained the `path-protection-records@1` block
  justifying the `tests/package/gem.bats` edit (P1, execute-phase).
- Checks at 8fbc2c2: `SLOTH_PATH=$PWD bats tests/package/gem.bats` 9 ok ·
  `bats --recursive tests/` 206 ok / 0 not ok · `./scripts/core/lint &&
  ./scripts/core/static_analysis` exit 0 · `phase-lint` PASS both phases,
  fingerprint 5583c0c4… unchanged · `unit-doc 14-gem-functional-tests validate`
  ok · mutation probes: restoring `2>&1` fails test 9, removing the exit-code
  check fails tests 5/8 (mutations reverted; `gem.sh` clean).
- Decisions: keep `log::file` call assertion via the throwaway DOTLY_LOG_FILE
  (the harness has no per-invocation recorder); `_strip_ansi` helper local to
  the file (output.sh emits ANSI codes around text).
- Next leg: P2 (gate & verify) per leg order; review attempt 1 of 3 pending
  after P2. Dispatch `leg: "2"` as the final operational action.

## Leg 2 — P2 (gate & verify)

- Slice: P2 per the charter leg order — verification gate + full suite, phase-lint the unit doc, flip O5, refresh Evidence/Progress, diff-guard against base `b021803`.
- Ran at 8fbc2c2, recorded at cef8c17: `SLOTH_PATH=$PWD bats tests/package/gem.bats` 9 ok · `SLOTH_PATH=$PWD bats --recursive tests/` 206 ok / 0 not ok · `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && ./scripts/core/static_analysis` exit 0 · `phase-lint docs/features/14-gem-functional-tests/SPEC.md` PASS, fingerprint 5583c0c4… unchanged · `unit-doc 14-gem-functional-tests validate` ok · `relevant-files --base b021803` PASS · `relay obligations` 5/5 verified PASS · `relay check` PASS.
- Records: SPEC `### Obligations` O5 → `verified`; G1 re-measured at P2 head — `diff-guard --base b021803 --unit 14` → `Lines: 504 > 400 · Files: 8 > 8`; the P1 reading (466 / 10) was taken while the packet files were still untracked. Exception stands, not shrunk (anti-gaming), no production code touched, `gem.sh` byte-identical. Progress entry dated 22:25; `## Next` now points at the coherence review.
- Note for the review: the SPEC `## Tasks` O3 row's own wording says `213+ ok` while the file suite measures 206 ok — carried from the frozen plan; the Evidence row (206 ok) is the measured one.
- Decisions: none new.
- Next leg: coherence review attempt 1 of 3 — the finish line's close-out ladder (push, PR with `Closes #273`, receipt at the PR head, `relay check` PASS, `State: Complete`) still untouched. Dispatch `leg: "3"` as the final operational action.

## Leg 3 — coherence review attempt 1 of 3 + close-out ladder (2026-12-25)

- Slice: the triage block's final duty — push branch, open PR with `Closes #273`,
  run the fresh-context coherence review (attempt 1 of 3), post the pass receipt
  at the PR head, `relay check` PASS, baton `State: Complete`.
- Ladder: gate re-run at leg-2 head `af83159` (lint 0, static_analysis 0,
  bats file 9 ok, recursive 206 ok / 0 not ok); pushed
  `feat/14-gem-functional-tests`; opened **PR #350** against `main` with the
  AC1–AC6 verification table, `Closes #273` (body verified via `gh pr view`);
  merge-tree vs `origin/main` clean.
- Review (isolated topology per `review-topology@1`, tier missing → isolated;
  `resolve-passes` → all three spawn:inline at the orchestrator model): axes
  **review-code**, **review-security**, **review-verify** each ran as a fresh
  context-clean subagent; skipped design/a11y/brand/seo/perf (no relevant
  surface — bash test-file + docs diff). All three → **PASS**.
- Verdict: **REVIEW-PASS** — 0 fix-now findings; 6 SUGGESTION report-only notes
  (never persisted, never blocking): teardown could guard `${DOTLY_LOG_FILE:-}`;
  `♦️  WARNING` assertion subsumed by the broader `WARNING` check;
  `_strip_ansi` provenance justified; mock harness heredoc-escaping advisory for
  a future harness unit (harness unchanged by this diff);
  `ac-hash: PENDING_STAMP` in the SPEC frontmatter; O3's frozen "213+ ok"
  validator wording vs measured 206 ok (Evidence row AC4 is the measured one).
  Review-verify independently re-ran the gate, both bats commands, a
  `--filter "gem::update_apps"` run and both mutation probes; per-criterion
  coverage AC1–AC6 all `met`, zero `none`-mapped hunks.
- Receipt: `review-receipt emit --pr 350 --head af8315928c46c0e293f8c7a7f25abb02b8c2777a
  --scope-base origin/main` → posted; `verify` → current (exit 0).
- Runner gaps recorded (same as the 341 precedent): pinned
  @gtrabanco/agentic-workflow@5.1.0-canary.20261216.1 lacks
  `self-supervising-diff` and `ceremony review cite`; the `ceremony review`
  ledger API requires a migrated `## Log`/`## Findings` carrier absent from
  this legacy-shape unit doc, so marks live here and the receipt on PR #350.
- `relay check 14-gem-functional-tests` → PASS (state Complete, legs 3 → 4,
  dispatch: none); `relay closeout` → PASS,
  `→ Next: /audit-pr https://github.com/gtrabanco/dotSloth/pull/350`.
- Worktree clean at af83159 (packet not touched); reviewed head = PR head.
- Finish line met. PR #350 stays OPEN — merge requires explicit human
  permission per CLAUDE.md merge gate; the closeout ladder routes `/audit-pr`
  next. Relay stop.
