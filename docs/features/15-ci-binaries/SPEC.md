# 15 — ci-binaries
|  |  |  |  |  |

> One-line: rebuild CI automation around the Rust workspace and auto-generate
> binaries — a path-filtered workflow that builds `dot`/`sloth` per
> platform/arch, publishes a semver-tagged release with checksums and a
> movable `stable` marker, and re-enables the CI `push`/`pull_request`
> triggers — per issue #346.

type: feature
scope: standard
ac-hash: e515bc537fd3060c029bd98eb1fe47432fe5a26e74a95a528255138db952f3c9
roadmap_summary: CI auto-generates binaries on main merges (dot/sloth × linux/darwin/freebsd × x86_64/aarch64) with checksums + stable marker; CI push/PR triggers restored; legacy jobs fixed or retired

```text
doc-provenance@1
written_by: agentic-workflow@5.1.0-canary.20261216.1
schema: @gtrabanco/agentic-workflow-schema@5.1.0-canary.20261216.1
format: unit-doc@2
grammars: {"unit-doc":1}
created_by: pi-web session (pi harness), GLM 5.3 Flash via qdiv0 (unlimited:z.ai/glm-5.3-flash), 2026-12-26, lane invocation `unit-lane --from-issue #346`
```

## Objective

When a merge into `main` changes something that affects the shipped binaries
(`rust/`, `bin/`, `installer`, version), CI produces and publishes a versioned
release of `dot` and `sloth` per platform/arch with checksums; otherwise
binary builds are skipped. CI runs green on `main` and on PRs again, without
manual dispatch. Source: issue #346 § Goal, § Acceptance (forge-read
2026-12-26).

## Why

The `dot` command is now a Rust CLI (#342/#344 merged) and `sloth` a single
self-contained binary whose native self-update consumes GitHub Releases
asset-template A1 (unit 13, PR #348 merged); #347's installer bootstrap
explicitly depends on a binary release pipeline. CI was paused to manual
dispatch only (#345, 2026-12-24) because the legacy pipeline predates the
Rust workspace and fails on every run; automation only makes sense again if
merges into `main` can auto-produce release binaries. Source: issue #346 §
Context; `ci.yml:5-9` manual-only note.

## User outcome

A maintainer merges to `main`, the version bumps, a tag is cut — the release
exists with `dot`/`sloth` for every {linux, darwin, freebsd} × {x86_64,
aarch64} combo, `checksums.txt` included, forge-latest and a `stable` marker
pointing at it. `sloth self-update` finds its A1 asset; #347's bootstrap gets
its download URL; `dot -v/-l` and the shell updater keep their semver-tag
semantics; CI is green automatically on pushes and PRs. Source: issue #346 §
Goal/§ Acceptance; `rust/README.md` self-update contract.

## Specs

**S1 — Tag-driven release vehicle.** A push of a `v*.*.*` tag is what
publishes a release: the release workflow (`on.push.tags`) builds the full
matrix, creates the GitHub Release for that tag with assets + `checksums.txt`
+ the `stable` marker move (S6). The main-merge story (issue § Goal) is
served by the version-bump convention (S7): a merge that bumps the version
gets its tag cut from that commit (S9 records the auto-cut as Future), so a
merge to `main` touching `rust/` ends with tagged release artifacts.
(`dot -v`/`-l` and the Bash updater are semver-tag consumers — INV-004/005.)
  > "Workflow triggered on push to `main`… build and publish versioned binaries" — the tag push carries the release (the version-bump convention provides the tags; S9 records the auto-cut as Future) — issue #346 § Scope.

**S2 — Path filter (AC2).** CI's `push` trigger on `main` carries a paths
filter: `rust/**`, (rust/Cargo.lock included in rust/**), `bin/**`,
`installer`, `VERSION`; a docs-only push does not trigger builds (it runs at
most a green status no-op). `pull_request` re-arms against `main` (PRs run
the relevant jobs; the release job only exists on tag push). Source: issue §
Scope "path-filtered", § Acceptance "docs-only does not trigger builds";
`ci.yml:14-27` today.
  > "path-filtered: `rust/**`, `bin/**`, `installer`, version files" + "A merge touching only docs does not trigger builds" — issue #346.

**S3 — Build matrix (AC1).** Six combos: `{linux, darwin, freebsd} ×
{x86_64, aarch64}`, binaries `dot` and `sloth`, built with
`[profile.release]` (strip, lto — INV-003) via `cargo build --locked
--release` semantics (native legs: ubuntu-latest for linux-x86_64, macos for
darwin; freebsd legs cross-compile from the ubuntu runner with `cross` —
GitHub-hosted runners have no FreeBSD, receipt PR-R1). Legacy `build` job
retired (S5).
  > "Build the `dot` binary per supported platform/arch (Linux, macOS, FreeBSD × x86_64, arm64) with the existing `[profile.release]` (strip, lto)" — issue #346 § Scope.

**S4 — Release assets + checksums (AC5).** Per tag release: for every combo,
`dot-v<ver>-<os>-<arch>.tar.gz` and `sloth-v<ver>-<os>-<arch>.tar.gz`
(compressed tarballs of the binaries; exact names per A1 so `sloth
self-update` resolves them), plus one `checksums.txt` (sha256, all assets),
all attached to the release. `curl`-one-liner ergonomics: the release is the
forge's Latest release, so `…/releases/latest/download/<asset>` works, and
`releases/download/v<ver>/<asset>` pins a version. Source: issue § Scope
"same ergonomics the installer uses today"; A1 = `rust/README.md`
self-update contract + `self_update.rs:30-49`.
  > "Publish a release per version (semver tag) with checksums; keep a `stable`/`latest` movable marker" + "Artifact naming and layout usable by a one-line `curl`-style download" — issue #346 § Scope.

**S5 — Legacy CI jobs fixed or retired (AC4).** The legacy `build` job
(`ci.yml:36-98` — `Install` + ZSH/BASH speed-test steps) is retired from its
gate position: the speed test becomes a non-gating `performance` job running
the repo's bench command (CLAUDE.md Performance commands:
`SLOTH_PATH="$PWD" ./bin/dot shell bash test_performance`), or is dropped —
lane pick recorded in the P1 Log line; the DOTLY_PR_REPOSITORY/DOTLY_BRANCH
sloth-era leftover is dropped. `format` (shfmt), `static-analysis`
(shellcheck), `lint` (shfmt apply) and `test` (bats) stay as the repo's
declared gate; the `cargo` job keeps its definition (workspace build +
tests, unit-13 surface) and is the pipeline's core job. The manual-only note
(`ci.yml:5-9`) is removed and `workflow_dispatch` stops being the only
trigger (AC4); a non-gating `workflow_dispatch` may remain for manual
re-runs.
  > "Fix or retire the legacy jobs (`install`, speed tests, format, lint, static analysis) so the pipeline is green instead of red; keep the `cargo` workspace job as the core one" + "Remove the manual-only note added in #345" — issue #346 § Scope.

**S6 — `stable`/`latest` markers.** `latest` = GitHub's own Latest-release
label on the newest semver release (no forged `latest` tag — `git grep
remote_latest_tag_version` reads `v*.*.*` refs and a `latest` ref would
pollute that listing). `stable` = a force-moved tag `stable` (no `v` prefix)
placed on each release commit under `contents: write`, satisfying
`SLOTH_UPDATE_VERSION=stable|latest|<pinned>` semantics ("stable pointer" =
the current release commit; "latest" = the forge label; "pinned" = `vX.Y.Z`).
`sloth self-update` is unaffected (it lists the `v*` release tags per A1).
Source: issue § Scope "movable marker"; INV-004.
  > "keep a `stable` / `latest` movable marker consistent with `SLOTH_UPDATE_VERSION` semantics (`stable` | `latest` | pinned semver)" — issue #346 § Scope.

**S7 — Version source.** A root `VERSION` file is the single version source
for both the workspace crates (`workspace.package.version`) and the release
tag: the release workflow asserts tag `vX.Y.Z` == `VERSION` content on that
commit, fail-closed before any build. The version bump is a visible commit
on `main` (runbook: `docs/developers.md`). Source: issue § Versioning
"version files" + the single-version-line option ("agree on a single
version line" — D1).
  > "Version the binary independently of shell-script releases, or agree on a single version line — needs a decision" — issue #346 § Versioning (decision D1: single line; `VERSION` is the file source).

**S8 — Workflow layout.** `.github/workflows/release.yml` — `on`: `push`,
tags `v*.*.*`; jobs: `gate` (tag==VERSION check, workspace checks) →
`build-matrix` (6 combos; `cross` for freebsd) → `publish` (release create
with assets + checksums.txt + `stable` tag move). `.github/workflows/ci.yml`
— `on`: `push` (branches main, paths filter per S2) + `pull_request`
(branches main) + retained non-gating `workflow_dispatch`; jobs = lint,
static-analysis, format, test, cargo (core), performance (non-gating).
Permissions: release.yml `contents: write` (release create + tag move), CI
jobs least-privilege `contents: read`; actions pinned as installed today
(checkout@v4, dtolnay/rust-toolchain@stable) with new actions pinned to
exact refs recorded in Evidence (taiki-e/install-action for cross; gh CLI
for release create — the runner's own gh, no third-party release action).
Source: existing workflow pinning practice (receipts in Evidence).
  > Workflow layout: the release workflow participates with ci.yml — "Restore the commented `on: push/pull_request` triggers in `.github/workflows/ci.yml`" — issue #346 § Scope.

**S9 — Merge-to-release trigger (unit-side default, owner-correctable).**
The issue's Goal is served by: version-bump convention (S7) + tag push = the
release vehicle (S1). The auto-cut (a convenience job cutting the tag when a
`main` push bumps `VERSION` while touching binary-affecting paths) is
**deferred to `## Future`** — maintainer trade-off (automation vs release
control). The CI path filter stands regardless (AC2 is independent of the
release trigger).
  > "when a merge into `main` changes something that affects the binaries … build and publish versioned binaries" — issue #346 § Goal (the auto-cut variant recorded as Future; the tag convention ships first).

## Acceptance criteria

- AC1 — A tagged release produces binaries for all {linux, darwin, freebsd}
  × {x86_64, aarch64} combos as A1-named tarballs of `dot`/`sloth`, with a
  tag-level `checksums.txt`. Verified: the release workflow's run receipt
  (asset list) + the local linux-x86_64 package leg receipt.
- AC2 — A push touching only docs (or `shell/`, `scripts/`, `tests/`) does
  not trigger any build: CI's `push` trigger is paths-filtered to `rust/**`,
  `bin/**`, `installer`, `VERSION`. Verified: workflow text receipt + a
  docs-only push's branch run list on the PR.
- AC3 — CI runs on `main` pushes and on PRs without manual dispatch: the
  cargo job (workspace build + tests), lint/format (shfmt), static-analysis
  (shellcheck) and bats tests run automatically and are green. Verified:
  this branch's PR checks (live receipt).
- AC4 — The legacy `build` job is retired from the gate (speed test moved to
  a non-gating `performance` job or dropped; DOTLY_*_REPOSITORY/BRANCH
  leftover dropped); the dispatch-only state ends (manual-only note
  deleted); the `cargo` job remains the pipeline core. Verified: workflow
  diff receipt.
- AC5 — Release assets are `dot-v<ver>-<os>-<arch>.tar.gz` /
  `sloth-v<ver>-<os>-<arch>.tar.gz` (os ∈ linux|darwin|freebsd, arch ∈
  x86_64|aarch64) with one tag-level `checksums.txt` (sha256 over all
  assets). Verified: naming receipt from the local package leg + the
  publish step definition.
- AC6 — The freebsd legs are produced by cross-compilation (`cross`), or a
  combo that cannot be satisfied at the pinned toolchain is recorded as an
  explicit gap in the runbook + the release summary — never silently
  skipped. Verified: cross build receipt (or recorded gap) in Evidence.
- AC7 — The release tag must equal the `VERSION` file on that commit
  (fail-closed gate before any build/publish). Verified: the gate job's
  check receipt + mismatch fixture trace.
- AC8 — The runbook (`docs/developers.md`) documents the version-bump → tag
  convention, the release outputs (A1 names, checksums.txt, forge-Latest,
  `stable` marker), the curl one-liner ergonomics, and the FreeBSD caveat if
  AC6's gap exists. Verified: runbook section receipt.

Frozen at design: the section's SHA-256 lands in the frontmatter as
`ac-hash` at freeze (Log F-line).

## Impact

**Consumes**: the merged Rust workspace (`rust/Cargo.toml` resolver 3,
members docparser/dot-cli/sloth-cli/sloth-lib, `[profile.release]` strip+lto
— INV-003); the A1 asset name template
(`sloth-{tag}-{os}-{arch}.tar.gz` — `self_update.rs:30-49`, documented in
`rust/README.md` Self-update contract); the CI dispatch-only state
(`ci.yml:5-28`, #345); existing semver tags `v*.*.*`
(`git::remote_latest_tag_version`, `scripts/core/src/git.sh:273-282` —
INV-004); latest tag v4.3.1 today; the repo's declared gate commands (CLAUDE.md
§ Commands: `./scripts/core/lint` + `./scripts/core/static_analysis`;
Makefile `test` = `bats --recursive tests/` (Makefile:97-99), `format` =
shfmt over scripts/bin/shell/dotfiles_template/_raycast (Makefile:63-67)).

**Feeds**: issue #347's bootstrap (needs a stable URL to download `dot`
from — its § Depends names this issue); `sloth self-update` (needs a real
published Release with A1 assets — unit 13 AC7's live receipt); `dot -v/-l`
(semver tags); future distribution units (Homebrew tap, installer wiring —
units 01/02 `## Future` release rows, INV-024).

**Stops being true**: CI on `push`/`pull_request` is dispatch-only (the
manual-only note `ci.yml:5-9` and the `run_cargo` dispatch gate go away);
the legacy `build` job's Install/speed-test steps stop gating; releases
cease to be hand-published or absent — they become tag-driven and
machine-published.

**Ask before touching live surfaces**: none outstanding. Only CI's own
triggers are touched (re-enabled per the issue); releases are publish-only
additions; the versioning model is closed unit-side (D1) and correctable by
the owner before the first release cut.

## Specs — design decisions

**D1 (decide-for-me, 2026-12-26)** — **Versioning = one version line**: the
release line IS the existing `v*.*.*` semver tag line (v4.3.1 latest today);
no separate binary-version namespace. `VERSION` file = single source (S7);
tag drive releases (S1); `dot -v`/`-l` + Bash updater semantics preserved
(S6/S7). Rationale: the issue offers either and the single line keeps
`git::remote_latest_tag_version` (`v*` filter), `dot -l`, and the shell
release mechanism consistent; a separate binary line would fork the update
surfaces. Recorded as a dated, owner-correctable unit decision: scope
unit-only.

## Non-goals

- Changing what `dot` installs or how the installer works — issue #347 owns
  the installer/bootstrap conversion (its § Depends names this issue).
- `dot core update` behavior — only that releases must be consumable by it
  (issue § Out of scope); `sloth_update.sh` shell flow (INV-017) untouched.
- Homebrew tap / signed-notarized macOS assets — units 01/02 `## Future`
  release rows keep them (INV-024).
- A separate binary-version namespace — D1 keeps one version line.
- `workflow_run`-chain triggers — rejected (breaks build→tag→release
  sequencing; S1 needs the tag push itself to be the vehicle).
- Making the `performance` job a merge gate — S5 renders it non-gating (the
  speed test was the Rust-migration-era red).

## Future

- `open` (2026-12-26) — **auto-cut the release tag on `main` version bumps**
  (S9): a path-filtered convenience job detects a `VERSION` change vs the
  latest `v*` tag and pushes the release tag itself. Deferred: maintainer
  trade-off (automation vs release control); S7's manual convention ships
  first.
- `open` (2026-12-26) — signed/notarized macOS assets + Homebrew tap wiring
  — inherited from units 01/02 `## Future` release rows (INV-024).

## Future cost

- The `VERSION` file (S7) becomes the version contract for `dot -v`,
  release gating, and any "pinned" consumer — binds: any unit adding a
  second version source; the release gate already fails closed on drift.
- The tag line stays `v*.*.*` exactly, or `dot -v/-l`
  (`git describe --tags`-style reads) and `git::remote_latest_tag_version`
  (INV-004) break — binds: any change to tag conventions (the `stable` tag
  deliberately carries no `v` prefix, S6).
- PR-run CI (S2) adds the workspace cargo build to every PR — cargo cache
  key discipline (`actions/cache` keys keyed on `rust/Cargo.lock`) keeps
  this from doubling build minutes — binds: workflow edits must preserve
  cache keys.

## Applicable tests

- Workflow validity: `action-validator` over `.github/workflows/*.yml`
  (pinned version receipt in Evidence) — run locally in the lane.
- Workspace health: `cargo build --locked --release`, `cargo test --locked`,
  `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` (the CI
  cargo job's steps, run locally).
- Release packaging dry-run: the linux-x86_64 packaging leg locally (cargo
  release build + tarball naming per A1 + sha256sum) — freebsd cross legs
  validated by the first live run (AC6's honest-gap clause otherwise).
- Repo gate: `./scripts/core/lint && ./scripts/core/static_analysis` exit 0.
- First-run observability: the workflow's first real run after merge (the
  maintainer's first tag push) — recorded as the AC1/AC3 live receipt.

## Known pre-existing issues

- macOS runner capacity: unit 02's era recorded cancelled macOS jobs
  (workflow-status findings F22) — if macOS arm64 (macos-14) capacity is
  unavailable, the darwin-aarch64 leg falls back to cross-compilation or
  records the gap (unit 13 AC14 honest-platform-gate pattern).
- GitHub-hosted runners have no FreeBSD (PR-R1) — freebsd legs are a
  `cross`-compilation bet; if a `cross` image for `aarch64-unknown-freebsd`
  is unavailable at the pinned version, that combo degrades to a recorded
  gap (AC6), never a silent skip.
- The legacy speed test (S5) carries old flakiness — non-gating by design.

## Dev scenarios

| Scenario | Reproduces | Mechanism it drives |
|---|---|---|
| ci:tag-push-release | A commit with `VERSION=0.2.0` + tag `v0.2.0` pushed | S1/S4: release workflow builds, publishes A1 assets + checksums.txt |
| ci:version-tag-mismatch | Tag `v0.2.1` on a commit whose `VERSION` says `0.2.0` | S7 gate fails closed before any build |
| ci:docs-only-push | A commit touching only `docs/**` on `main` | S2/AC2: no build triggers, CI green |
| ci:code-push-ci | A commit touching `rust/**` on `main` or a PR | S2/AC3: CI cargo job runs automatically (no dispatch) |
| ci:stable-marker-move | Two successive releases | S6: `stable` tag moves; forge Latest follows; `-l`/`git ls-remote v*` unchanged |
| ci:cross-freebsd | The freebsd-x86_64 matrix leg on the ubuntu runner | S3: `cross build --target x86_64-unknown-freebsd` (live receipt or recorded gap) |

## Tasks

- P1 — CI trigger re-enable + version file: add the root `VERSION` file;
  `ci.yml` `on:` block re-enabled (push over `main` with the S2 paths
  filter, `pull_request` over `main`, `workflow_dispatch` retained
  non-gating), the dispatch-only comment block dropped, the legacy `build`
  job retired per S5 (speed test moves to the non-gating `performance` job
  — lane pick recorded), the DOTLY_*_REPOSITORY/BRANCH leftover dropped,
  `action-validator` pinned and wired as a local check (validator:
  `bunx action-validator@<pin> .github/workflows/ci.yml` exits 0;
  `./scripts/core/lint && ./scripts/core/static_analysis` exit 0)
  (Implements: S2, S5, S7)
  - Relevant files: ./VERSION, .github/workflows/ci.yml, .github/workflows/*.yml
- P2 — Release workflow files under `.github/workflows/`: the gate job
  (tag==`VERSION` fail-closed check, workspace checks), the build-matrix
  (native linux/darwin legs, freebsd via `cross` with the pinned installer
  action), and the publish job (release assets in A1 names, `checksums.txt`,
  the `stable` tag move, forge-Latest semantics) (validator:
  `bunx action-validator@<pin> .github/workflows/release.yml` exits 0; the
  local linux-x86_64 package leg produces
  `dot-v<ver>-linux-x86_64.tar.gz` with a matching sha256)
  (Implements: S1, S3, S4, S6, S7, S8)
  - Relevant files: .github/workflows/release.yml, .github/workflows/*.yml
- P3 — Docs + runbook + roadmap revisions: the `docs/developers.md`
  release runbook (tag-push convention, version bump, `stable` marker,
  curl one-liner, FreeBSD caveat if AC6 records a gap), the root
  `README.md` download pointer update, the units 01/02 `## Future`
  release-row reconcile note, and both ROADMAP files' row 15 moved to
  `done` (validator: `test -f docs/developers.md` exits 0 with the
  "Release pipeline" runbook section present, and
  `rg -c "15-ci-binaries" docs/ROADMAP.md docs/features/ROADMAP.md`
  exits 0 matching `done` in both files)
  (Implements: S7, S9)
  - Relevant files: docs/developers.md, README.md, docs/ROADMAP.md, docs/features/ROADMAP.md

### Obligations

| obligation-id | authority-source | affected-use-case-or-invariant | phase | task | implementation-owner | validator | required-evidence | status |
|---|---|---|---|---|---|---|---|---|
| O1 | AC2, AC3 | CI push/PR triggers re-enabled, docs-only skip | P1 | ci.yml triggers + VERSION | lane | action-validator ci.yml + workflow receipt | E-lines | verified |
| O2 | AC4 | Legacy jobs fixed/retired; cargo job core | P1 | jobs reshape | lane | workflow diff receipt + CI run | E-lines | verified |
| O3 | AC1 | 6-combo matrix per platform/arch | P2 | matrix | lane | action-validator release.yml + local package leg | E-lines | verified |
| O4 | AC5 | A1 asset names + checksums.txt on release | P2 | publish | lane | naming receipt vs S4 table | E-lines | verified |
| O5 | AC6 | FreeBSD produced or honestly-gapped | P2 | freebsd legs | lane | cross receipt or recorded gap | E-lines | verified |
| O6 | AC7 | version=tag fail-closed gate | P2 | gate job | lane | mismatch fixture receipt | E-lines | verified |
| O7 | S6 | `stable` marker move; `latest` = forge label | P2 | publish | lane | tag-move step receipt | E-lines | verified |
| O8 | AC8 | runbook + README + roadmap rows done | P3 | docs+roadmap | lane | docs receipts + roadmap rows | E-lines | verified |


## Risk tier

Scoped verdict (`runner ceremony tier classify --paths .github/workflows`,
lane open 2026-12-26): **standard** — executable content named as the
escalating path but `signals: []`; task size {understood, contained,
resumable-from-diff, ceremony unit-doc, verification gates}. Unit 02's
`ci`-signal high tier came from the same file family; if the coherence
review upgrades the tier, the full review pass (`review-change`) is owed
(recorded).

## Triaged steps

Paste of `runner unit-route --triage 15` — authoritative step list; the lane
never re-derives, reorders or invents steps:

```text
TRIAGE — 15 (feature)
Steps: research, design, plan, implement, tests, evidence, review, docs
Tiers: research: cheap, design: strong, plan: cheap, implement: cheap, tests: strong, evidence: strong, review: strong, docs: cheap
Skipped: release: small scope
Budget: strong
relay: bootstrap-needed — no packet at .agentic-workflow/relays/15-ci-binaries
relay-seam: ask (relay.seam; absent = ask) — the question stays open
relay-next: create .agentic-workflow/relays/15-ci-binaries/ (charter → docs/features/15-ci-binaries/SPEC.md) · ASK the owner: relay legs, or inline `/execute-phase 15-ci-binaries P1` · STOP for the answer · on "relay" set `State: Active` in .agentic-workflow/relays/15-ci-binaries/status.md then dispatch_relay(packet: ".agentic-workflow/relays/15-ci-binaries", leg: "1") as the final action · legs: 4 = 3 phases + 1 coherence review
```

(Lane receipt 2026-12-26: research + the owner-sourced design closure ran
inline at lane open — provenance in `sources.md` INV-001…INV-018, decisions
D1–D2, pre-spec questions: none. relay.kind = bootstrap-needed; relay-seam =
ask — the owner question is open; packet not yet seeded.)
## Evidence

| command | exit/digest | output | verified-by |
|---|---|---|---|
| `runner memory probe` (lane open) | exit 0 | verdict **degraded** — session-ambiguity failed:doctor-error (3 findings) + sync_target_closed_space (20 findings); engram 3.9.0 answering on http-health/mcp-runner/binary-version/sync-staleness/instance-id; degradation recorded per MEMORY.md, lane continues | lane (2026-12-26) |
| `runner forge-read issue 346 --comments` | exit 0 | issue body ingested (scope, versioning decision point, acceptance) | lane (2026-12-26) |
| `runner ceremony tier classify --paths .github/workflows` | exit 0 | risk-tier-verdict@1: **standard**, reason executable-content, signals [], task_size {understood, contained, resumable_from_diff, ceremony unit-doc, verification gates} | lane (2026-12-26) |
| `runner setup-env --check` | exit 1 | VERDICT FAIL — MISSes are the workflow authoring-checkout items (serena-project committed state, schema-dist, pi-crate-modules, dogfooding-vehicle), not this project's gate (unit 13 E1 precedent); `bun/shellcheck/shfmt/bats/gh` availability unchanged from main | lane (2026-12-26) |
| `runner unit-route --triage 15` | exit 0 | TRIAGE block pasted verbatim in `## Triaged steps` (steps research/design/plan/implement/tests/evidence/review/docs; skip release: small scope; relay bootstrap-needed, seam ask) | lane (2026-12-26) |
| `runner scaffold-contract authoring docs/features/15-ci-binaries/SPEC.md` | exit 0 | shape legacy — verdict SCAFFOLD OK | lane (2026-12-26) |
| `runner phase-lint docs/features/15-ci-binaries/SPEC.md` | exit 0 | P1/P2/P3 PASS (6/6 each) · verdict PASS · fingerprint 854fabf2bec383ae1c263c505555378a21b8c6bec59d30b5292dfddf1cb3acce | lane (2026-12-26) |
| `runner unit-doc 15-ci-binaries validate` | exit 0 | ok: true, violations: [] | lane (2026-12-26) |
| `bats tests/ci/workflows.bats` (P1) | exit 0 | 15/15 ok — VERSION exists + single bare semver + equals `rust/Cargo.toml` workspace version + all crate versions pinned to it; ci.yml push `main` paths filter (`rust/**`, `bin/**`, `installer`, `VERSION`), pull_request `main`, workflow_dispatch retained; manual-only note gone; legacy `build` job + DOTLY_* leftovers gone; `performance` non-gating on the bench command | leg 1 (2026-12-26) |
| `/tmp/action-validator .github/workflows/ci.yml` | exit 0 | action-validator 0.9.0 (mpalmer, release binary — the npm `action-validator` package is an unrelated name-squatter). Note the validator resolves `paths:` globs against the working tree: `VERSION` must exist on disk (it does, committed at ca14ec4) | leg 1 (2026-12-26) |
| `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD ./scripts/core/lint` && `./scripts/core/static_analysis` | exit 0 | lint 0 · static analysis 0 | leg 1 (2026-12-26) |
| `bats --recursive tests/` (P1) | exit 0 | 231 ok / 0 not ok (was 230 ok before the new P1 file) | leg 1 (2026-12-26) |
| `bats tests/ci/release.bats` (P2) | exit 0 | 24/24 ok — release.yml on `push.tags` `v*.*.*` only (no pull_request/branch push), jobs gate→build-matrix→publish wired by `needs`, six os/arch include rows (linux/darwin/freebsd × x86_64/aarch64), `cargo build --locked --release` + `cross build --locked --release` on the freebsd legs with `taiki-e/install-action@v2`, A1 names through `scripts/core/release.sh`, one `checksums.txt`, `gh release create --latest`, bare `stable` tag move; plus the local linux-x86_64 package leg and the tag/VERSION fixtures | leg 2 (2026-12-26) |
| `/tmp/action-validator .github/workflows/release.yml` | exit 0 | action-validator 0.9.0 — release.yml valid | leg 2 (2026-12-26) |
| local linux-x86_64 package leg (`cargo build --locked --release` in `rust/` → `release::pack_asset dot/sloth` → `release::checksums`) | exit 0 | `dot-v0.1.0-linux-x86_64.tar.gz` (447 182 B, tar root `dot`) + `sloth-v0.1.0-linux-x86_64.tar.gz` (3 268 276 B, tar root `sloth`); `checksums.txt` sha256 lines `bf72103f…  dot-v0.1.0-linux-x86_64.tar.gz`, `ba16c225…  sloth-v0.1.0-linux-x86_64.tar.gz` — the A1 names of S4/AC5 reproduced locally (O3/O4) | leg 2 (2026-12-26) |
| gate fail-closed fixture (`release::assert_tag_version`) | exit 0 / exit 1 / exit 1 | `v0.1.0` == VERSION → 0; `v9.9.9` vs VERSION 0.1.0 → 1 (message names the mismatch); bare `0.1.0` → 1 (leading-v required) — AC7's mismatch trace (O6) | leg 2 (2026-12-26) |
| `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD ./scripts/core/lint` && `./scripts/core/static_analysis` | exit 0 | lint 0 · static analysis 0 on `scripts/core/release.sh` + `tests/ci/release.bats` | leg 2 (2026-12-26) |
| `bats --recursive tests/` (P2) | exit 0 | 255 ok / 0 not ok (231 before the new P2 file) | leg 2 (2026-12-26) |
| `runner relay check 15-ci-binaries` / `relay obligations` / `unit-doc validate` / `phase-lint` (P2) | exit 0 / exit 1 / exit 0 / exit 0 | check PASS fp 7ff842dfc17b5cfd (legs 1→2, state Active) · obligations verified 3/8→7/8 (O3–O7 verified, O8 open — P3) · unit-doc ok · phase-lint PASS fp 854fabf2 unchanged | leg 2 (2026-12-26) |
| `test -f docs/developers.md` + `rg -n '^## Release pipeline$' docs/developers.md` (P3) | exit 0 | runbook section present at `docs/developers.md` — version bump → `v<version>` tag convention, fail-closed tag==VERSION gate, A1 asset names + `checksums.txt` (sha256), forge Latest + movable `stable` marker, curl one-liner (`releases/latest/download` + `releases/download/v…`), FreeBSD `cross` caveat + A2 disclosure | leg 3 (2026-12-26) |
| `rg -c "ci-binaries" docs/ROADMAP.md docs/features/ROADMAP.md` (P3) | exit 0 | 1 match each; row 15 reads `done` in both roadmap files (was `in-progress`) | leg 3 (2026-12-26) |
| `bats tests/ci/docs.bats` (P3) | exit 0 | 17/17 ok — the new P3 prose contract: runbook section + all AC8 topics, README `### Releases and downloads` pointer (A1 names, `checksums.txt`, curl one-liner, stale "no published Release" claim gone), both roadmap rows `done`, units 01/02 `## Future` reconcile notes naming 15-ci-binaries | leg 3 (2026-12-26) |
| `bats --recursive tests/` (P3) | exit 0 | 272 ok / 0 not ok (255 before the new P3 file); one repeat-warm shell-init timing test read 993 ms vs its 900 ms bound on an intermediate run and passed at 684 ms on the final run — load-sensitive flake in a pre-existing test, untouched | leg 3 (2026-12-26) |
| `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD ./scripts/core/lint` && `./scripts/core/static_analysis` (P3) | exit 0 | lint 0 · static analysis 0 | leg 3 (2026-12-26) |
| `runner relay check 15-ci-binaries` / `relay obligations` / `unit-doc validate` / `phase-lint` (P3) | exit 0 / exit 0 / ok / exit 0 | check PASS fp cc8825365a4570ee (legs 2→3, state Active) · obligations verified 7/8→8/8 (O8 verified) · unit-doc ok · phase-lint PASS fp 854fabf2 unchanged | leg 3 (2026-12-26) |
| `bash -c 'source scripts/core/release.sh && release::checksums <tmp>/dist <tmp>/dist/checksums.txt'` with the F1 shape (caller-relative output + `cd dir` inside) | exit 0 | F1 fixed: exit 1 (`dist/checksums.txt: No such file or directory`) at the F1 reproducer (VF-1) at dc9c4a8; after the fold, exit 0, the output lands at `<caller-relative>/checksums.txt` (caller-relative resolved before `cd dir`, absolute normalized in-place) | leg 5 fold (2026-12-26) |
| `git archive HEAD .` to a bare tree + the fold diff, `bats tests/ci/release.bats` without `rust/target` | exit 0 | F2 fixed: the CI `test`-job shape (`rust/target` absent, CRITICAL at VF-2) is red with 24/24 ok — the pack-leg tests now run through empty fixture bins materialized by `setup_fixture_bins`, real binaries via `SLOTH_RELEASE_BIN_DIR` still win; `bats --recursive tests/` 272 ok at the batch tree | leg 5 fold (2026-12-26) |
| `release::checksums` under a `PATH` without `sha256sum` (macOS/BSD shape, VF-3) | exit 0 | F3 fixed: the GNU-only `find -printf` is gone (the sorted filename glob + `command -v sha256sum`/`shasum -a 256` fallback; keys are bare `a.tar.gz`-shaped A1 names, no `./` prefix); a `PATH` with `shasum` and no `sha256sum` produces the same 64-hex lines (reproduced under `env PATH=<tmp>/bin`), `sha256sum`-and-`shasum` digests identical | leg 5 fold (2026-12-26) |
| `action-validator 0.9.0 (mpalmer release binary v0.9.0) .github/workflows/ci.yml && release.yml` | exit 0 | both workflows stay valid after F4's `permissions: contents: read` block (ci.yml) — the F5 env-routing fix (TAG/REPO in the summary step) and F6's exact ref pins (`dtolnay/rust-toolchain@d915a31d3cb64096b97269d1c7dd6373c82e7d31`, `taiki-e/install-action@22bcfa50df7492e061fabef284e558f934ac863e`, resolved from the forge at fold time) | leg 5 fold (2026-12-26) |
| `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD ./scripts/core/lint && ./scripts/core/static_analysis` (fold) | exit 0 | lint 0 · static analysis 0 over the full F1+F2+F3+F4+F5+F6 fold surface (release.sh, release.bats, ci.yml, release.yml) | leg 5 fold (2026-12-26) |
| `bats --recursive tests/` (fold) | exit 0 | 272 ok / 0 not ok at the staged fold tree (unchanged count; the red probe moves 24/24 → 3 not ok only when the fixture helper is reverted to the pre-fold package leg — the VF-2 state) | leg 5 fold (2026-12-26) |

## Log

Append-only. `L1` is the request verbatim; later lines carry one kind token —
`E<n>` evidence run · `G<n>` gate run · `D<n>` owner decision · `P<n>` phase
progress · `F<n>` folded finding.

- **L1** — 2026-12-26, the request, verbatim:
  ```
  --from-issue #346
  ```
  (unit-lane pickup of a tracked feature issue with no unit folder; route
  `plan-from-issue` per the skill's Inputs table; roadmap row 15 registered
  in both ROADMAP files at lane open)
- **E1** — runner relay check 15-ci-binaries — exit 0 · verdict PASS · state
  Active · legs none→1 · phase P1 · fingerprint 178bac106e1809fe · transport
  pi-web (auto: bridge present) · dispatch: unresolved — $.commands.execute-phase
  cheap-tier route not configured (dispatch still carries the tier reference
  from relay tiers: execute cheap → qdiv0/subscription:deepseek/deepseek-v4.1-flash-1214,
  coherence-review strong → qdiv0/unlimited:z.ai/glm-5.3-flash thinking high) ·
  relay budget refusal recorded (docs/workflow/SKILL_CONTEXT_BUDGETS.json
  absent — declared manifest absence) · relay obligations open 8/8 (O1–O8
  planned, closes phase by phase)
- **F1** — fold 7f8d97825e5049a5d1b0b2ad0dab6b605cccd44c in `scripts/core/release.sh` — checksums output path resolved before `cd dir` (VF-1) · re-run `bash -c 'source scripts/core/release.sh && release::checksums <tmp>/dist <tmp>/dist/checksums.txt'` → 0 (was exit 1 at the VF-1 reproducer @dc9c4a8)
- **F2** — fold 7f8d97825e5049a5d1b0b2ad0dab6b605cccd44c in `tests/ci/release.bats` — package-leg fixtures via `setup_fixture_bins` + `SLOTH_RELEASE_BIN_DIR` precedence (VF-2) · re-run bare-HEAD-tree + fold diff with `rust/target` absent: `bats tests/ci/release.bats` → 24 ok (was 3 not ok @dc9c4a8)
- **F3** — fold 7f8d97825e5049a5d1b0b2ad0dab6b605cccd44c in `scripts/core/release.sh` — portable checksum list: sorted filename glob, `sha256sum` → `shasum -a 256` fallback, bare A1 keys (VF-3) · re-run `release::checksums` under a sha256sum-less PATH → 0, 64-hex bare-name lines, `-printf` gone
- **F4** — fold 7f8d97825e5049a5d1b0b2ad0dab6b605cccd44c in `.github/workflows/ci.yml` — top-level `permissions: contents: read` (VF-4) · re-run `rg -c 'contents: read' .github/workflows/ci.yml` → 1 (was 0)
- **F5** — fold 7f8d97825e5049a5d1b0b2ad0dab6b605cccd44c in `.github/workflows/release.yml` — summary step routes `ref_name`/`repository` through `env: TAG/REPO` (VF-5) · re-run `matches raw github.ref_name in the summary run block` → 0 (was 3)
- **F6** — fold 7f8d97825e5049a5d1b0b2ad0dab6b605cccd44c in `.github/workflows/release.yml` — `dtolnay/rust-toolchain@d915a31d3cb64096b97269d1c7dd6373c82e7d31` + `taiki-e/install-action@22bcfa50df7492e061fabef284e558f934ac863e` exact refs off the forge APIs (VF-6) · re-run `rg -c 'install-action@[0-9a-f]{40}' .github/workflows/release.yml` → 1 (was 0)
- **G4** — repo verification gate at HEAD 5365872e (leg 6 re-review gate
  run, gate-receipt producer): `scripts/core/lint` +
  `scripts/core/static_analysis` with `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD` —
  exit 0 · 2/2 checks passed · receipt
  `.agentic-workflow/gate/gate-receipt.json` verdict **pass**, manifest
  digest `325dac06be742a0ab24cae6672473376c5e8dbb58d3bb83da118fed4f465dfd0`
  re-run **current** at the re-review head (`gate-receipt verify` exit 0);
  the receipt JSON is the digest authority, not this line. Producer note, a
  correction to G3: the handshake document's schema token is
  `local-gate-result@1` with a `steps[]` array (`status` passed/failed,
  `exit_code`, `duration_ms`) — a `verdict`-shaped or wrongly-named-schema
  envelope degrades to `unrecognized-gate-output` (observed twice, fixed by
  matching the token the installed runner owns)
  producer): `scripts/core/lint` + `scripts/core/static_analysis` with
  `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD` — exit 0 · 2/2 checks passed · receipt
  `.agentic-workflow/gate/gate-receipt.json` verdict **pass** (2/2 checks,
  manifest digest re-run **current** via gate-receipt verify over the fold
  commit's signed bytes); the receipt JSON is the digest authority, not this
  line. Producer notes (session temp, recreated per leg): the gate script
  receives `--json <resultPath>` after the script path and inherits the
  launcher's cwd (project root) — parse argv from `--json`, never from positional
  index 2 (a positional misparse turned `root` into `--json` and spawned the
  checks with a nonexistent cwd → ENOENT + degraded, observed and fixed);
  also, invoking the producer through codemode tool routing strips `PATH` from
  the CLI's env — the bash launcher (`~/.local/bin/agentic-workflow`) is the
  working route; the npm `action-validator` package is an unrelated name-squatter
  (real validator: mpalmer 0.9.0 release binary — npm registry carries only
  0.0.1–0.0.7)
- **R2** — HEAD 7f8d97825e5049a5d1b0b2ad0dab6b605cccd44c (fold head, cycle 2
  pending): the fold of F1–F6 landed at 7f8d978 (fix ↑ narrated per finding
  with its recomputable re-run); re-review attempt 2 of 3 runs at this head.
  Path-protection checkpoint over the batch (base dc9c4a8 → fold head, phase
  P3): `PATH-GUARD fail — malformed-declaration` (DEGRADED — missing-config:
  shipped defaults in force; offenders: none, checked 8) — the degraded
  verdict is quoted and the fold proceeds per `fold-path-checkpoint@1`
- **R3** — HEAD 5365872e83f1d6212c099e4c555e2550572ac04e, cycle 2, verdict:
  **PASS** — leg-6 fresh-context delta re-review (attempt 2 of 3; topology
  `review-topology@1` isolated, pass routing all floors → inline, inherit;
  self-supervising-diff FAIL is parametric-surface noise: no reviewed byte
  intersects a declared supervisory surface) over the fold delta
  dc9c4a8→5365872 with every `folded: yes` row re-verified at its cited
  location first: F1 re-run `release::checksums <tmp>/dist
  <tmp>/dist/checksums.txt` → 0, F2 bare-HEAD-archive 24/24 ok with
  `rust/target` absent, F3 sha256sum-less-PATH re-run → 0 identical digest,
  F4/F5/F6 confirmed by direct read (top-level permission, zero raw
  `${{ github.* }}` in the summary run block, both 40-hex pins) — all six
  defects gone, no regression row. Delta-scope arithmetic: 4 affecting files,
  added+deleted ≈ 146 ≤ 200 → no width/size escalation trigger. Four
  isolated finder passes (code: 19/19 evaluated; security: 10 evaluated,
  2 n/a; verify: 10 evaluated, 1 n/a — action-validator unavailable in the
  reviewer env, never faked; perf: 10 evaluated, 4 n/a) returned empty
  findings tables, PASS each; zero confirmed candidates → empty synthesized
  table → REVIEW-PASS. Gate at the review head green and current (G4);
  frozen acceptance recomputed = `ac-hash` exact match at 5365872. Report
  note (report-only, never persisted; captured by the code pass, disclosed
  by the helper's own comment): `setup_fixture_bins`'s cleanup deletes
  caller-prepared `rust/target/release/*-cli` stand-ins it did not create —
  a lane that runs release.bats through real built binaries should pass its
  own `SLOTH_RELEASE_BIN_DIR` and restore afterwards. `review-change:pass`
  receipt posted at PR #351 head, `review-receipt verify` current.
  AC1/AC3/AC6 live receipts remain post-merge facts (first tag push / PR
  checks / first release run), dispositioned in the PR body
- **R1** — HEAD 04aa97456cc090cfb89acaabc2e327d50cb654c7, cycle 1, verdict:
  FAIL — leg-4 coherence review (fresh context, isolated topology) over the
  whole relay result P1+P2+P3 against the charter and AC1–AC8; axes code /
  security / verify / perf; local receipts all green at the reviewed head —
  action-validator 0.9.0 both workflows exit 0, lint + static_analysis exit
  0, `bats --recursive tests/` 272 ok / 0 not ok, A1 package leg +
  fail-closed gate fixtures reproduced. Verdict FAIL on 6 open findings
  (F1–F6, `## Findings`): F1 BLOCKER — `release::checksums` resolves the
  output path after `cd dir`, so the publish job's
  `release::checksums dist dist/checksums.txt` opens `dist/dist/checksums.txt`
  and exits 1 on every tag push (reproduced with the exact workflow shape);
  F2 CRITICAL — release.bats package-leg tests 18–20 need
  `rust/target/release/*-cli` which CI's `test` job never builds (reproduced:
  3 fail with `rust/target` absent); F3 CRITICAL — GNU-only
  `find -printf` (+ `sha256sum`) in `release::checksums` breaks the macOS
  test leg and silently empties checksums under `set -e`; F4 WARNING —
  `ci.yml` carries no `permissions:` block against SPEC S8 least-privilege
  `contents: read`; F5 WARNING — `${{ github.ref_name }}` interpolated
  directly into the release-summary `run:` block (the same job's other steps
  route it through `env:`); F6 WARNING — `taiki-e/install-action@v2` mutable
  pin on the write path against SPEC S8 exact-ref pinning. Report-notes (not
  persisted): `./`-prefix risk folded into F3's fix, per-job env-block
  duplication (pre-existing style), `fetch-depth: 0` on the publish checkout,
  release-cache payload size. AC1/AC3 live receipts are post-merge facts
  (first tag push / PR checks), dispositioned honestly in the PR body.
- **VF-1** — scripts/core/release.sh:139 · reviewer review-change leg 4 ·
  HEAD 04aa97456cc090cfb89acaabc2e327d50cb654c7 · recheck `T=$(mktemp -d);
  mkdir -p "$T/dist"; printf x > "$T/dist/a.tar.gz"; cd "$T"; SLOTH_PATH=$PWD
  bash -c 'source …/scripts/core/release.sh && release::checksums dist
  dist/checksums.txt'` → exit 1, `dist/checksums.txt: No such file or
  directory` · confirmed
- **VF-2** — tests/ci/release.bats:161-194 · reviewer review-change leg 4 ·
  HEAD 04aa97456cc090cfb89acaabc2e327d50cb654c7 · recheck `mv rust/target
  /tmp && bats tests/ci/release.bats` → tests 18–20 `not ok` (pack_asset:
  no built binary); restored → all ok · confirmed
- **VF-3** — scripts/core/release.sh:143 · reviewer review-change leg 4 ·
  HEAD 04aa97456cc090cfb89acaabc2e327d50cb654c7 · recheck GNU-only
  `find -printf '%f\n'` + `sha256sum` vs BSD find/macOS (`find: -printf:
  unknown option`); sha256sum absent on macOS runners · confirmed
- **VF-4** — .github/workflows/ci.yml:1-23 · reviewer review-change leg 4 ·
  HEAD 04aa97456cc090cfb89acaabc2e327d50cb654c7 · recheck `rg -n permissions
  .github/workflows/ci.yml` → no match; SPEC S8 requires least-privilege
  `contents: read` on CI jobs · confirmed
- **VF-5** — .github/workflows/release.yml:185-197 · reviewer review-change
  leg 4 · HEAD 04aa97456cc090cfb89acaabc2e327d50cb654c7 · recheck raw
  `${{ github.ref_name }}` / `${{ github.repository }}` inside the summary
  `run:` block while the same job's other steps use `env: TAG:` · confirmed
- **VF-6** — .github/workflows/release.yml:88,103 · reviewer review-change
  leg 4 · HEAD 04aa97456cc090cfb89acaabc2e327d50cb654c7 · recheck
  `dtolnay/rust-toolchain@stable` + `taiki-e/install-action@v2` mutable refs
  on the write-privileged release path vs SPEC S8 exact-ref pinning ·
  confirmed
- **G2** — repo verification gate at HEAD 04aa9745 (leg 4 review gate run,
  gate-receipt producer): `scripts/core/lint` +
  `scripts/core/static_analysis` with `DOTFILES_PATH=$PWD SLOTH_PATH=$PWD` —
  exit 0 · 2/2 checks passed · receipt
  `.agentic-workflow/gate/gate-receipt.json` verdict pass, manifest digest
  re-run current (gate-receipt verify) at the ledger commit that carries this
  mark; the receipt JSON is the digest authority, not this line

- **R4** — leg 7 delivery-closure record: AC3's live PR-check receipt surfaced
  three real defects the battery couldn't see locally (CI was disabled until
  this PR): (1) all 31 `tests/ci/docs.bats` assertions shelled `rg`, absent on
  the ubuntu runner (15/17 failing exit 127, run 51910092801) — fixed by a
  `doc_search` helper in `tests/helpers/setup.bash` (prefer `rg`, fall back to
  `grep -nE`), assertion semantics unchanged; (2) `tests/shell/init_sloth.bats`
  diffs the pre-cache init against a pinned historical commit, unreachable on
  any depth-1 checkout (invalid object name, run 51912692418) — the test job
  now checks out with `fetch-depth: 0`; (3) GH ubuntu images pre-install
  Homebrew at `/home/linuxbrew` outside the scratch root, so the init's
  fixed-path scan resolved the system brew before the battery's stub, preset
  `HOMEBREW_PREFIX`, skipped `sloth::cached` and never wrote
  `cache/sloth/brew-prefix` (AC4-brew failing on its first cat, runs
  51910092801/51912692418/51913830140) — root cause proven by reproducing the
  identical failure in an `ubuntu:26.04` container with brew at that exact
  path, then the fix (pin `BREW_BIN=${_root}/bin/brew` in `init_snip`'s probe
  env) proven green in the same container twice. Path-protection justifications
  for the three post-freeze test edits were recorded in this unit's
  `decisions.md` (`path-protection-records@1`, P3 rows); no assertion was
  weakened — each fix repairs fixture/portability isolation only. Checks at
  86ba23d: `bats --recursive tests/` 272 ok / 0 not ok (both resolver routes
  re-run green) · lint + static_analysis exit 0. CI at 86ba23d: ubuntu legs
  100% green (run 51915598470); macOS legs queued on hosted capacity
  (E22-style, not a code signal).
- **R5** — HEAD (attempt 3 of 3, cycle 3 — corrections review over the
  CI-receipt fixfold delta 636adaf→1122f0e, verdict **PASS**): the
  post-REVIEW-PASS commits (5dc1b51 doc_search portability, 29b91ba
  fetch-depth, 86ba23d BREW_BIN pin, 1122f0e R4) are behaviour-bearing, so
  the leg-6 receipt could not carry them and review attempt 3 is consumed
  exactly for these corrections, per the relay review budget. Six isolated
  finder passes (code correctness; code re-sweep on the test-contract lens
  comparing every doc_search pattern's `rg -n` vs `grep -nE` output on the
  real target files; security; security re-sweep on the CI-trust/supply-chain
  lens; verify re-running all four bats batteries + both gate scripts with
  observed outputs; perf) each returned an empty findings table, PASS — incl.
  the negative-control (`-ne 0`) assertions holding on both tools and the
  BREW_BIN pin weakening no frozen assertion (the battery never asserted the
  fixed-path scan). Machine delta scope: 7 files, added+deleted ≈ 115 ≤ 200 →
  delta mode held. `review-change:pass` receipt posted at the settled head
  (`--scope-base origin/main` manifest), `review-receipt verify` current.
  macOS-leg caveat carried honestly: GitHub-hosted macOS runners have
  cancelled this PR's matrix legs since 2026-12-24 (runs 51915598470,
  51917293526; conclusion `cancelled`, no test output; the same cancellation
  pattern shows on the repo's Dec-24 pre-PR runs — capacity, not code);
  ubuntu legs green on every run incl. the 272-test battery and the cargo
  workspace job (AC3's live receipt, ubuntu half).
- **E6** — leg 8 CI-watch evidence (the owner's wait_macos condition tested
  against reality): macOS hosted-runner capacity RETURNED on 2026-12-26 —
  PR #351's run 51969837042 at 84cd52b ran all nine checks; ubuntu 6/6 pass;
  the three macOS legs entered the queue and were cancelled at ~15 min
  (`conclusion: cancelled`, zero steps). The capacity pattern then alternated
  across same-day runs: two earlier runs (51920711496 @8ff4207,
  51920686889 @b51a635) DID execute macOS legs and FAILED on real,
  deterministic, pre-existing defects (full narration below under R6;
  md5-identity vs origin/main, determinism across runs, out-of-diff
  surfaces). The 15-ci-binaries battery itself was platform-clean.
- **E7** — leg 9 CI-watch evidence (the fixes on the macOS legs): run
  51983608987 @c42f6db — after the two portability fixes (d2e2c6e bin/open
  readarray→read-loop #352; c42f6db files.sh GNU-realpath→POSIX cd+pwd-P
  #353) — ubuntu 6/6 green; 💅 Format (macos) acquires a runner in ~22 s and
  PASSES on every attempt, but 🧪 Tests (macos) and 🦀 Rust (macos) were
  cancelled 5/5 attempts at exactly 15 min with runner_id 0 and zero steps —
  the documented GitHub-hosted macOS capacity-starvation signature
  (jobs queue ~15 min then platform-cancel; community discussions 212075,
  214411; actions/runner #4833), probabilistic per job, NOT a code signal.
  Fix verification is therefore container-based, not CI-based: (1) #352 —
  candidate collection proven on real bash 3.2.57 (podman
  docker.io/library/bash:3.2) vs bash 5.3 (ubuntu:26.04): same candidates,
  same pick, same empty-list behavior; (2) #353 —
  `files::backup_move_if_path_exists` proven on both shapes: BSD-ish
  (BusyBox realpath) 7/7 and GNU (coreutils -m) 7/7 replicates of the three
  CI-failing assertions + default-suffix + nonexistent-path no-op; (3)
  `cargo test --workspace` 219/219 (after --release build),
  `bats --recursive tests/` 272/272 (one pre-existing load-flake in the
  AC6 timing test re-run green), lint + static_analysis 0.
- **R7** — leg 9 disposition (fix_first, owner ask b9a13636): both defects
  FIXED and verified; PR #351's AC3 live receipt now blocks ONLY on the
  platform's macOS runner-acquisition lottery (E7), not on any code surface
  — the same distinction unit-02's E22 recorded when its macOS leg also
  couldn't acquire. The green-rollup condition the owner's merge
  authorization hangs on is now outside this repo's control; the relay
  returns the wait-or-override decision to the owner with the fixes done,
  receipts current, and the platform-vs-code distinction cleanly evidenced.
- **E8** — legs 10–11 CI evidence on the CHANGE_LABEL route (owner ask
  57c77d64): both workflows' `macos-latest` (=macos-26 pool) pinned to
  **`macos-15`** (distinct arm64 pool; still ships `/bin/bash` 3.2 so #352
  stays exercised; no test pins the label; action-validator 0.9.0 both
  files, ci batteries 56/56) — commit 484ffa5. MACOS-15 ACQUIRED THREE REAL
  RUNS, and each exposed one more latent defect, all fixed on this branch:
  (1) `🧪 Tests (macos-15)` real-ran at 22:38Z (run 52000631449) and failed
  tests 85–87 with NO stderr — third diagnosis round: the POSIX fallback
  worked, but canonicalizing an EXISTING path through `pwd -P` rewrote
  macOS's symlinked TMPDIR spelling (/var/folders/... → /private/var/...),
  so the echoed backup diverged from the caller's input by the /private
  prefix (GNU realpath would show the same rewrite; the old code simply
  never ran on macOS) — fixed by PRESERVING the caller's spelling for
  existing paths (only a missing father gets cd+pwd-P), 614d223, proven
  8/8 on both shapes incl. a symlinked-TMPDIR case; the re-run then
  **passed 🧪 Tests (macos-15) twice** (1m18s, runs 52033009343 rerun-3 and
  rerun-5) — the bats battery, 272/272, now PROVEN GREEN ON MACOS. (2)
  `🦀 Rust (macos-15)` real-ran at 614d223 (run 52022243201, 3m54s) and
  failed exactly one test: `update_replaces_the_binary_rename_into_place`
  — `NoReleaseFound { target: Some("macos-aarch64") }`: the four
  self-update tests passed `target` from RAW `std::env::consts::OS`
  (`macos`) while A1's convention uses `darwin` — fixed by one
  `host_target()` helper with the production mapping (main.rs already
  mapped), bce872b, 9/9 + workspace 219/219. (3) `💅 Format (macos-15)`
  green on every attempt.
- **R8** — leg 11 disposition: the CODE surface for AC3 is now proven green
  on macOS where the platform granted runners (Tests leg ×2 green,
  Format leg always green, Rust leg real-ran once with the only failure
  since fixed and locally proven). Remaining: `🦀 Rust (macos-15)` was
  NEVER granted a hosted runner on head bce872b — 10/10 spaced reruns over
  ~5.5 h cancelled at 15 m with runner_id 0 (the same acquisition
  starvation, now on the macos-15 pool for that one job), while
  Tests(macos-15) on the SAME head acquired twice. Defect count closed:
  #352 fixed+CI-proven (macOS legs green incl. the passthrough battery),
  #353 fixed+CI-proven (Tests leg green twice with the spelling fix),
  self-update target bug fixed+workspace-green (awaiting a Rust-leg
  observation the platform has not granted). AC3's macOS half is
  green-everywhere-the-platform-let-us-run; the residue is a one-job
  acquisition lottery the repo cannot influence.
  against reality): macOS hosted-runner capacity RETURNED on 2026-12-26 —
  PR #351's run 51969837042 at 84cd52b ran all nine checks; ubuntu 6/6 pass;
  the three macOS legs entered the queue and were cancelled at ~15 min
  (`conclusion: cancelled`, zero steps). The capacity pattern then alternated
  across same-day runs: two earlier runs (51920711496 @8ff4207,
  51920686889 @b51a635) DID execute macOS legs and FAILED on real,
  deterministic, pre-existing defects: (a) `🦀 Rust … (macos-latest)` — 2/26
  failures in `passthrough_open_clipboard_tests.rs`
  (`cli_open_matches_the_oracle_using_xdg_open_with_args`,
  `cli_open_prefers_a_sandbox_open_binary_over_the_os_branch`): the
  `bin/open` oracle dies at line 29 (`readarray: command not found`, exit
  127) — macOS `/bin/bash` is 3.2, `readarray` needs 4+; `bin/open` is
  byte-identical to origin/main (md5 7d997ff6… both) → issue #352; (b)
  `🧪 Tests (macos-latest)` — 3/272 failures in `tests/core/files.bats`
  (tests 85–87, `files::backup_move_if_path_exists`):
  `realpath: illegal option -- m` — `files.sh` (unchanged in this PR's
  diff) uses GNU `realpath -m`, BSD `realpath` rejects it → issue #353.
  Determinism: the same failure signature reproduced in every run that
  reached each step (readarray: runs 51920711496/51920686889/51915598470;
  realpath: runs 51920686889/51920556852). Neither failing surface is in
  this PR's diff (24 files: workflows, VERSION, docs, tests/ci+shell,
  release.sh, .gitattributes — no `bin/`, no `rust/`, no `scripts/core/src/`).
  The 15-ci-binaries battery itself is platform-clean: every macOS test
  outside the two surfaces passed (26/26 rust-side in the failing suite,
  269/272 in the bats battery).
- **R6** — leg 8 disposition (no code, no review consumed): the wait_macos
  premise ("macOS legs complete → green rollup → MERGE-READY → merge") was
  FALSIFIED by E6 — capacity returned but the macOS half failed on real,
  pre-existing surfaces outside AC1–AC8's scope. Dispositions: (1) both
  defects triaged to forge issues #352/#353 (root cause + fix direction);
  (2) PR #351's machine record refreshed honestly; (3) review budget stays
  3/3 spent; (4) merge decision returned to the owner — who answered
  fix_first (ask b9a13636), converting R6's triage into leg 9's fold.

## Progress log

- 2026-12-26 06:10 — P3 done (leg 3): `docs/developers.md` created with
  `## Release pipeline` runbook (version bump → `v<version>` tag, fail-closed
  tag==VERSION gate, A1 asset names + `checksums.txt`, forge Latest + movable
  `stable` marker, curl one-liner, FreeBSD `cross` caveat with the A2 gap
  disclosure, pointer at `.github/workflows/release.yml` +
  `scripts/core/release.sh`); root `README.md` gained
  `### Releases and downloads` under `## The sloth binary` (A1 names,
  `checksums.txt`, curl one-liners, `stable`/`latest`/pinned semantics) and its
  stale "No published Release exists yet" claim is gone; units 01/02 `## Future`
  release rows got reconcile notes (15-ci-binaries delivered the GitHub Releases
  leg, Homebrew tap + installer wiring remain); both ROADMAP files' row 15
  `in-progress` → `done`; new `tests/ci/docs.bats` (17 assertions) states the
  prose contract (red probe: 10/10 of its assertions fail when the P3 files are
  stashed). Checks: `test -f docs/developers.md` + runbook-section rg exit 0 ·
  `rg -c ci-binaries` in both ROADMAP files exit 0 (1 each, row `done`) ·
  `bats tests/ci/docs.bats` 17 ok · `bats --recursive tests/` 272 ok / 0 not ok
  · lint + static_analysis exit 0 — next: fresh-context coherence review
  (leg 4)

- 2026-12-26 05:00 — P2 done (leg 2): `.github/workflows/release.yml`
  added — `on: push.tags ['v*.*.*']` only, `permissions.contents: write` on
  the publish job (least-privilege `contents: read` elsewhere); `gate` job
  (`release::assert_tag_version`, fail-closed tag==VERSION before any build),
  `build-matrix` (`needs: gate`; six include rows linux/darwin/freebsd ×
  x86_64/aarch64; `cargo build --locked --release --target` on the native
  legs and `cross build --locked --release --target` on the freebsd legs with
  `taiki-e/install-action@v2` pinning `cross@0.2.5`; A1 packaging via
  `release::pack_asset` + `actions/upload-artifact@v4`),
  `publish` (`needs: [gate, build-matrix]`; `actions/download-artifact@v4`,
  `release::checksums` → one `checksums.txt`, `gh release create --verify-tag
  --latest`, `git tag -f stable` + `git push origin refs/tags/stable --force`,
  curl one-liner in the step summary). New `scripts/core/release.sh` helper
  (`assert_tag_version`, `asset_name`, `pack_asset`, `checksums`) and
  `tests/ci/release.bats` (24 assertions, red first: 21 fail at 6e2d1ae) →
  commit (this one). Lane pick for the release binary mapping: `dot` =
  `dot-cli` bin, `sloth` = `sloth-cli` bin (verified against
  `sloth self-update`'s `current_exe()` + `sloth --version`), tarball root
  entries `dot` / `sloth`; `stable` moves by tagging the pushed tag's commit
  (`$GITHUB_REF_NAME`). Checks: action-validator 0.9.0 release.yml exit 0 ·
  bats tests/ci/release.bats 24 ok · bats --recursive tests/ 255 ok · lint +
  static_analysis exit 0 · local linux-x86_64 package leg + fail-closed gate
  fixture receipts in Evidence — next: P3 docs/runbook/roadmap

- 2026-12-26 04:52 — P1 done (leg 1): root `VERSION` (0.1.0, = workspace
  version, all crate versions pinned to it; `.gitattributes` keeps it
  LF-exact for the P2 gate); `ci.yml` triggers re-enabled (`push` on `main`
  paths-filtered to `rust/**`/`bin/**`/`installer`/`VERSION`,
  `pull_request` on `main`, `workflow_dispatch` retained non-gating), the
  manual-only note + `run_cargo` dispatch gate dropped, legacy `build` job
  retired (speed test → non-gating ubuntu `performance` job on the bench
  command, `continue-on-error: true`), DOTLY_* leftovers dropped, `cargo`
  job unchanged as the core; new `tests/ci/workflows.bats` (15 assertions,
  red first) → commit ca14ec4. Checks: action-validator 0.9.0 ci.yml exit 0
  · `bats tests/ci/workflows.bats` 15 ok · `bats --recursive tests/` 231 ok
  · lint + static_analysis exit 0 — next: P2 release.yml
- 2026-12-26 04:33 — Relay-seam resolution + packet bootstrap (leg 0): owner
  answered **relay legs** (ask ea5e8618); packet seeded at
  `.agentic-workflow/relays/15-ci-binaries/` (charter + Active baton legs
  none→1 phase P1 + leg-0 log), relay check PASS fp 178bac10, D3 row + E1
  logged → commit (this one) — next: dispatch leg 1 (P1, tier cheap)
- 2026-12-26 ~01:55 — Lane opened (`unit-lane --from-issue #346`): branch
  `feat/15-ci-binaries` (worktree), pre-spec (questions: none), SPEC
  scaffolded from issue #346 + repo discovery, phase-lint/scaffold PASS,
  ac-hash frozen e515bc53…, roadmap rows 15 registered both files → lane
  commit 7cdf21c pushed — next: relay seam (owner question), then P1
  (tier cheap per triage Tiers line)

## Next

Relay seam resolved by the owner: **relay legs** — packet seeded and checked
(`State: Active`, legs none→1, phase P1). Leg 1 (P1: ci.yml triggers +
VERSION file + legacy-job retirement) dispatches next; legs run one phase
each, then the coherence review (leg 4) closes with the receipt boundary
(push branch, PR `Closes #346`, /review-change receipt, `relay check` PASS
before `State: Complete`).

## References

- Issue #346 (the request): https://github.com/gtrabanco/dotSloth/issues/346
- Issue #347 (downstream consumer): https://github.com/gtrabanco/dotSloth/issues/347
- PR #345 (dispatch-only state): https://github.com/gtrabanco/dotSloth/pull/345
- PR #344 (dot-cli merge): https://github.com/gtrabanco/dotSloth/pull/344
- PR #348 (sloth-cli + A1): https://github.com/gtrabanco/dotSloth/pull/348
- `rust/README.md` (self-update contract S3/A1 employment)
- `.github/workflows/ci.yml` (dispatch-only state)
- `docs/pre-spec/2026-12-26-ci-binaries.md` (this request's pre-spec)
