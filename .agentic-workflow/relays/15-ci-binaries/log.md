# Log — 15-ci-binaries

## Leg 0 — bootstrap (conductor session, 2026-12-26)

- Owner invoked `unit-lane --from-issue 346`. Lane open completed in commits
  7cdf21c + c2eb220: pre-spec (`docs/pre-spec/2026-12-26-ci-binaries.md`,
  questions: none), SPEC in legacy unit-doc shape (ac-hash
  `e515bc537fd3060c029bd98eb1fe47432fe5a26e74a95a528255138db952f3c9`),
  triage block pasted verbatim, phase-lint PASS (fingerprint
  `854fabf2bec383ae1c263c505555378a21b8c6bec59d30b5292dfddf1cb3acce`),
  roadmap row 15 registered in both ROADMAP files, branch
  `feat/15-ci-binaries` pushed.
- Owner answered the relay-seam question (ask `ea5e8618`, 2026-12-26):
  **relay legs**. Baton set `Active` per that answer; leg 1 seeds phase P1.
- Legs: 4 = 3 execution phases (P1 ci.yml+VERSION, P2 release.yml, P3
  docs/roadmap) + 1 coherence review.
- Transport: resolved by `agentic_workflow_dispatch_relay` at dispatch (this
  entry is the dispatch-transport record placeholder — the receipt line is
  appended by each leg before its handoff).
- Final duty for the coherence-review leg (leg 4), before `State: Complete`:
  push the branch, open the PR with `Closes #346` and the unit doc as
  verification record, post the `/review-change` receipt at the PR head,
  record `Review: receipt current at <40-hex>[ · pr <url>]`, and run
  `runner relay check 15-ci-binaries` to PASS.
- Next: leg 1 runs P1 (tier: cheap, per triage Tiers line) under
  `/execute-phase`'s contract — gate → commit → evidence rows → progress
  line in the unit doc — refreshes the baton, appends `## Leg 1`, and
  dispatches leg 2 (P2) as its final operational action.

## Leg 1 — P1 (ci.yml triggers + VERSION + legacy-job retirement, 2026-12-26)

- Slice chosen: P1 only (the baton's seeded phase). Wrote `tests/ci/workflows.bats`
  first (15 assertions: VERSION shape + workspace/crate version pinning, push
  paths filter, pull_request, no manual-only note, no legacy `build` job, no
  DOTLY_* leftovers, non-gating `performance` job, cargo core, gate jobs kept,
  no `run_cargo` gate) — red 12/14 at HEAD 02e26a8, then implemented.
- Implementation: root `VERSION` = `0.1.0` (equals `rust/Cargo.toml`
  `workspace.package.version`; `docparser`/`dot-cli` carry literal `0.1.0`,
  `sloth-cli`/`sloth-lib` use `version.workspace = true`); `.gitattributes`
  pins `VERSION` to `eol=lf`; `.github/workflows/ci.yml` `on:` block replaced
  with `push` (main + paths `rust/**`, `bin/**`, `installer`, `VERSION`),
  `pull_request` (main), non-gating `workflow_dispatch`; the #345 manual-only
  note and the `run_cargo` dispatch gate are gone; the legacy `build` job
  (Install + ZSH/BASH speed tests + DOTLY_* env leftovers) is retired and the
  speed test became the non-gating ubuntu `performance` job (`continue-on-error:
  true`, hyperfine install, `SLOTH_PATH=$PWD ./bin/dot shell bash
  test_performance` — the CLAUDE.md bench command, with `DOTFILES_PATH` exported
  because sourcing `github.sh` requires it). `format`, `static-analysis`,
  `lint`, `test` (bats) and `cargo` (workspace build + tests) kept verbatim.
- Lane pick recorded for S5: the speed test was MOVED to a non-gating
  `performance` job (not dropped) — ubuntu only, macOS legs not restored
  (assumption A3). The `installer`-bootstrapping Install step was dropped with
  the legacy job; `cargo` is the core job.
- Checks at ca14ec4 + 41143ba: `bats tests/ci/workflows.bats` 15 ok ·
  `bats --recursive tests/` 231 ok / 0 not ok (230 before this leg) ·
  `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD ./scripts/core/lint` exit 0 ·
  `./scripts/core/static_analysis` exit 0 · `action-validator .github/workflows/ci.yml`
  exit 0 (mpalmer 0.9.0 release binary; the npm package of that name is an
  unrelated squatter and `bunx action-validator` fails) · `relay check
  15-ci-binaries` PASS fp 6637cb7f · `relay obligations` FAIL (O3–O8 open, expected)
  · `unit-doc 15-ci-binaries validate` ok · `phase-lint` PASS fp 854fabf2
  unchanged (P1/P2/P3 still 6/6).
- Record writes: SPEC `## Evidence` +4 rows, `## Progress log` +P1 entry,
  obligations O1/O2 `planned` → `verified`; `decisions.md` gained the
  `path-protection-records@1` block justifying the new protected-path test
  file `tests/ci/workflows.bats` (a new P1 file, not a frozen edit).
- Commits: `ca14ec4 feat(ci): re-enable push/PR triggers with path filter,
  retire legacy build job (P1)`; `41143ba docs(unit): 15-ci-binaries P1
  evidence rows + progress line`.
- Next: leg 2 runs P2 (`.github/workflows/release.yml` — gate tag==VERSION
  fail-closed, 6-combo matrix with `cross` for freebsd, publish A1 tarballs +
  `checksums.txt` + forge Latest + `stable` tag move; local linux-x86_64
  package leg + action-validator receipts).
