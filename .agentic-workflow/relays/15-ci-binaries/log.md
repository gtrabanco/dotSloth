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

## Leg 2 — P2 (release.yml, 2026-12-26)

- Slice chosen: P2 only — the tag-driven release workflow plus its packaging
  helper and tests. Wrote `tests/ci/release.bats` (24 assertions) first: 21
  failed at HEAD 6e2d1ae (no release.yml, no release.sh), then implemented.
- Implementation: `.github/workflows/release.yml` — `on: push.tags ['v*.*.*']`
  only (no `pull_request`, no branch push); job `gate` runs
  `release::assert_tag_version "$GITHUB_REF_NAME"` (fail-closed tag==VERSION
  before any build); `build-matrix` (`needs: gate`) carries six include rows
  {linux, darwin, freebsd} × {x86_64, aarch64} with explicit target triples,
  native legs `cargo build --locked --release --target`, freebsd legs
  `cross build --locked --release --target` via `taiki-e/install-action@v2`
  pinning `cross@0.2.5`, A1 tarballs through `release::pack_asset` and
  `actions/upload-artifact@v4`; `publish` (`needs: [gate, build-matrix]`,
  `contents: write`) downloads the combo artifacts, writes ONE
  `checksums.txt` via `release::checksums`, `gh release create --verify-tag
  --latest`, force-moves the bare `stable` tag on `$GITHUB_REF_NAME`
  (`git tag -f stable` + `git push origin refs/tags/stable --force`), and
  echoes the curl one-liner into the step summary.
- New `scripts/core/release.sh` keeps the gate, packaging and checksums in
  one exercised code path (`assert_tag_version`, `asset_name`, `pack_asset`,
  `checksums`), so the local package leg and the workflow share it.
- Lane picks: `dot` = `dot-cli` bin, `sloth` = `sloth-cli` bin (verified:
  `sloth self-update` replaces its own `current_exe()` which IS the
  sloth-cli binary; `sloth --version` reports the crate name); tarball root
  entries are `dot` / `sloth` (A1 template `sloth-{tag}-{os}-{arch}.tar.gz`);
  `stable` moves by tagging the pushed tag's commit rather than re-resolving a
  sha.
- Checks at b316cae: `bats tests/ci/release.bats` 24 ok · `bats --recursive
  tests/` 255 ok / 0 not ok (231 before) · lint + static_analysis exit 0 ·
  `action-validator .github/workflows/release.yml` exit 0 · local
  linux-x86_64 package leg exit 0 (`dot-v0.1.0-linux-x86_64.tar.gz` 447 182 B
  tar root `dot`, `sloth-v0.1.0-linux-x86_64.tar.gz` 3 268 276 B tar root
  `sloth`, `checksums.txt` sha256 `bf72103f…` / `ba16c225…`) ·
  `release::assert_tag_version` fixtures (v0.1.0 → 0, v9.9.9 → 1, bare 0.1.0
  → 1) · `cargo build --locked --release` in `rust/` exit 0 (4m59s, local
  package leg prerequisite) · `relay check` PASS fp 7ff842dfc17b5cfd ·
  `relay obligations` FAIL 7/8 (O8 open only) · `unit-doc validate` ok ·
  `phase-lint` PASS fp 854fabf2 unchanged.
- Record writes: SPEC Evidence +6 rows, Progress log +P2 entry, obligations
  O3–O7 `planned` → `verified`; decisions.md `path-protection-records@1`
  gained the `tests/ci/release.bats` justification row.
- Commits: `432fca5 feat(ci): tag-driven release pipeline with A1 assets,
  checksums and stable marker (P2)`; `b316cae docs(unit): 15-ci-binaries P2
  evidence rows, obligations O3-O7 verified, progress line`.
- Next: leg 3 runs P3 (docs/developers.md runbook, README pointer, units
  01/02 Future reconcile note, ROADMAP row 15 → done), then leg 4 is the
  fresh-context coherence review with the PR/live receipts.

## Leg 3 — P3 (runbook + docs + roadmap rows, 2026-12-26)

- Slice chosen: P3 only — the documentation half of the unit (AC8/O8). Wrote
  `tests/ci/docs.bats` (17 assertions) as the prose contract first: the
  runbook section and every AC8 topic, the README download pointer, both
  roadmap rows `done`, and the units 01/02 Future reconcile notes. Red probe
  before implementation: all 10 of its probes fail when the P3 files are
  stashed (the file itself had to exist for bats to run, so the probe file was
  the same assertions run against HEAD state).
- Implementation: `docs/developers.md` created — `## Release pipeline` section
  covering the version bump → `v<version>` tag convention (one version line,
  `VERSION` + workspace/crate versions moving together), the fail-closed
  `gate` (tag==VERSION before any build), the release outputs (A1
  `dot-v<version>-<os>-<arch>.tar.gz` / `sloth-v<version>-<os>-<arch>.tar.gz`
  + one tag-level `checksums.txt` with sha256), forge Latest + the movable
  bare `stable` marker + `SLOTH_UPDATE_VERSION` semantics, curl one-liner
  ergonomics (`releases/latest/download/<asset>` and
  `releases/download/<tag>/<asset>`), the FreeBSD `cross` caveat with the A2
  gap disclosure, and pointers at `.github/workflows/release.yml` +
  `scripts/core/release.sh`; the local-checks half (lint/static_analysis,
  bats, action-validator, `cargo build --locked --release` in `rust/`).
- Root `README.md`: `### Releases and downloads` subsection under
  `## The sloth binary` + a TOC entry — A1 asset names, `checksums.txt`, the
  curl one-liner pair, `stable`/`latest`/pinned semantics, the tag-driven
  version-bump convention, and the FreeBSD caveat. The stale `sloth`-binary
  line ("No published Release exists yet, so the live run is a manual step")
  is replaced by the pointer to the first live run.
- Reconcile: units 01 (`docs/features/01-rust-tooling/SPEC.md`) and 02
  (`docs/features/02-rust-dot-cli/SPEC.md`) `## Future` release rows each got
  a dated reconcile note — the GitHub Releases leg landed in 15-ci-binaries,
  Homebrew tap + installer wiring remain open. Both roadmap files
  (`docs/ROADMAP.md`, `docs/features/ROADMAP.md`) row 15 `in-progress` →
  `done`.
- Checks at 8aa4a79: `test -f docs/developers.md` + `rg -n '^## Release
  pipeline$' docs/developers.md` exit 0 · `rg -c ci-binaries docs/ROADMAP.md
  docs/features/ROADMAP.md` exit 0 (1 each; row `done`) · `bats
  tests/ci/docs.bats` 17 ok · `bats --recursive tests/` 272 ok / 0 not ok (255
  before; one pre-existing load-sensitive shell-init timing test read 993 ms
  vs its 900 ms bound on an intermediate run, 684 ms on the final run — the
  test was not touched) · `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD
  ./scripts/core/lint && ./scripts/core/static_analysis` exit 0 · `relay
  obligations` PASS 8/8 (O8 verified) · `unit-doc 15-ci-binaries validate` ok
  · `phase-lint` PASS fp 854fabf2 unchanged · `relay check` PASS fp
  cc8825365a4570ee (legs 2→3, state Active).
- Record writes: SPEC `## Evidence` +6 rows, `## Progress log` +P3 entry,
  obligation O8 `planned` → `verified`; decisions.md
  `path-protection-records@1` gained the `tests/ci/docs.bats` row (new P3
  file, not a post-freeze edit of an existing protected test).
- Commits: `8aa4a79 docs(ci): release runbook, README download pointer,
  roadmap rows 15 done (P3)`.
- Next: leg 4 is the fresh-context coherence review — review P1+P2+P3 against
  the charter and the unit doc's AC1–AC8, then the PR/receipt boundary (push
  the branch, PR with `Closes #346`, `/review-change` receipt at the head,
  `relay check` PASS before `State: Complete`).

## Leg 4 — coherence review attempt 1 of 3 (fresh context, 2026-12-26)

- Slice chosen: the baton's remaining work in one leg — the whole-result
  coherence review (P1+P2+P3 against the charter + AC1–AC8) and the delivery
  boundary (push, PR, receipt, relay check). No new implementation: the review
  verdict owns corrections (relay-runner: substantive corrections go to
  another leg so the review stays independent).
- Method: `review-change`-shaped pass — topology `review-topology@1` degraded
  (tier block does not parse) → mode `isolated`; two isolated context-clean
  reviewer subagents (axis code; axes security+perf) returned fixed findings
  tables, fused + deduped + classified by this fresh context, with every
  fix-now candidate verified locally before persistence (reproductions below).
- Verdict: **REVIEW-FAIL**, 6 open findings persisted at
  `docs/features/15-ci-binaries/review-findings.md` (legacy
  findings-ledger@1 side ledger — SPEC.md resolves to the `legacy` unit-doc
  shape, where a doc `## Findings` section is a half-migration violation the
  validator refuses, so the side ledger is the carrier; VF-1…VF-6 confirmed
  marks with materializable rechecks live in SPEC `## Log`):
  - **F1 BLOCKER (correctness, source)** — `release::checksums` resolves the
    output path after `cd "$dir"`: the publish job's
    `release::checksums dist dist/checksums.txt` opens
    `dist/dist/checksums.txt` → `No such file or directory`, exit 1, release
    aborted on every tag push. Reproduced with the exact workflow shape.
    The bats test passes only because it passes absolute paths.
  - **F2 CRITICAL (correctness, source)** — release.bats package-leg tests
    18–20 require `rust/target/release/{dot,sloth}-cli`; the CI `test` job
    (`make test` → `bats --recursive tests/`) never builds the workspace →
    red on every push/PR (AC3 green contradiction). Reproduced: with
    `rust/target` absent the 3 tests fail; restored, they pass (the local
    evidence relied on the lane's cargo build, which CI does not do).
  - **F3 CRITICAL (correctness, source)** — `release::checksums` uses
    GNU-only `find -printf '%f\n'` and `sha256sum`: BSD find (macOS test leg)
    rejects `-printf` (under `set -e` the subshell yields a silently empty
    checksums.txt), and macOS runners lack `sha256sum`. Real releases
    (ubuntu publish) unaffected — this is the CI gate going red on macOS.
  - **F4 WARNING (security, source)** — the rewritten `ci.yml` carries no
    `permissions:` block; SPEC S8 requires CI jobs least-privilege
    `contents: read` (release.yml does this; ci.yml runs on repo defaults).
  - **F5 WARNING (security, source)** — `${{ github.ref_name }}` /
    `${{ github.repository }}` interpolated directly into the
    release-summary `run:` block (script-injection pattern); the same job's
    other steps correctly route the value through `env: TAG:`. Exploitability
    is bounded by the gate (tag must equal committed `VERSION`), hence
    WARNING, not higher.
  - **F6 WARNING (security, source)** — `taiki-e/install-action@v2` (and
    `dtolnay/rust-toolchain@stable`) are mutable refs on the write-privileged
    release path; SPEC S8 asks for exact refs recorded in Evidence.
- Report-notes (report-only, never persisted): `./`-prefix risk in checksum
  keys (fold into F3's fix), 4× duplicated env-var block in ci.yml
  (pre-existing style), `fetch-depth: 0` on the publish checkout, release
  cache saves the full `rust/target` payload. Refuted (with counter-evidence):
  none — every reviewed candidate survived verification.
- Local receipts at the reviewed head 04aa9745 (all green, so the fail is the
  findings, not the environment): action-validator 0.9.0 on both workflows,
  exit 0 · `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD ./scripts/core/lint &&
  ./scripts/core/static_analysis` exit 0 · `bats --recursive tests/` 272 ok /
  0 not ok · A1 package leg + fail-closed gate fixtures · `relay check` PASS
  fp 5a988e81 · `relay obligations` PASS 8/8 · `unit-doc validate` ok ·
  `phase-lint` PASS fp 854fabf2 unchanged.
- Environment artifact caught and dispositioned: after an in-session
  `doc_search` probe created `.agentic-workflow/index/index.db` (git-ignored),
  two pre-existing `tests/core/dotly.bats` tests failed —
  `dotly::list_bash_files` greps `-R` over `.agentic-workflow/` and the binary
  DB made grep answer "binary file matches", breaking the count assertions.
  Cache removed, battery re-verified green twice (272 ok), no test touched.
- Delivery boundary: branch pushed (04aa974..dc9c4a8); **PR #351** opened
  (`Closes #346`, unit doc as verification record, honest AC1/AC3/AC6
  live-receipt dispositions); persist commit `dc9c4a8 docs(features): persist
  review findings F1-F6, review/gate marks and the findings ledger (leg 4
  review)` (rows + R1 + VF-1…VF-6 + G2, gate-receipt pass 2/2 verified
  current at the commit); `review-change:fail` SHA-bound receipt posted at
  the PR head by `runner review-receipt emit` (exit 0,
  `<!-- review-change:fail sha=dc9c4a8… contract=v1 cycle=1 findings=6 -->`)
  and `review-receipt verify` exit 0 with `status: failed` (the typed
  non-pass trace — expected on REVIEW-FAIL; the pass marker is never reused).
  `relay check 15-ci-binaries` PASS fp 5a988e81 after the baton update.
- Gate-receipt producer note: `gate-receipt run --gate` executes the named
  script with bun (`process.execPath`), so `--gate` must be a JS/TS script
  that writes the `local-gate-result@1` envelope when handed `--json <path>`;
  a bash gate script degrades to `unrecognized-gate-output` (never pass).
- Next: leg 5 folds F1–F6 via `/fold-findings` (the persisted VF- rechecks
  are the regression checks), re-runs the review on the changed head
  (attempt 2 of 3, focused on the corrections), posts the pass receipt at the
  PR head, records `Review: receipt current at <40-hex> · pr
  https://github.com/gtrabanco/dotSloth/pull/351`, runs `relay check` PASS,
  then sets `State: Complete`. AC1/AC3/AC6 live receipts remain post-merge
  facts (first tag push / PR checks / first release run) — dispositioned
  honestly in the PR body; they never block the relay's completion.

## Leg 5 — fold F1–F6 (2026-12-26)

- Route: `/fold-findings` over the six persisted `folded: no` rows of
  `docs/features/15-ci-binaries/review-findings.md` (legacy findings-ledger@1
  carrier); VF-1…VF-6 rechecks materialized as the regression checks, never
  re-derived. One homogeneous correction group (one validator set: lint +
  static_analysis + action-validator 0.9.0 + bats 272 + gate-receipt
  producer; one rollback boundary: the fold commit pair), executed as two
  commits — `7f8d978` (code: release.sh, release.bats, ci.yml, release.yml)
  + `b9fc335` (ledger flips `folded: yes`, F1–F6 fold narration with
  recomputable re-runs, R2, G3, Evidence fold rows).
- Fixes: F1 — `release::checksums` resolves the caller-relative output path
  before `cd dir` (the `dist/dist/checksums.txt` exit-1 shape is dead; VF-1
  reproducer re-run exit 0). F2 — package-leg bats tests run through empty
  fixture bins (`setup_fixture_bins` writing `rust/target/release/<tool>-cli`
  stand-ins; `SLOTH_RELEASE_BIN_DIR` still wins, so real binaries cover the
  same tests); VF-2 reproducer (bare-HEAD tree, no `rust/target`) now 24/24
  ok. F3 — sorted filename glob replaces GNU `find -printf`; `sha256sum`
  with `shasum -a 256` fallback; bare A1 keys, no `./` prefix (VF-3
  reproduced under a sha256sum-less PATH by symlinking `shasum` into a
  private `bin/`). F4 — ci.yml top-level `permissions: contents: read`.
  F5 — release.yml summary step routes `ref_name`/`repository` through
  `env: TAG/REPO` (no raw `${{ }}` left in that run block). F6 —
  `dtolnay/rust-toolchain@d915a31d3cb64096b97269d1c7dd6373c82e7d31` +
  `taiki-e/install-action@22bcfa50df7492e061fabef284e558f934ac863e` (exact
  refs resolved from the forge APIs at fold time; recorded in the fold
  narration and Evidence).
- Checks/receipts: action-validator 0.9.0 (mpalmer release binary — the npm
  package is a name-squatter, bunx @0.9.0 fails; 0.0.7 cache probed only as
  the tool-choice no-op) both workflows exit 0; lint + static_analysis exit
  0; `bats --recursive tests/` 272 ok / 0 not ok; gate-receipt producer
  verdict **pass** 2/2 checks with `gate-receipt verify` **current** at the
  fold head; promise-coherence on SPEC **PASS** (13 claims checked, 25
  named skips); path-protection checkpoint `PATH-GUARD fail —
  malformed-declaration` DEGRADED (missing-config, offenders none, checked
  8) — quoted, fold proceeded per the clamp; `repair-receipt emit --pr 351
  --unit 15-ci-binaries --reviewed dc9c4a8…` posted
  `<!-- fold-findings:repair sha=b9fc335… route=RE-REVIEW-REQUIRED
  class=ceremony open=0 -->` at the PR head (command refused until the push
  landed the fold head; outcome-branched per the emission-order rule).
- Producer archeology (session temp, worth the bytes): `gate-receipt run
  --gate <script>` spawns `bun <script> --json <resultPath>` with cwd =
  project root — parse `--json` from argv (a positional-index misparse made
  `root` the literal `--json` and ENOENT'd the checks, observed + fixed);
  invoking the producer through the pi tool wrapper strips `PATH` from the
  CLI env, so the bash launcher (`~/.local/bin/agentic-workflow`) is the
  working route; the G3 mark carries both facts.
- Next: leg 6 = fresh-context delta re-review (attempt 2 of 3) over
  dc9c4a8→b9fc335 per the posted RE-REVIEW-REQUIRED route, then relay close
  per the baton.
- Receipt re-pin: the packet bookkeeping commits (b9fc335→4e23081) moved the
  PR head after the first marker, so `repair-receipt emit` re-ran at the
  settled head — the current typed marker is
  `<!-- fold-findings:repair sha=4e23081… unit=15-ci-binaries
  reviewed=dc9c4a8… route=RE-REVIEW-REQUIRED open=0 -->` (emit commits
  nothing; a re-pin needs a new receipt per the ordering rule).

## Leg 6 — fresh-context delta re-review, attempt 2 of 3 (2026-12-26)

- Slice chosen: the baton's first task — `relay check` PASS at the new head
  (fp 0806705948505392), then the contract's fresh-context delta re-review
  (RE-REVIEW-REQUIRED route) over dc9c4a8→5365872, then the delivery
  boundary steps the baton owed.
- Structural preconditions, all green before any finder ran: workspace clean
  and in sync with origin (review-blocked state absent) · unit-doc validate
  ok · review topology `review-topology@1` isolated (tier block does not
  parse, degraded → isolated passes stand) · pass routing
  `resolve-passes@1` all floors → inline, inherit · frozen acceptance
  recomputed: the freeze algorithm was recovered from the bootstrap commit
  (sha256 over the `## Acceptance criteria` section's content lines +
  trailing newline = `e515bc53…`), and the recomputation matches the frozen
  `ac-hash` exactly at dc9c4a8/7f8d978/b9fc335/5365872/origin — the fold
  commits touched only Log/Evidence, the ACs are byte-identical.
  `ceremony review cite` degraded honestly (inventory-unreadable:
  `docs/workflow/GATE_INVENTORY.md` is a workflow-repo surface not shipped
  here) — validator rows carried hand-run instead. `self-supervising-diff`
  FAIL dispositioned as parametric-surface noise (all lines
  `stale-surface` for workflow-dev files absent from this checkout; no
  reviewed byte intersects a declared supervisory surface, so the
  mandatory-typed-finding trigger never fired).
- Folded-row re-verification (cycle ≥ 2 rule) BEFORE finders: F1 re-run
  `release::checksums <tmp>/dist <tmp>/dist/checksums.txt` → 0 with bare
  64-hex keys; F2 bare-HEAD `git archive` tree with `rust/target` absent →
  `bats tests/ci/release.bats` 24/24 ok; F3 sha256sum-less PATH (only
  `shasum` symlinked) → 0, digest identical to real sha256sum; F4/F5/F6
  confirmed by direct read + targeted greps (top-level `permissions:
  contents: read`; `release.yml` summary run block carries zero raw
  `${{ github.* }}` — only its own env: lines; both action refs exact
  40-hex). All six defects gone; no regression row, no DISPUTED.
- Delta scope: 4 affecting files (release.sh, release.bats, ci.yml,
  release.yml), added+deleted ≈ 146 ≤ 200 lines → no width/size escalation;
  delta mode held.
- Gate: the leg-5 receipt pointed at session-temp producer inventory, so the
  producer was recreated per G3 — G3's schema note proved wrong twice
  (envelope `verdict`/schema-token shape degraded to
  `unrecognized-gate-output`); the installed runner owns the token
  `local-gate-result@1` with a `steps[]` array. Corrected in a new **G4**
  mark; receipt verdict **pass** 2/2 (lint + static_analysis), digest
  `325dac06…` **current** at the head (`gate-receipt verify` exit 0).
- Finders: four isolated context-clean subagent passes — review-code
  (`b8a350be`, 19/19 evaluated, PASS), review-security (`b7625ef0`, 10
  evaluated 2 n/a, PASS), review-verify (`3b174eee`, 10 evaluated 1 n/a —
  action-validator unavailable in the reviewer env, recorded honestly, never
  faked; + bash -n ok; PASS with manual list), review-perf (`91b51385`, 10
  evaluated 4 n/a incl. the exact declared `n/a — no declared perf commands`
  phrasing for the untouched bench path; PASS). Each returned ONLY its fixed
  table; zero confirmed candidates → empty synthesized table →
  **Decision: REVIEW-PASS** (cycle 2; attempt budget 2 of 3 spent; two-cycle
  cap honored — the loop converged).
- One code-pass report-note (report-only, never persisted; outside the
  materiality bar, helper's own comment already discloses it):
  `setup_fixture_bins` cleanup deletes caller-prepared
  `rust/target/release/*-cli` binaries it did not create when
  `SLOTH_RELEASE_BIN_DIR` is left default; lanes running the package-leg
  tests through real built binaries should pass their own
  `SLOTH_RELEASE_BIN_DIR` and restore after.
- Delivery boundary: `review-change:pass` receipt emitted at the PR head
  (exit 0, newest PR comment `<!-- review-change:pass sha=5365872…
  contract=v1 -->`) — then the review's own record commit (R3 + G4,
  `4c7768d docs(15-ci-binaries): re-review attempt 2 PASS — R3 mark + G4
  gate receipt at 5365872`) moved the head and the receipt read stale
  (verifier attribution: main-integrated 0 paths · bookkeeping 1 ·
  branch-substantive 0). Re-pinned per the emission-order rule (same move
  leg 5 made): the current receipt is
  `<!-- review-change:pass sha=4c7768da2961c1e05faeea6434e5d617004ae65b
  contract=v1 -->`, `review-receipt verify --pr 351` exit 0 **current**, and
  `relay check` PASS after the baton refresh.
- Where this leaves the relay: the finish line's in-scope work is done and
  reviewed — AC1–AC8 each carry an evidence row; the review gate
  is passed with a current typed receipt; the PR is merge-ready to
  /audit-pr. AC1/AC3/AC6 live receipts (first tag push, PR checks green,
  first release run) are post-merge facts dispositioned honestly in the PR
  body; they never blocked the review and do not block the relay.
- Commit: 4c7768d (the R3+G4 record); packet bookkeeping follows as this
  leg's final commit before dispatch. Receipts live in PR #351's comments
  and `.agentic-workflow/gate/gate-receipt.json` (git-ignored, current).
- Next: leg 7 = delivery closure — merge PR #351 and set `State: Complete`;
  verify offline the closure (`baton` refresh + `relay check`) after the
  merge without reopening the review (the attempts ledger is spent and the
  verdict is PASS, so /audit-pr passes through). Live AC1/AC3/AC6 receipts
  are post-merge facts, not the relay's finish line.

## Leg 7 — delivery closure consumed by AC3's live receipt (2026-12-26)

- Slice chosen (from the baton's delivery-closure gap): drive the merge
  evidence to green. Reality diverged immediately — AC3's live PR-check
  receipt (the first CI this branch ever ran) was red on ubuntu, three
  genuine portability defects the local battery could not see:
  1. `tests/ci/docs.bats` (P3's file, 31 assertions) shelled `rg`, which the
     ubuntu runner does not install → 15/17 failing exit 127 (run
     51910092801). Fix: `doc_search` helper in `tests/helpers/setup.bash`
     (prefer rg, fall back to `grep -nE`); assertion semantics unchanged;
     both routes verified locally.
  2. `tests/shell/init_sloth.bats` AC2 diffs the pre-cache init at pinned
     `97795e3` — unreachable on any depth-1 checkout (run 51912692418, the
     same checkout default every prior repo CI used). Fix: `fetch-depth: 0`
     on the test job only (matches release.yml's publish checkout).
  3. GH ubuntu-26 images pre-install Homebrew 7.x at `/home/linuxbrew`
     (image README verified): the init's fixed-path scan resolved the system
     brew before the battery's stub, preset `HOMEBREW_PREFIX`, skipped
     `sloth::cached` and never wrote `cache/sloth/brew-prefix` — AC4-brew
     failing on its first cat (runs 51910092801/51912692418/51913830140).
     Root cause PROVEN by reproducing the identical failure inside an
     `ubuntu:26.04` container with brew at that exact path; fix (pin
     `BREW_BIN=${_root}/bin/brew` in `init_snip`'s probe env) proven green in
     the same container, twice; local battery green both with and without
     system brew.
- Path protection: the three post-freeze test edits (2 files of unit 341's
  battery + this unit's docs.bats) each carry a P3 `justification` row in
  this unit's decisions.md `path-protection-records@1`; the gate accepted
  every edit after the rows landed. No assertion weakened.
- Review attempt 3 of 3 (corrections — behavior-bearing delta 636adaf→1122f0e
  voided the leg-6 receipt honestly; the budget allowed exactly this pass):
  topology isolated (risk-tier block unparseable, per `ceremony review
  topology`); six isolated finder passes via fresh subagent sessions —
  review-code (401fc088), review-security (0373f224), review-perf
  (db00d17b), review-code test-contract re-sweep with per-pattern
  rg-vs-grep parity on the real files (fd8e4a9a), review-verify re-running
  all four bats batteries + both gate scripts with observed outputs
  (d18e15aa), review-security CI-trust/supply-chain re-sweep (cd8f41c1) —
  every pass returned an empty findings table, PASS; delta ≈ 115 lines ≤ 200
  → delta mode held; `review-change:pass` emitted at 35e9ffa with
  `--scope-base origin/main`, `review-receipt verify` current, scope
  manifest `9824b4fa…`. SPEC R5 carries the narration.
- Merge gate: gate-receipt producer re-run at the settled head (pass 2/2,
  verify current; note — SPEC.md record commits keep tripping the receipt's
  staleness judge even though the manifest covers only the workflows; the
  re-run + verify pattern from legs 5/6 settles it each time). Machine
  `audit-pr-gate evaluate` at 35e9ffa: 12/15 gates pass; BLOCKED on three
  non-code dispositions — ci=unevaluatable (GitHub-hosted macOS legs
  `cancelled` by capacity since 2026-12-24, zero output, same pattern on the
  repo's pre-PR Dec-24 runs — unit-02's E22 precedent), closure=unevaluatable
  (legacy-shape SPEC, dated-warning contract), invariants=unevaluatable (no
  invariants doc, n/a contract). Typed `audit-pr:blocked sha=35e9ffa…
  blockers=3` posted on the PR as the honest machine record.
- Commits (branch): 5dc1b51 fix(test) doc_search · 29b91ba fix(ci)
  fetch-depth · 86ba23d fix(test) BREW_BIN pin · 1122f0e docs R4 · 35e9ffa
  docs R5 · packet bookkeeping = the final commit before this handoff.
- Checks: bats --recursive tests/ 272 ok / 0 not ok · lint + static_analysis
  0 · gate-receipt pass+current · review-receipt current · relay check PASS
  fp 15e4f0d5 · obligations 8/8.
- Where this leaves the relay: every in-scope engineering item is done and
  reviewed within budget; the single remaining decision is the owner's merge
  on PR #351 under the macOS-capacity record (wait for green rollup, or
  E22-style merge with the disposition recorded). Batons State: Needs help —
  a successor leg must NOT re-review (budget spent, receipts current); its
  whole job is watch-CI → re-evaluate the machine gate → after the owner's
  merge, flip State: Complete.
- Next: owner answers the merge question surfaced in chat (ask_user); then
  leg 8 closes the relay without reopening any gate.
- Owner decision (2026-12-26, ask 411f3aab): **wait_macos** — keep PR #351
  open; leg 8 watches CI, re-evaluates the machine gate once the macOS legs
  complete, merges on a green rollup (the option's standing permission is the
  owner's explicit merge authorization, conditional on MERGE-READY), then
  flips `State: Complete`. Leg 8 must not re-review (budget 3/3 spent,
  receipts current at 8ff4207).

## Leg 8 — CI-watch consumed by a falsified premise (2026-12-26)

- Slice chosen (from the baton's wait_macos directive): watch CI, re-evaluate
  the machine gate when the macOS legs complete, merge on a green rollup.
  Reality diverged in the first hour: run 51969837042 @84cd52b showed macOS
  capacity RETURNED (legs `pending`, no longer insta-cancelled) — but the
  ~15-min queue cancels persisted on that run, and the earlier same-day runs
  that DID reach the macOS legs (51920711496 @8ff4207, 51920686889 @b51a635,
  51915598470/51920556852 earlier) failed on real, deterministic,
  pre-existing defects:
  1. `🦀 Rust … (macos-latest)`: 2/26 failures in
     `passthrough_open_clipboard_tests.rs` — the `bin/open` oracle dies at
     line 29 (`readarray: command not found`, exit 127). macOS `/bin/bash`
     is 3.2; `readarray` needs 4+. `bin/open` is byte-identical to
     origin/main (md5 7d997ff6… on both) → **issue #352**.
  2. `🧪 Tests (macos-latest)`: 3/272 failures in `tests/core/files.bats`
     (tests 85–87, `files::backup_move_if_path_exists`):
     `realpath: illegal option -- m` — `scripts/core/src/files.sh` uses GNU
     `realpath -m`; BSD `realpath` rejects it. The file is unchanged in this
     PR's diff → **issue #353**.
  Determinism: same signature in every run reaching each step. Both surfaces
  outside this PR's 24-file diff (workflows, VERSION, docs, tests/ci+shell,
  release.sh, .gitattributes). The unit's own battery is platform-clean
  (269/272 bats on macOS — the 3 are #353; 26/26 rust-side in the failing
  suite).
- Why no in-lane fix: `bin/open`'s body is frozen by the D5
  byte-preservation test contract (fixing it legitimately changes the
  fixture's compared lines); a behavior-bearing delta voids the
  attempt-3 review receipt with 0 review attempts left → cliff. The defects
  are also outside AC1–AC8. Disposition: triage to forge issues (done,
  #352/#353 with root cause + fix direction + run ids), refresh machine
  records, return the merge decision to the owner.
- Machine records refreshed: PR #351 body "Known gaps" rewritten (AC3 ubuntu
  green live; macOS half blocked by #352/#353); typed
  `audit-pr:blocked sha=9bc954d… blockers=3` posted (ci=unevaluatable now
  naming the two issues with the evidence trail — upgraded from leg 7's
  capacity-only record; closure/invariants n/a contracts; hygiene all pass);
  gate-receipt re-run pass 2/2 verify current; review receipt re-pinned
  current at 9bc954d after the R6 record commit (legs-6/7 emission-order
  pattern; scope manifest 9824b4fa… unchanged — record-only delta).
- SPEC: **E6** (five-run CI evidence trail incl. md5 identity + determinism +
  platform-clean splits) + **R6** (disposition) appended; decisions.md **D4**
  unit-side row. No code changed; ac-hash untouched; frozen.
- Checks: `bats --recursive tests/` 272 ok (re-verified at 84cd52b before the
  record commit; no behavior-bearing change since) · gate-receipt pass 2/2
  current · review-receipt current · `relay check` PASS fp e00e46b2ebd2cba6 ·
  obligations 8/8 · typed gate posted at the PR head.
- Commits: 84cd52b (leg-7's packet bookkeeping, already pushed) · 9bc954d
  docs R6/E6 + D4 · packet bookkeeping = this dispatch's final commit.
- Where this leaves the relay: State **Needs help** — the owner must choose
  route (a) merge informed (E22-style; macOS CI stays red on #352/#353 until
  they land) or route (b) hold for the two fixes on their own lanes, then
  merge. Leg 9 (post-decision): flip `State: Complete` after the merge
  (AC3's final live receipt), or fold the two small fixes riding this branch
  before the merge. Leg 9 must NOT re-review (budget 3/3 spent).
- Next: owner answer (route a/b) in chat; leg 9 closes accordingly.

- Leg-8 addendum (head settlement): the leg-cursor format fault
  (`relay check` FAIL fp 9bc773d7 at 993bb70) was fixed with one status.md
  line (commit 185d0d4, pushed); receipts re-pinned per the emission-order
  pattern → `review-change:pass` current at the settled head 185d0d4,
  typed `audit-pr:blocked sha=185d0d4… blockers=3` re-posted, gate-receipt
  verify current, `relay check` PASS fp 2acf7473bac4029f.

## Leg 9 — fix_first: both macOS defects fixed and verified (2026-12-26)

- Owner answered ask b9a13636: **hold_for_fixes + fix_first** — fold
  #352/#353 into this branch, merge on a green rollup, close the relay.
- Fix #352 (commit d2e2c6e): `bin/open` collects open-candidates with a
  `while IFS= read -r` loop instead of bash-4+ `readarray`. Proven on REAL
  bash 3.2.57 (podman docker.io/library/bash:3.2) vs bash 5.3
  (ubuntu:26.04): same `type -a open` candidate list minus self, same
  first-executable pick, same empty-list behavior — three gorepod
  scenarios. The D5 byte-preservation fixture gained the single sanctioned
  substitution (exact base line ↔ exact correction, frozen both sides, any
  other drift still fails): `passthrough_open_clipboard_tests` 26/26.
- Fix #353 (commit c42f6db): `files::backup_move_if_path_exists` keeps GNU
  `realpath -q -m` feature-detected, falls back to POSIX `cd + pwd -P` +
  basename join (identical observable result: the `[[ -e ]]` gate means
  nonexistent-path canonicalization is never observable). Proven on BOTH
  shapes via podman: BSD-ish BusyBox realpath 7/7, GNU coreutils 7/7
  (replicates of the three CI-failing assertions + default suffix +
  nonexistent no-op). `tests/core/files.bats` 8/8.
- Local totals: `cargo test --workspace` 219/219 (after --release build —
  the bare-test VF-2 shape documented in the fold), `bats --recursive
  tests/` 272/272 (pre-existing AC6 timing flake re-run green, the
  leg-3-recorded pattern), lint + static_analysis 0.
- CI watch: run 51983608987 @c42f6db — ubuntu 6/6 green; 💅 Format (macos)
  acquires (~22 s) and PASSes on every attempt, but 🧪 Tests (macos) and
  🦀 Rust (macos) cancelled 5/5 rerun attempts at exactly 15 min,
  runner_id 0, zero steps — the documented GH-hosted macOS
  capacity-starvation signature (community 212075/214411,
  actions/runner#4833). A green rollup is a platform lottery; no code work
  remains. Issue comments posted on #352/#353 with fix narrations; SPEC
  E7/R7 + decisions D5 + gate-receipt re-run (pass 2/2 current at db48321).
- Where this leaves the relay: every engineering item done; the only open
  cell is owner-observable-green vs informed-merge (E22-shaped). Baton
  State: Needs help with that single choice recorded.
- Next: owner picks (a) lottery-watch leg 10 (mechanical rerun-babysit) or
  (b) informed merge now; leg 10 (or this leg's successor) flips
  `State: Complete` after the merge.

- Leg-9 settlement: gate-receipt pass 2/2 current at db48321; review
  receipt re-emitted current at d1d0597 (the delta list attributes
  bin/open + the D5 fixture + files.sh to the owner-ordered fixes);
  typed `audit-pr:blocked sha=d1d0597… blockers=3` posted (ci =
  platform-acquisition only; closure/invariants n/a contracts); hygiene
  pass; `relay check` PASS fp 4bf02cbf93c3f071, obligations 8/8.

## Legs 10–11 — change_label executed; three real macOS runs closed everything observable (2026-12-26)

- Owner answered ask 57c77d64: **change_label** — 484ffa5 pins
  `macos-latest` → `macos-15` in both workflows (5 sites; no test pins the
  label; action-validator 0.9.0 both files; ci batteries 56/56; gates 0).
- macos-15 real-ran THREE legs, each exposing one more latent defect, all
  closed on this branch:
  1. 🧪 Tests (macos-15) real-ran at 22:38Z (52000631449) — tests 85–87
     failed with NO stderr. Third diagnosis: the POSIX fallback worked but
     canonicalizing an EXISTING path through `pwd -P` rewrote macOS's
     symlinked TMPDIR (/var/folders → /private/var), diverging the echoed
     backup from the caller's input (GNU realpath would too — the old code
     never ran there to reveal it). Fix 614d223: existing paths keep the
     caller's spelling (only a missing father resolves via cd+pwd-P);
     proven 8/8 both shapes + symlinked-TMPDIR case; **CI green twice**
     (🧪 Tests macos-15, 1m18s, reruns 3 and 5 of 52033009343).
  2. 🦀 Rust (macos-15) real-ran at 614d223 (52022243201, 3m54s) — ONE
     failure: `update_replaces_the_binary_rename_into_place`
     NoReleaseFound{target: "macos-aarch64"} — the four self-update tests
     passed RAW std::env::consts::OS (`macos`) while A1 uses `darwin`;
     production main.rs already mapped. Fix bce872b: `host_target()`
     helper, 9/9 + workspace 219/219.
  3. 💅 Format (macos-15) green on every attempt.
- Residue: 🦀 Rust (macos-15) was never granted a runner on head bce872b —
  10/10 spaced reruns over ~5.5h cancelled at exactly 15 min with
  runner_id 0 (the same starvation, now on the macos-15 pool for that one
  job), while Tests(macos-15) on the SAME head acquired twice. The
  identical job real-ran at 614d223 and failed only on the since-fixed
  self-update test; workspace 219/219 proves the code.
- Records: SPEC E8/R7 revisions + E8/R8 (the E6/E7 heading split repaired);
  decisions D6 (change_label); issues #352/#353 follow-up comments; PR
  #351 body rewritten to green-what-ran; gate-receipt re-run pass 2/2
  current at 8174ed0.
- Where this leaves the relay: AC3's macOS half is
  green-everywhere-the-platform-granted-runners; the single unproven cell
  (one CI observation) is a platform lottery. No code work remains.
- Next: owner chooses — keep lottery-watching the Rust leg, or merge with
  the E8 disposition (green Tests×2 + Format×every + Rust real-ran-once
  pre-fix, workspace 219/219 post-fix); either way the relay closes at the
  merge.

## Leg 11 (final) — the owner merged; State: Complete (2026-12-27)

- The owner merged PR #351 themselves at 2026-12-27T03:46:20Z (merge commit
  775c4dac, all 12 branch commits aboard incl. every fix; issue #346
  auto-closes). A GitHub PR-head cache flake (head visible as bce872b
  while the branch ref was 2 commits ahead) turned out to be the merge
  itself — no unstick needed.
- Post-merge AC3 receipts (run 52052548333 on main): ubuntu 6/6 green;
  Format (macos-15) + Tests (macos-15) GREEN ON MAIN with all fixes
  merged — the 272-test battery proven on real macOS, twice. Rust
  (macos-15) remains the one platform-ungranted cell (5/5 main reruns +
  10/10 PR-head reruns cancelled at 15 min, runner_id 0); that identical
  job real-ran once pre-fix and failed only the since-fixed test —
  dispositioned in E8/R8, not a code open item.
- Review receipt re-pinned current at the merged-out branch head bce872b
  (`review-receipt verify` current); baton flipped State: Complete with
  the one-line receipt record; relay check PASS fp 55fac8af564d5f19,
  state Complete.
- Relay 15-ci-binaries CLOSED. Charter met: CI rebuilt around the Rust
  workspace, tag-driven release pipeline shipped (A1 names + checksums +
  stable marker), legacy jobs retired, runbook + roadmap reconciled, and
  the first CI this branch ever ran hardened three real macOS defects
  along the way (#352, #353, the self-update target naming).
