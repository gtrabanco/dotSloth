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
