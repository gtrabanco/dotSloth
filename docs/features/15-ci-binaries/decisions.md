# Decisions — 15-ci-binaries

Questions ledger (`open-questions@1` rows and `decision` rows, newest last).
The marker row opens the file's first block — no prose above the entries.

```text
open-questions@1
id | date | type | question | blocks | search-receipt | options | route
```

Pending: none

## Decision rows (newest last)

```text
D1 | 2026-12-26 | decision | unit-side closed gap (issue § Versioning: "one line or two — needs a decision") | decide-for-me | SPEC §§S1/S6/S7 + decisions.md §Assumptions A1 | One version line: releases ride the existing `v*.*.*` semver tags, `VERSION` file is the source, `stable` is a force-moved bare tag, `latest` = the forge Latest label | Separate binary-version namespace (rejected: forks `git::remote_latest_tag_version`'s `v*` filter, `dot -l` and the shell updater's shared tag listing; two release lines to maintain) | unit-only
D2 | 2026-12-26 | decision | release vehicle: tag push vs main-push path-guarded build | decide-for-me | SPEC §S1/S9; pre-spec observation row | Tag push (`on.push.tags: v*.*.*`) is the release vehicle; a version-bump commit on main is the convention; auto-cut deferred to ## Future | workflow_run-chained main-push build (rejected: guards fire after a completed run, breaking build→tag→release order; also builds untagged) | unit-only
D3 | 2026-12-26 | decision | relay seam (triage printed relay: bootstrap-needed with relay-seam ask — relay legs or inline execute-phase P1) | owner | relay check bootstrap verdict PASS fp 178bac10; RELAY.md §Bootstrap step 3 | relay legs — 4 legs: 3 phases plus the coherence review; packet .agentic-workflow/relays/15-ci-binaries | inline /execute-phase 15-ci-binaries P1 (rejected: the coherence review must run in a fresh context per RELAY.md §Coherence review) | packet + decisions.md
D4 | 2026-12-26 | decision | macOS CI legs fail on pre-existing out-of-diff defects (bin/open readarray Bash-3.2 → issue #352; files.sh GNU realpath -m → issue #353) — the owner's wait_macos merge premise ("green rollup → merge") cannot be met from this unit | unit | E6 (runs 51920711496, 51920686889, 51915598470, 51920556852, 51969837042 — deterministic failures, both surfaces byte-identical to origin/main, not in this PR's 24-file diff) · SPEC R6 | Triage both defects to owned forge issues + refresh the PR's machine record (gate ci-blocker naming #352/#353) + return the merge decision to the owner (fix-first or E22-style informed-override) | fixing inside this lane (rejected twice over: D5 byte-preservation freezes the bin/open body test fixture; review budget 3/3 spent — a behavior-bearing delta voids the receipts with no attempt left to re-review)
D5 | 2026-12-26 | decision | merge route after leg 8's triage: hold_for_fixes + fix_first (fold #352/#353 into THIS branch, then merge on a green rollup, then close the relay) | owner | ask b9a13636 (2026-12-26) · E6/R6 evidence | Fold both fixes on this branch with container-based platform proofs (bash 3.2.57 + BusyBox/GNU realpath shapes); D5-fixture sanctioned substitution records the one body correction without weakening the contract; merge stays gated on a green rollup per the standing wait_macos authorization | informed-merge-now with red macOS (rejected: the owner explicitly chose fixes-first); relay close without the merge (rejected: AC1/AC3 live receipts are post-merge facts and the owner ordered the merge route)
```

```text
residual-promise@1
surface | consumer | date | owner
.github/workflows/release.yml (tag-driven release pipeline, A1 asset names) | unit:347-installer-bootstrap (issue #347's bootstrap downloads `dot` from these releases) | 2026-12-26 | 15-ci-binaries
VERSION file (single version source) | row:future-version-consumers (any unit adding a version surface must read VERSION, the gate fails closed on drift) | 2026-12-26 | 15-ci-binaries
checksums.txt + A1 asset layout | row:release/distribution Future (units 01/02 Future release rows: Homebrew tap, signing, installer wiring) | 2026-12-26 | 15-ci-binaries
```

## path-protection-records@1

P1 authored `tests/ci/workflows.bats` (new file): it asserts the shipped
`ci.yml`/`VERSION` contract (S2 path filter, S5 job reshape, S7 single
version source). The file is new in P1, not a post-freeze edit of a
guard.

```text
path-protection-records@1
kind | paths | phase | date | authority | justification
justification | tests/ci/workflows.bats | P1 | 2026-12-26 | execute-phase | new P1 test file asserting the shipped ci.yml/VERSION contract (S2 path filter, S5 job reshape, S7 single version source); authored during P1, not a post-freeze edit of an existing protected test
justification | tests/ci/release.bats | P2 | 2026-12-26 | execute-phase | new P2 test file asserting the shipped release.yml contract (S1 tag vehicle, S3 six-combo matrix, S4 A1 names + checksums.txt, S6 stable marker, S7 tag==VERSION gate, S8 job layout) plus the local linux-x86_64 package leg; authored during P2, not a post-freeze edit of an existing protected test
justification | tests/ci/docs.bats | P3 | 2026-12-26 | execute-phase | new P3 test file asserting the shipped documentation contract (AC8 runbook section, README download pointer, both roadmap rows done, units 01/02 Future reconcile notes); authored during P3, not a post-freeze edit of an existing protected test
justification | tests/ci/docs.bats | P3 | 2026-12-26 | execute-phase | portability fix surfaced by AC3's live PR-check receipt (run 51910092801): all 31 P3 assertions shell `rg`, absent on ubuntu-26 CI runners (15/17 docs.bats tests failed exit 127); a `doc_search` helper replaces the hardcoded binary, assertion semantics unchanged — no frozen assertion weakened
justification | tests/helpers/setup.bash | P3 | 2026-12-26 | execute-phase | adds the `doc_search` fallback helper consumed by tests/ci/docs.bats so the P3 documentation battery holds on runners without ripgrep; helper-only addition, no existing helper touched
justification | tests/shell/init_sloth.bats | P3 | 2026-12-26 | execute-phase | CI-isolation repair surfaced by AC3's live PR-check receipt (runs 51910092801/51912692418/51913830140): ubuntu-26 GH runners pre-install Homebrew at /home/linuxbrew (image README), so the unit-341 battery's init run resolves the system brew before the stub, skips sloth::cached (HOMEBREW_PREFIX preset) and never writes cache/sloth/brew-prefix — AC4-brew fails exit-1 on the first cat; fixture hardening only: init_snip sets BREW_BIN=${_root}/bin/brew so the stub wins exactly as on brew-less machines; no assertion weakened (reproduced in an ubuntu:26.04 container, same failure signature)
```

## Assumptions

```text
assumption@1
id | date | value | correctable-by
A1 | 2026-12-26 | Single version line (D1): releases ride the existing `v*.*.*` semver tag line — no separate binary-version namespace. Auto-cut of tags on `main` version bumps deferred to `## Future` (S9); until it lands, releases happen when a maintainer pushes a tag after a version bump. | owner (before the first release cut)
A2 | 2026-12-26 | `aarch64-unknown-freebsd` cross image availability at the pinned `cross` release — if unavailable, that combo records an honest gap (AC6) rather than delaying the unit. | owner (accepting the gap) / first release run
A3 | 2026-12-26 | The `performance` job (ex speed-test) runs non-gating on ubuntu only; macOS performance legs are not restored (the legacy job ran them across the matrix but they were the red) | owner
```

## Ask history

- Asked: none. The request (issue #346) names goal, scope, out-of-scope and
  acceptance. The one gap it flags ("version the binary independently … or
  agree on a single version line — needs a decision") is closed unit-side as
  D1 — the conservative default preserving every existing version consumer —
  recorded as a dated unit-only decision surfaced at PR review; the owner
  can flip it before the first release cut with one commit. The release
  vehicle (D2) follows from the issue's own semver-tag acceptance. No
  open-questions row was needed; the pre-spec records `questions: none`.
D7 | 2026-12-27 | decision | release scope: keep only the darwin/aarch64 combo (macos arm only) — cut linux, freebsd and darwin-x86_64 from the release matrix, runbook, README outputs and the checked release contract | owner | ask 7b902eeb (2026-12-27, option A "release matrix only") · issues #352/#353 hardening landed first | Trim release.yml's matrix to the single darwin/aarch64 row, drop the cross/freebsd machinery, retarget the release.bats matrix tests to assert the single combo (plus negative controls on linux/freebsd/x86_64), retarget docs.bats' A1-name and FreeBSD-caveat assertions to the macos-arm-only statement, update README/runbook/rust-README outputs and curl examples; CI and its battery stay untouched (linux legs keep running) | statement-only wording (rejected by owner's explicit A pick); trimming CI's ubuntu legs too (rejected: option B was not chosen, and ubuntu legs are the only reliably green CI)
