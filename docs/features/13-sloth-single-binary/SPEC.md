# 13 — sloth-single-binary

> One-line: rewrite the `sloth` entrypoints as a single self-contained binary
> — `sloth dot|up|sloth|pbcopy/pbpaste|open …` subcommands over the existing
> Rust workspace, env-var configuration (`DOT_SCRIPTS_DIR`,
> `DOT_UP_EXTENSIONS`), day-1 self-update, and the bundled core scripts —
> per issue #342.

type: feature
scope: standard
ac-hash: 080fa8ec82057f2970a2b88497a41af1e65fb3ed478d42bbc424b253c4e20cb1
roadmap_summary: Single self-contained binary — sloth subcommands (dot/up/sloth runner/pbcopy/pbpaste/open/self-update), DOT_SCRIPTS_DIR + DOT_UP_extensions env config, bundled scripts via include_dir

```text
doc-provenance@1
written_by: agentic-workflow@5.0.3
schema: @gtrabanco/agentic-workflow-schema@5.0.3
format: unit-doc@2
grammars: {"findings-table":1,"log-kind":1,"obligations":1,"unit-doc":1}
```

## Specs

**S1 — One binary replaces the entrypoints.**
> "Rewrite `sloth` as a **single self-contained binary** (Rust or Go) that
> replaces the current bash entrypoints (`bin/dot`, `bin/up`, `bin/pbcopy`,
> `bin/open`, …) with fast, interactive subcommands, while keeping 100%
> compatibility with the current script-discovery model." — issue #342 § Goal.
> Day-1 subcommands: `sloth dot`, `sloth up`, `sloth pbcopy`/`sloth pbpaste`,
> `sloth open` — "dot remains available as an alias". Stack: Rust in the
> existing workspace (D1). The script runner also ships as `sloth sloth
> <script> [args…]` (D7, the owner's day-1 extension).

**S2 — Env-var configuration.**
> "`DOT_SCRIPTS_DIR` — scripts directory override … `DOT_UP_EXTENSIONS` —
> extensions/targets for `up`. General principle: everything currently
> hardcoded or convention-based becomes configurable via env vars (and later
> a config file)." — issue #342 § Configuration (the names are the owner's).
> Bindings (owner decisions): `DOT_SCRIPTS_DIR` = first-searched with
> fallback (D3); `DOT_UP_EXTENSIONS` = binary-side filter → kept list passed
> to `bin/up` as `<package_managers>...` argv (D4).

**S3 — Self-update built in from day 1.**
> "**Self-update**: `sloth self-update` (or equivalent) built in from day 1" —
> issue #342 § Day-1 requirements. Target platforms "macOS and Linux
> (minimum)". Native self-update via the `self_update` crate, GitHub Releases
> backend (INV-016); asset template documented as the contract the release
> unit consumes (A1). The `SLOTH_UPDATE`-tag flow of `sloth_update.sh`
> (INV-017) is untouched — the native updater replaces only the *binary's*
> update path for the subcommands this unit ships.

**S4 — Bundle the core scripts with the binary.**
> "**Native core-library updates** … Preferred approach: bundle them with the
> binary so there is no separate libraries folder, making dotSloth 100%
> distributable as a single binary." — issue #342 § Day-1 requirements.
> Chosen: `scripts/` + `shell/` embedded compile-time via `include_dir`
> (`sloth-lib` crate, D2); extraction to the install root at
> install/update time; the bundle manifest is the release unit's contract.
> No prior bundling unit exists (roadmap rows 01–12) — this is the first.

**S5 — User-visible parity.**
> "Single binary, no runtime shell-script dependencies for the subcommands
> above. `dot <context> <script>` parity with current bash behaviour once the
> discovery contract is defined. `up` parity incl. package-manager detection.
> Self-update works on macOS and Linux. Env-var configuration documented." —
> issue #342 § Acceptance criteria, mapped into `## Acceptance criteria`
> below (AC1–AC14). The discovery contract stays today's (INV-013, INV-004:
> "the exact contract … not yet defined" stays deferred — this unit preserves,
> not redefines).

## Impact

**Consumes**: the merged `dot-cli` crate on `main` (unit 02, PR #344 merged
2026-12-24; `rust/README.md`); the Bash behavior surface (`bin/dot` 216 (the
unit-02 shim), `bin/up` 64, `bin/sloth` 50, `bin/{pbcopy,pbpaste}` 12 each,
`bin/open` 48; INV-009); `sloth_update.sh`'s `SLOTH_UPDATE` flow (INV-017);
CI's cargo job (`.github/workflows/ci.yml`, currently dispatch-only 9f25840).

**Feeds**: roadmap row 03 `rust-up-cli` (#238) consumes the env-config +
delegation helpers and keeps the D4 contract stable (residual promise);
units 01/02 `## Future` release/distribution rows consume the bundle manifest
and the updater's asset template; the fallback Bash bodies stay until a
release unit retires them (INV-025).

**Stops being true**: `bin/sloth` keeps its legacy body only as the shim's
fallback (D4 contract); `bin/{open,pbcopy,pbpaste}` keep their bodies as
documented fallbacks when the binary is absent (D5 shim surface); `bin/dot`
and `bin/up` are untouched. The `shell/init.scripts/` secret-fetch behavior
the issue deferred ("Infisical or other providers") is untouched.

**Ask before touching live surfaces**: none outstanding — the relay seam is
decided (Q5 → D5, `relays`), the subcommand scope is the issue's list plus
the owner's runner extension (D7), and every Bash file keeps a tested
fallback rather than being deleted. No `.env` file is read by Rust code; env
vars only.

### Design contract

**Crate layout** — `rust/crates/sloth-cli/{Cargo.toml,src/{main.rs,
env_config.rs,runner.rs,passthrough.rs,self_update.rs},tests/}` and
`rust/crates/sloth-lib/{Cargo.toml,src/lib.rs}` (bundle + extraction);
sloth-cli depends on sloth-lib (extract), docparser (runner help rendering)
and clap (workspace 4.6 pins, builder API per unit 02's A2).

**Env-config** (`env_config.rs`) — `scripts_dirs()` extends unit 02's
resolution: when `DOT_SCRIPTS_DIR` is set, its directory is *first-searched*
(D3): `<context>/<script>` and context listing try it first, then fall
through to today's chain (SLOTH_PATH → DOTFILES_PATH walks → DOTLY_PATH
alias — INV-013). Unset = byte-identical current behavior. `up_extensions()`
parses `DOT_UP_EXTENSIONS` (split on commas/whitespace, empty entries
dropped).

**Up filter** (`passthrough.rs`) — with extensions set: expand each entry
against `scripts/package/*` filenames in the resolved scripts dirs (bundled
tree included when the local tree lacks it); keep matches, warn unmatched
entries on stderr (`warning: no package target matches '<entry>'`), pass the
kept list to `bin/up` as its `<package_managers>...` argv (D6: through the
sloth interpreter — `exec $SLOTH_PATH/bin/sloth $SLOTH_PATH/bin/up
<kept-list>`). Unset: `bin/up` with no extra argv (D4's unset = current
behavior). The `--split` tmux mode rides the same argv pass-through
(INV-012).

**Runner** (`runner.rs`) — `sloth sloth <script> [args…]` (D7 boundary):
no args → exit 0; `-h`/`-v` → docparser-rendered help/version (the unit-02
render pattern — no docopts); non-executable script path → `exec bin/dot`
argv-equal (the `bin/sloth:24-32` delegation); executable script → delegate
to `bin/sloth` itself with `DOT_SLOTH_LEGACY=true` so its legacy
docs::parse-gated source path runs byte-identically (the executable-source
path is the install boundary — the bundled tree serves it).

**Passthroughs** (`passthrough.rs`) — `sloth open|pbcopy|pbpaste` implement
the selection rules natively (INV-011, pure std): pbcopy/pbpaste → xclip
(with `-o` for pbpaste) → pbcopy/pbpaste → unsupported; open → `type -a`
resolution minus self (PATH scan), else linux (WSL cmd.exe / xdg-open /
gnome-open) / cygwin cygstart / else the same error text + exit codes
(4 linux, 1 unknown).

**Self-update** (`self_update.rs`) — `self_update` crate (`github` backend),
`bin_name: sloth`, asset template `sloth-{tag}-{os}-{arch}.tar.gz` (A1),
in-place replace; a failed download leaves the running binary untouched.
Template + behavior documented in `rust/README.md`.

**Sloth lib** — `include_dir` embeds `scripts/` + `shell/`; `extract(root)`
writes the tree (idempotent, skips identical files, preserves exec bits);
build-time manifest (file count + sha256 per file) emitted for the release
unit. Bundled-tree lookup order for dispatch: extracted install local →
bundled (embedded) when the local tree lacks the entry.

**Shims** (P2/P3) — `bin/sloth` becomes the unit-02-pattern shim (binary →
legacy body fallback, escape hatch `DOT_SLOTH_LEGACY=true`); `bin/open`,
`bin/pbcopy`, `bin/pbpaste` gain a binary-first lookup with their current
bodies as documented fallbacks (byte-preserved). `bin/dot`,
`bin/up` untouched. All shims POSIX-bash + shellcheck clean (repo gate
scope). **Architecture invariants** (per `docs/architecture/ARCHITECTURE.md`):
the crates never re-implement library logic they delegate to Bash
(`package::`, `bin/up`, `bin/sloth`'s legacy body); the shim stays
POSIX-compatible; no Bash→Rust call back except the shims' exec.

## Non-goals

- Migrating `bin/up`'s update engine to Rust — "reworked natively later"
  (INV-002); row 03 owns it (#238 carries the timeouts/progress/concurrency
  requirements).
- Porting `bin/dot`'s deep dispatch beyond `sloth dot`'s side-pass —
  pass-through to the existing `dot` binary exactly as `bin/sloth`'s
  delegation does (`bin/sloth:24-32`), not re-porting.
- TUI ("To be designed separately", INV-005); secrets mechanism (deferred).
- Changing `scripts/core/src/*.sh` or any script content (bundling packages;
  it does not rewrite).
- Removing the fallback Bash bodies (their retirement is a later
  release/distribution unit — Future).
- Release/distribution infrastructure itself (Homebrew, publishing workflow,
  installer changes) — Future rows of units 01/02 own it; this unit delivers
  the updater that assumes a published Release.
- Env-var config beyond the two owner-named variables — "(and later a config
  file)": one class at a time, not wholesale.

## Future

- `open` (2026-12-24) — native `up`: progress bars, timeouts, concurrency
  (roadmap row 03; #238 carries the requirement list).
- `open` (2026-12-24) — secrets fetch natively (Infisical etc.) — issue
  #342 defers for investigation.
- `open` (2026-12-24) — config file beyond env vars — "(and later a config
  file)".
- `open` (2026-12-24) — retire the Bash fallback bodies in `bin/sloth`,
  `bin/{open,pbcopy,pbpaste}` once the binary is the only shipped surface
  (release/distribution unit).
- `open` (2026-12-24) — release/distribution: publishing workflow, Homebrew
  tap, signed/notarized macOS assets (INV-024), installer wiring — the
  updater this unit builds is its first consumer.
- `open` (2026-12-24) — script-discovery contract redefinition (INV-004) —
  "will be specified in a follow-up discussion before `dot` is
  implemented" — preserved, not redefined here.

## Future cost

- `sloth dot`'s pass-through contract must stay stable (binds: row 03,
  release unit).
- The shim fallback bodies serve binary-less installs until the retirement
  Future row (binds: release unit).
- `README`'s documented env contract (D3/D4 bindings) is the contract
  surface docs and row 03 keep stable (binds: row 03, docs owners).
- Bundling grows the binary size with the scripts tree — a release unit
  trimming/compressing the bundle binds `sloth-lib`'s manifest (binds:
  release unit).

## Applicable tests

- `cargo test --locked` (workspace; 119 prior + new batteries)
- `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings`
- Parity batteries vs the installed-surface Bash oracles in a
  `SLOTH_PATH=$PWD` sandbox
- Rename-into-place self-update battery
- Repository gate: `./scripts/core/lint` · `./scripts/core/static_analysis`
- CI ubuntu slice (AC13) + macOS arm (AC14 platform coverage)

## Known pre-existing issues

- `bin/sloth`'s `docs::parse` help path errors when docopts is absent
  (unit 02 E18-class note) — affects: only the fallback parity battery's
  expectations (kept bug-for-bug); the binary's paths avoid docopts by
  construction; does-not-affect: the Rust surfaces.
- CI macOS hosted-runner capacity cancellations (unit 01 E22 / unit 02 E22
  pattern) — affects: only the macOS half of AC13/AC14 receipts;
  does-not-affect: the ubuntu gating slice.
- `shell/init-sloth.sh` double blank line — pre-existing lint noise
  (`docs/LOGS.md` 2026-12-04) — affects: only if CI's lint job is red for
  reasons outside this unit's diff; does-not-affect: this unit's gate runs.

## Tasks

- P1 — Scaffold `sloth-cli` (bin+lib targets, clap workspace dep) +
  `sloth-lib` (include_dir embed + `extract(root)` + manifest), tests-first
  env-config battery (red) then `env_config.rs` green (D3 first-searched
  binding, DOTLY_PATH compat preserved), CI surface-list extension
  (validator: `cargo test --test env_config_tests` red→green; workspace
  `cargo test --locked` green with the battery included; `sloth-lib` extract
  test green)
  (Implements: S2, S4, S5)
  - Relevant files: rust/Cargo.toml, rust/Cargo.lock, rust/crates/sloth-cli/**, rust/crates/sloth-lib/**, .github/workflows/ci.yml
- P2 — `sloth dot` + `sloth up` side-pass (D6 interpreter delegation, D4
  filter) + `bin/sloth` shim (binary-first, legacy fallback,
  `DOT_SLOTH_LEGACY=true`), tests-first parity batteries (red) then green
  (validator: `cargo test --test passthrough_tests` exits 0 and
  `cargo test --test runner_tests` exits 0; the shim battery compares
  `--prefix`, `sloth <script> -h`, missing-script behavior between the
  pre-P2 `bin/sloth` and the new shim with the binary present and absent —
  all byte-identical)
  (Implements: S1, S5)
  - Relevant files: rust/crates/sloth-cli/**, bin/sloth
- P3 — Native passthroughs (`sloth open`/`pbcopy`/`pbpaste`, INV-011 rules)
  + `sloth sloth` runner paths (D7: docparser help, bin/dot exec, legacy
  delegate), tests-first batteries; `bin/{open,pbcopy,pbpaste}` binary-first
  fallbacks (bodies byte-preserved)
  (validator: `cargo test --locked` exits 0 with the new batteries green;
  the fallback bodies are byte-preserved via `git show main:bin/open
  bin/pbcopy bin/pbpaste` diff receipts)
  (Implements: S1, S5)
  - Relevant files: rust/crates/sloth-cli/**, bin/open, bin/pbcopy, bin/pbpaste
- P4 — Self-update (`self_update` crate, asset template A1,
  rename-into-place battery) + docs (`rust/README.md` sloth-cli+sloth-lib
  contracts, root `README.md` sloth usage + env vars + fallback contract)
  + fmt/clippy climate battery (validator: `cargo test --test
  self_update_tests` green; `./scripts/core/lint &&
  ./scripts/core/static_analysis` exit 0; README sections present)
  (Implements: S3, S4, S5)
  - Relevant files: rust/crates/sloth-cli/**, rust/README.md, README.md
- P5 — PR: open against main with `Closes #342`, green gate + green CI;
  roadmap rows 13 → done in both ROADMAP files (validator:
  `gh pr checks <PR-url>` exits 0 with the ubuntu cargo job green; both
  ROADMAP files' rows 13 read `done · [#<PR>]` — transition verified
  (Implements: S1, S5)
  - Relevant files: docs/ROADMAP.md, docs/features/ROADMAP.md

### Dev scenarios

| Scenario | Reproduces | Mechanism it drives |
|---|---|---|
| sloth:env-override-first | `DOT_SCRIPTS_DIR` tree fixture carries a script that only exists there | AC2 first-searched battery |
| sloth:env-override-fallback | the fixture is absent, dotSloth chain has it | AC2 fall-through battery |
| sloth:dot-passthrough | `sloth dot -v` / `--prefix` / missing script vs the `bin/dot` oracle in a `SLOTH_PATH=$PWD` sandbox | AC3 receipts |
| sloth:up-unset | `sloth up` argv receipt byte-equal to direct `bin/up` invocation (interpreter route) | AC6 unset battery |
| sloth:up-extensions-filter | `DOT_UP_EXTENSIONS="cargo,brew,ghost"` vs fixture `scripts/package/*` | AC6 filter + warn battery |
| sloth:up-split | `sloth up --split cargo` argv receipt | AC6 `--split` rides pass-through |
| sloth:runner-help | `sloth sloth <fixture> -h` vs `bin/sloth <fixture> -h` (docparser-rendered) | AC4 help parity |
| sloth:runner-nonexec | non-executable fixture script + arg → `bin/dot` exec argv-equal | AC4 delegation |
| sloth:runner-exec | executable fixture script path → legacy delegate receipt (DOT_SLOTH_LEGACY) | AC4 legacy path |
| sloth:open-xdg-open | `sloth open <file>` in an xdg-open sandbox | AC5 linux branch |
| sloth:pbcopy-xclip | `sloth pbcopy`/`pbpaste` in an xclip sandbox (round-trip) | AC5 clipboard |
| sloth:shim-fallback | binary absent, `bin/sloth` legacy body serves (DOT_SLOTH_LEGACY receipt) | fallback contract |
| sloth:self-update-replace | temp-copy `current_exe()` + forced-newer stub release | AC7 rename battery |
| sloth:bundle-extract | temp install with no local scripts tree | AC8 extraction receipts |

### Obligations

| obligation-id | authority-source | affected-use-case-or-invariant | phase | task | implementation-owner | validator | required-evidence | status |
|---|---|---|---|---|---|---|---|---|
| O1 | AC2 | env-config binding (D3, DOTLY compat) | P1 | crate scaffold | lane/leg | `cargo test --test env_config_tests` exits 0 | E8 | verified |
| O2 | AC13 | CI surface carries sloth-cli | P1 | CI extension | lane/leg | cargo job includes sloth-cli (workflow text + run receipt) | E12, E35, E38 | verified |
| O3 | AC3/AC4/AC6 | side-pass parity (dot/up/runner surfaces) | P2 | side-pass | lane/leg | passthrough + runner + shim batteries exit 0 | E lines | verified |
| O4 | AC5 | native passthroughs parity | P3 | passthroughs | lane/leg | passthrough battery exit 0 | E lines | verified |
| O5 | AC6 (D4 filter) | up-extensions filter contract for row 03 | P3 | up filter | lane/leg | filter battery exit 0 | E lines | verified |
| O6 | AC7, AC14 | self-update replace + platform coverage | P4 | self-update | lane/leg | rename battery + macOS spot receipt or recorded gap | E27–E31 | verified |
| O7 | AC8 | bundle + extraction + manifest | P1/P4 | sloth-lib | lane/leg | extract battery + manifest receipt | E9, E30 | verified |
| O8 | AC10–AC12 | workspace health + docs + repo gate | P4 | docs+gate | lane/leg | full battery + gate exits 0 | E24–E26, E32, E33 | verified |

## Acceptance criteria

- AC1 — Workspace green: `cargo test --locked` (workspace) exits 0 with the
  new batteries included and the prior 119 still passing. Command-verified.
- AC2 — Env config: with `DOT_SCRIPTS_DIR` set to a tree carrying
  `<context>/<script>` fixtures, `sloth dot <context> <script>` resolves
  there first (fixture runs); falls through to the dotSloth chain when the
  fixture is absent; unset, resolution is byte-identical to today's
  (`bin/dot` oracle receipts). (D3; scenario rows 1–2.)
- AC3 — `sloth dot` parity: exit codes and outputs for `-v`/`-l`/`--prefix`/
  `shellenv`/`-h` equal to today's `bin/dot` surface (unit 02's AC1/AC3
  receipts carry the contract; the sandbox battery re-runs against the
  `sloth dot` path). (S5; scenario row 3.)
- AC4 — `sloth sloth <script> [args]` parity: `-h`/`-v` render via docparser
  (byte-equality vs the `bin/sloth` `-h/-v` oracle on a fixture script);
  non-executable script → `bin/dot` exec with argv equality; executable
  script → the delegated legacy path runs (Log receipt); `sloth sloth` with
  no args exits 0. (D7; scenario rows 7–9.)
- AC5 — `sloth open`/`sloth pbcopy`/`sloth pbpaste` selection parity per
  platform exactly matching the Bash implementations (INV-011; sandbox
  battery: xclip present and absent, WSL/unknown-OS branches by fixture).
  (S5; scenario rows 10–11.)
- AC6 — `sloth up` parity: `bin/up` stays the engine; package-manager
  detection stays the script's; `DOT_UP_EXTENSIONS` unset → argv
  pass-through byte-equal to direct invocation; set → the kept list rides as
  `<package_managers>...` argv and unmatched entries warn on stderr;
  `--split` rides pass-through. (D4/D6; scenario rows 4–6.)
- AC7 — Self-update: `sloth self-update` checks GitHub Releases (asset
  template A1), replaces the binary atomically (rename-into-place battery on
  a `current_exe()` copy), and a failed download leaves the running binary
  untouched. Command-verified (battery); the live-Release run is a manual
  receipt (no published Release exists yet — Future).
- AC8 — Bundle + extraction: `sloth-lib` embeds `scripts/` + `shell/`;
  `extract(root)` into a temp tree reproduces the tree (count + hashes via
  the build manifest); idempotent re-extract skips identical files.
  Command-verified (battery).
- AC9 — CLI surface: `sloth --help`/`sloth <sub> --help` exit 0 non-empty;
  unknown subcommand/flag is a clap error exit 2. Command-verified (battery).
- AC10 — Docs: `rust/README.md` carries the sloth-cli library contract
  (env-config, runner, passthroughs, self-update template, up-filter
  contract for row 03) and the sloth-lib bundle/extraction contract; the
  root `README.md` documents `sloth [subcommand]` usage, the two env vars
  (the issue's "Env-var configuration documented"), and the fallback
  contract for binary-less installs.
- AC11 — Workspace health: `cargo fmt --check` exit 0;
  `cargo clippy --all-targets -- -D warnings` exit 0;
  `cargo build --locked --release` produces the binary. Command-verified.
- AC12 — Repo gate unaffected: `./scripts/core/lint` and
  `./scripts/core/static_analysis` exit 0 on the branch (the edited shims in
  the scanned tree). Command-verified.
- AC13 — CI: the cargo job surface carries `sloth-cli`; the ubuntu slice on
  the PR runs green including the new batteries. CI-run receipt; macOS
  carries the same definition (the capacity pattern).
- AC14 — Platform coverage: the self-update battery proves Linux behavior
  in-sandbox (recorded receipts); the macOS half of the subcommand surface
  comes from the same std-only, cfg-gated code paths — covered by the CI
  cargo job's macOS arm + a manual macOS spot-check receipt at P4 if
  available; where a macOS-run receipt cannot be produced in-sandbox, the
  Log records the gap and the release unit's macOS leg completes it.
  Honest-platform-gate (S3/S5; Windows is out of scope per the issue).

Frozen at design: the section's SHA-256 lands in the frontmatter as
`ac-hash` at freeze (Log F-line).

## Risk tier

Computed by `runner ceremony tier classify` over the unit's paths — the
verdict is the owner's (risk-tier-verdict@1); the lane-open run returned
`empty-change` fail-closed-upward (standard, no named signals — Log E4);
the scoped re-run with explicit paths lands here at P1:

```text
risk-tier-verdict@1
tier: standard
reason: empty-change at lane open (no explicit paths); scoped verdict pends at P1
reason_kind: empty-change
task_size: {understood: true, contained_risk: "contained", resumable_from_diff: true, ceremony: "unit-doc", verification: "gates"}
size_tier: standard
signals: []
changed_paths: 0
```

- **Tier** — standard · **Named high-risk item** — none at lane open
  (`signals: []`). Note: unit 02's high tier came from the `ci` signal on
  `.github/workflows/ci.yml`; this unit only extends the cargo job's
  surface list — if the scoped verdict or the coherence review upgrades
  the tier, the full review pass (`review-change`) is owed (recorded).

## Triaged steps

Paste of `runner unit-route --triage 13-sloth-single-binary` — authoritative
step list; the lane never re-derives, reorders or invents steps:

```text
TRIAGE — 13 (feature)
Steps: research, design, plan, implement, tests, evidence, review, docs
Tiers: research: cheap, design: strong, plan: cheap, implement: cheap, tests: strong, evidence: strong, review: strong, docs: cheap
Skipped: release: small scope
Budget: strong
Fused: design, plan
relay: bootstrap-needed — packet .agentic-workflow/relays/13-sloth-single-binary
legs: 6 = 5 phases + 1 coherence review
```

(Lane receipt, 2026-12-24: `unit-route --triage 13-sloth-single-binary --json`
returned steps research/design/plan/implement/tests/evidence/review/docs,
skipped release (small scope), tiers implement: cheap, tests/evidence/review:
strong, budget strong, fused design+plan, relay bootstrap-needed with
packet `.agentic-workflow/relays/13-sloth-single-binary`, 6 legs. The
research and fused design/plan judgment steps ran inline at lane open —
provenance in `sources.md` INV-001…INV-026, decisions D1–D7 with owner
answers (ask fed8f901), ACs frozen with `ac-hash`. `relay.kind =
bootstrap-needed` — the packet is seeded and `State: Active` set per the
owner's Q5/D5 answer; leg 1 dispatches by code.)

## Findings

OPEN rows only — rows are appended by `review-change`/`triage-issue` only.
Currently empty: R1–R7 folded at leg 7 (F1–F7), R8–R9 folded at leg 9 (F8–F9), F10 folded at leg 11 (owner-authorized exceptional fold — D9; `## Log` F10).

| id | S# / file:line | axis | severity | impact | class | route |
|---|---|---|---|---|---|---|

## Log

Append-only. `L1` is the request verbatim; later lines carry one kind token —
`E<n>` evidence run · `G<n>` gate run · `D<n>` owner decision · `P<n>` phase
progress · `F<n>` folded finding.

- **L1** — 2026-12-24, the request, verbatim:
  ```
  --from-issue #342
  ```
  (unit-lane pickup of a raw tracked feature issue with no unit folder;
  route `plan-from-issue` per the skill's Inputs table; roadmap row 13
  registered in both ROADMAP files at lane open)
- **E1** — 2026-12-24, `setup-env --check` · exit 1 · bun/uv/serena/engram/pi
  ok; MISSes are the workflow repo's authoring-checkout items (schema-dist,
  pi-crate-modules, dogfooding-vehicle), not this project's gate (unit 02 E1
  precedent)
- **E2** — 2026-12-24, `memory probe` · exit 0 · verdict: degraded
  (session-ambiguity failed:doctor-error findings, 2 flags; engram 3.9.0
  answering on http/mcp/binary/sync/instance rows) — degradation recorded
  per MEMORY.md, lane continues
- **E3** — 2026-12-24, `forge-read issue 342` · exit 0 · issue body ingested
  (goal, subcommands, config, discovery-open note, deferred list, day-1
  requirements, AC list) — quoted verbatim in `## Specs`
- **E4** — 2026-12-24, `ceremony tier classify` · exit 0 · `empty-change`
  fail-closed-upward verdict (no explicit paths) — recorded in
  `## Risk tier`; the scoped re-run with explicit paths pends at P1
- **E5** — 2026-12-24, repo gate spot (baseline health):
  `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles ./scripts/core/lint` ·
  exit 0 · `./scripts/core/static_analysis` · exit 0 on `main` @ 189289c
- **E6** — 2026-12-24, runner receipts at lane open (lane worktree
  `../dotSloth-feat/13-sloth-single-binary`, runner resolved via
  `/home/agent/.local/bin/agentic-workflow`):
  `unit-route --triage 13-sloth-single-binary --json` · exit 0 (block pasted
  in `## Triaged steps`) · `unit-doc 13-sloth-single-binary validate` ·
  exit 0 ok:true (section order repaired to the spec-by-reference shape) ·
  `scaffold-contract authoring docs/features/13-sloth-single-binary/SPEC.md
  --workspace .` · SCAFFOLD OK (ACCEPTANCE ABSENT = informational note,
  unit 02 precedent G1)
- **D1–D7** — 2026-12-24, owner answers (ask fed8f901): Q1 rust-workspace,
  Q2 bundle, Q3 fallback, Q4 filter, Q5 relay, Q6 interpreter, Q7
  binary-runner — rows in `decisions.md`; D1–D4, D6, D7 scoped `cross-unit`
  (promotions to `rust/README.md` land at the P4 docs task), D5 `unit-only`
- **P0** — 2026-12-24 19:20-19:35 — lane open: unit doc + ledgers (sources
  INV-001…INV-026, decisions D1–D7 + residual promises + assumptions) +
  pre-spec + relay packet seeded + roadmap row 13 registered → a7161f9
  (pushed to origin) — next: relay leg 1 (P1)
- **E7** — 2026-12-24 20:09, `cargo test --locked` · exit 0 · 133 passed (119 prior + 14 new); workspace green (AC1)
- **E8** — 2026-12-24 20:09, `cargo test -p sloth-cli --test env_config_tests` · exit 0 · 7/7 green: D3 first-searched binding (override, carry-only, fallthrough sloth→dotfiles, missing-override degrade, unset byte-identical) + DOT_UP_EXTENSIONS parser (commas/whitespace, empties dropped,
- **E9** — 2026-12-24 20:09, `cargo test -p sloth-lib --test bundle_tests` · exit 0 · 7/7 green: both trees embedded (build.rs muted walk; 140 files = repo regular-file count), manifest digests match embedded content, exec-bit ledger (775/664) restored on extract, byte-exact extraction
- **E10** — 2026-12-24 20:09, `cargo fmt --check && cargo clippy --all-targets -- -D warnings` · exit 0 · clean (sloth-cli + sloth-lib included)
- **E11** — 2026-12-24 20:09, `SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles ./scripts/core/lint && ./scripts/core/static_analysis` · exit 0 · repo gate green on the branch
- **E12** — 2026-12-24 20:09, `ci.yml cargo job inspection` · exit 0 · job text carries sloth-cli: name 'Rust (dot-cli + sloth-cli workspace)', Release build step covers both bins, test step named 'incl. sloth-cli env-config + sloth-lib bundle' (PR-run receipt at P5)
- **E13** — 2026-12-24 20:09, `ceremony tier classify --paths (scoped)` · exit 0 · risk-tier-verdict@1 tier standard, reason executable-content (rust/Cargo.toml), signals [] — E4's empty-change resolved
- **P1** — P1 complete: sloth-cli + sloth-lib scaffolded; env-config red→green (D3/D4); bundle+extract+manifest (D2); CI surface extended. Validators: env_config_tests 7/7, bundle_tests 7/7, workspace cargo test --locked 133 pass, fmt+clippy -D warnings clean, repo gate green (charter env). Scoped tier: standard, signals []. Next: P2.
- **E14** — 2026-12-24 21:05, P2 tests-first RED (`tests/passthrough_tests.rs` + `tests/runner_tests.rs` written before `passthrough.rs`/`runner.rs` existed): `cargo test --locked -p sloth-cli` · exit 101 · `error[E0432]: unresolved import sloth_cli::passthrough` / `runner` (plus the `bin/sloth` shim battery's `bin/sloth`-absent oracle failing) — red proof before implementation
- **E15** — 2026-12-24 21:20, `cargo test --locked -p sloth-cli --test passthrough_tests` · exit 0 · 19/19 green: dot side-pass argv untouched vs `bin/dot`, up through the sloth interpreter (D6), `DOT_UP_EXTENSIONS` filter kept+warned (D4), `--split` pass-through, delegation env; CLI AC2 override-first (`override-ran`) + fall-through (`-v`) and AC3 parity (`--prefix`/`-v`/missing-script) byte-equal to the `bin/dot` oracle
- **E16** — 2026-12-24 21:20, `cargo test --locked -p sloth-cli --test runner_tests` · exit 0 · 12/12 green: D7 paths (no-args exit 0; `-h` docparser render equal to `docs::parse_docopt` ANSI-stripped; `-v` version line; non-executable/missing → `bin/dot` argv-equal; executable → `bin/sloth` with `DOT_SLOTH_LEGACY=true`), plus end-to-end delegate-spawn receipts
- **E17** — 2026-12-24 21:20, `cargo test --locked -p sloth-cli --test shim_tests` · exit 0 · 8/8 green: `bin/sloth` three-level lookup (workspace target `sloth-cli sloth …` → PATH → legacy body), `DOT_SLOTH_LEGACY=true` escape hatch, and pre-P2 `bin/sloth` (`git show main:bin/sloth`) byte-parity for `--prefix`/missing-script/`-h` with the binary present and absent
- **E18** — 2026-12-24 21:25, `cargo test --locked` · exit 0 · 172 passed / 0 failed (was 133 at P1; +39 new sloth-cli tests: passthrough 19, runner 12, shim 8 — env_config 7 unchanged; docparser 11/10/17, dot-cli 25/24/9/11, sloth-lib 7); `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo build --locked --release` exit 0
- **E19** — 2026-12-24 21:25, `SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles ./scripts/core/lint && ./scripts/core/static_analysis` · exit 0 · repo gate green with the `bin/sloth` shim in the scanned tree; `shellcheck -S warning bin/sloth` exit 0; `git diff --exit-code -- bin/dot bin/up bin/open bin/pbcopy bin/pbpaste` clean (only `bin/sloth` edited)
- **G1** — 2026-12-24 21:30, `diff-guard --base cfefdfb` at P2 (new files tracked via `git add -N`): `Lines: 1765 > 400 · Files: 11 > 8` — BREACH on both lines and files recorded as exception: P2's validator content is the three tests-first batteries (passthrough 437, runner 409, shim 261 = 1107 lines of tests) plus the implementation they drove (`passthrough.rs` 114, `runner.rs` 197, `main.rs` +290, `bin/sloth` shim +18) and the doc/log receipts; tests-first doubles the count by design (the workflow forbids shrinking tests, and the phase cannot honestly be split — the shim battery, the runner and the side-pass are one P2 contract). Case recorded for the coherence review; no shrink performed.
- **P2** — P2 complete: `sloth dot` side-pass (AC2 D3 override first-searched via `dot_cli::dispatch`, AC3 parity to the `bin/dot` oracle), `sloth up` through the sloth interpreter (D6) with the `DOT_UP_EXTENSIONS` binary-side filter (D4) + `--split` pass-through (AC6), `sloth sloth` runner paths (AC4/D7), `bin/sloth` unit-02-pattern shim (binary-first → legacy fallback, `DOT_SLOTH_LEGACY` escape hatch). sloth-cli now depends on `docparser` (runner help), `dot-cli` (resolution/dispatch reuse), `sloth-lib` (extract). Validators: passthrough 19/19, runner 12/12, shim 8/8, workspace 172 pass, fmt+clippy clean, repo gate + shellcheck green. Next: P3.

- **E20** — 2026-12-24 22:10, P3 tests-first RED (`tests/passthrough_open_clipboard_tests.rs` written before `clipboard.rs`/`launcher.rs` existed): `cargo test --locked -p sloth-cli --test passthrough_open_clipboard_tests` · exit 101 · `error[E0432]: unresolved import sloth_cli::clipboard` / `sloth_cli::launcher` — red proof before implementation
- **E21** — 2026-12-24 22:40, `cargo test --locked -p sloth-cli --test passthrough_open_clipboard_tests` · exit 0 · 26/26 green: INV-011 selection rules (clipboard: xclip → platform pbcopy/pbpaste → Unsupported feature; launcher: PATH `open` minus self → WSL cmd.exe / xdg-open / gnome-open / cygstart → exit 4 linux, exit 1 unknown), plus CLI ↔ `bin/{open,pbcopy,pbpaste}` oracle parity receipts (present/absent xclip, linux failure branch, unknown-OS branch, xdg-open with args) and binary-first shim receipts
- **E22** — 2026-12-24 22:45, `cargo test --locked` · exit 0 · 198 passed / 0 failed (was 172; +26 P3 tests) · `cargo fmt --check` exit 0 · `cargo clippy --all-targets -- -D warnings` exit 0 · `cargo build --locked --release` exit 0
- **E23** — 2026-12-24 22:45, `SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles ./scripts/core/lint && ./scripts/core/static_analysis` · exit 0 · repo gate green with the three passthrough shims in the scanned tree; `shellcheck -S warning bin/open bin/pbcopy bin/pbpaste` exit 0; `git diff --exit-code -- bin/dot bin/up` clean (only the three passthrough entrypoints edited)
- **G2** — 2026-12-24 22:50, `diff-guard --base db7549a` at P3 (new files tracked via `git add -N`): `Lines: 1310 > 400 · Files: 8 > 8` — BREACH recorded as exception: the P3 validator content is the tests-first battery (837 lines) plus the two purpose-named modules (`launcher.rs` 181, `clipboard.rs` 108) and the three shim preambles (48) with the main.rs wiring (134); tests-first doubles the count and the phase is one AC5 contract; no shrink performed (same treatment as P2's G1); commit 0ea4c6d
- **P3** — P3 complete: native `sloth open`/`pbcopy`/`pbpaste` (`launcher.rs` + `clipboard.rs`, INV-011 selection rules, pure std), the three `bin/{open,pbcopy,pbpaste}` binary-first shims with the pre-P3 bodies preserved as fallback (D5), `open`'s self-exclusion honored through the shim re-entry (`SLOTH_BIN_MODE=open`). Validators: passthrough battery 26/26, workspace 198 pass, fmt+clippy clean, repo gate + shellcheck green. Next: P4.

- **E24** — 2026-12-24 23:10, P4 tests-first RED (`tests/self_update_tests.rs` written before `self_update.rs` existed): `cargo test -p sloth-cli --test self_update_tests` · exit 101 · `error[E0432]: unresolved import sloth_cli::self_update` — red proof before implementation
- **E25** — 2026-12-24 23:40, `cargo test -p sloth-cli --test self_update_tests` · exit 0 · 9/9 green: A1 asset template (`sloth-{tag}-{os}-{arch}.tar.gz`), GitHub API listing URL, rename-into-place replace over a loopback release server (inode changes, exec bit kept, new bytes win), failed download (404) leaves the binary bytes + inode untouched, up-to-date check reports without replacing, a non-200 listing is an error, `sloth self-update` CLI exits 1 with a stderr reason on a failed check
- **E26** — 2026-12-24 23:45, `cargo test --locked` · exit 0 · 209 passed / 0 failed (was 198; +11 P4: self_update battery 9 + 2 unit listing-parser tests) · `cargo fmt --check` exit 0 · `cargo clippy --all-targets -- -D warnings` exit 0 · `cargo build --locked --release` exit 0 (binary 7.9 MB)
- **E27** — 2026-12-24 23:50, `SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles ./scripts/core/lint && ./scripts/core/static_analysis` · exit 0 · repo gate green on the branch; `git diff --exit-code -- bin/dot bin/up` clean
- **E28** — 2026-12-24 23:55, `sloth --help` exit 0 (7 subcommands incl. `self-update`), `sloth <sub> --help` exit 0, `sloth bogus` exit 2 — AC9 surface re-verified on the release binary
- **E29** — 2026-12-24 23:56, live `sloth self-update` against `api.github.com/repos/gtrabanco/dotSloth/releases` · exit 1 · `ReleaseError: no release found with an asset for target linux-x86_64` — the listing fetch + parse work against the real API (a 403 without a product user agent was found and fixed: `sloth-cli/<version>` UA); no published Release exists yet, so AC7's live run stays the manual receipt
- **E30** — 2026-12-24 23:57, bundle/extraction receipt unchanged: `cargo test -p sloth-lib --test bundle_tests` 7/7 green (manifest digests + exec bits + idempotent extract) — O7 carries P1's E9
- **E31** — 2026-12-24 23:58, AC14 platform note: the self-update battery proves Linux behavior in-sandbox over a loopback release server; the macOS half is the same std-only `cfg`-gated paths, no macOS runner is available in this sandbox — the gap is recorded here and the release unit's macOS leg (CI cargo job arm) completes it
- **G3** — 2026-12-24 23:59, `diff-guard --base 49ba5fc` at P4: `Lines: 2998 > 400 · Files: 8 > 8` — BREACH recorded as exception: the P4 validator content is the tests-first battery (421 lines) + `self_update.rs` (325) + the lockfile churn from the `self_update` crate graph (~2018 insertions) + README sections; tests-first doubles the count and the phase is one AC7/AC10 contract; no shrink performed (same treatment as P2's G1 / P3's G2); commit d3edb96
- **P4** — P4 complete: native `sloth self-update` (`self_update.rs`: `self_update` crate GitHub backend, A1 template, rename-into-place, failed download untouched), docs (`rust/README.md` sloth-cli + sloth-lib contracts, root `README.md` `sloth` usage + env vars + fallback contract), fmt/clippy climate clean. Validators: self_update battery 9/9, workspace 209 pass, fmt+clippy clean, repo gate green, release build ok. Next: P5 (PR, roadmap rows) → coherence review.

- **E32** — 2026-12-24 21:05, P5 pre-PR re-run at 8e7a504: `cargo test --locked` 209 passed / 0 failed · `cargo fmt --check` 0 · `cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked --release` 0 · repo gate (charter env) lint + static_analysis 0 — AC1/AC11/AC12 reconfirmed at the PR head's parent.
- **E33** — 2026-12-24 21:10, `relay obligations 13-sloth-single-binary` · exit 1 · open obligation rows O1, O2 (their P1 evidence E8/E12 existed; status columns were never flipped) — fixed by closing O1 (`E8`) and O2 (`E12`, `E35`); re-run exit 0, 8/8 verified (O3–O8 already verified).
- **E34** — 2026-12-24 21:12, P5 PR opened: `gh pr create --base main --head feat/13-sloth-single-binary --body-file` → PR #348 (https://github.com/gtrabanco/dotSloth/pull/348), body carries `Closes #342`; roadmap row 13 in `docs/ROADMAP.md` and `docs/features/ROADMAP.md` → `done · [#348]` (132cf0d).
- **E35** — 2026-12-24 21:03, CI run 51666267867 at 132cf0d: ubuntu `💅 Format`/`🚀 Build`/`🧪 Tests`/`💿 Static analysis`/`💅 Lint` green, **`🦀 Rust (dot-cli + sloth-cli workspace) (ubuntu-latest)` FAILED** on six `passthrough_open_clipboard_tests` assertions (`left: Run { program: /usr/bin/open, args: [] }`) plus one oracle failure (`git show main:bin/open: fatal: invalid object name 'main'`) — the ubuntu runner ships `/usr/bin/open` (shadowed the sandbox `xdg-open` the fixtures assert) and a PR checkout carries no local `main` ref. Fix b5f9fd7: hermetic tools-only PATH fixtures (`system_tools_path`, no host `open`), `base_ref()` resolving `main` → `origin/main` → `HEAD^`, one shared `run_shim` retry helper for the `ExecutableFileBusy` race. macOS arms cancelled on hosted-runner capacity (the E22 pattern).
- **E36** — 2026-12-24 21:24, CI run 51669185103 at b5f9fd7: the P3 battery is green on ubuntu; **`cargo test -p sloth-lib --test bundle_tests` FAILED** on two mode assertions (`left: 493` = 0o755, `right: 509` = 0o775) — the P1 bundle ledger copied the checkout's umask-dependent mode (a 002 umask tree 0775/0664) into the release contract, so the 022 umask CI runner failed. Fix 4e259e5: `build.rs` canonicalizes modes (any exec bit → 0755, else 0644) and the battery asserts the canonical pair.
- **E37** — 2026-12-24 21:35, CI-shaped simulation of the fixed tree (clone at 022 umask, no local `main`, `/usr/bin/open` present, release build before tests as the workflow orders them): `cargo test --locked` 209 passed / 0 failed — the three CI failure classes are closed.
- **E38** — 2026-12-24 21:44, CI run 51672305188 at 4e259e5: **`🦀 Rust (dot-cli + sloth-cli workspace) (ubuntu-latest)` green** (release build + workspace build + workspace tests incl. sloth-cli env-config + sloth-lib bundle) alongside `🚀 Build`, `🧪 Tests`, `💅 Lint`, `💅 Format`, `💿 Static analysis`; macOS arms queued 15 min then cancelled on hosted-runner capacity (the known pattern, unit 01 E22 / unit 02 E23) — AC13 ubuntu slice verified, the macOS slice carries the same job definition and no code delta.
- **E39** — 2026-12-24 (leg 6, coherence review attempt 1), fresh-context battery re-run at fb48e73: `cargo test --locked` 209 passed / 0 failed · `cargo fmt --check` 0 · `cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked --release` 0 · repo gate lint + static_analysis 0 (charter env) — AC1/AC11/AC12 reconfirmed at the review head.
- **E40** — 2026-12-24 (leg 6), the review's isolated verify session re-drove the surface live: AC9 `--help` matrix + `bogus`/`--bogus` exit 2; AC2 override-first hit, miss fall-through, unset byte-equal to `bin/dot` (resolved paths); AC5 `open`/`pbcopy`/`pbpaste` argv + exit-code parity vs the `bin/*` oracles (incl. no-opener rc 4 + oracle text, unknown-OS rc 1); AC6 `DOT_UP_EXTENSIONS` warn/kept/split; AC7 offline failure clean (stderr reason, exit 1, binary untouched); `sloth self-update --help` 0. AC-adjacent divergences found are the R1–R7 rows.
- **G4** — 2026-12-24 (leg 6), review attempts used: 1 of 3 — verdict **REVIEW-FAIL** (cycle 1): R1 (high, AC4 `-v` oracle parity, live-verified: lexicographic pick vs `sort -Vr`, missing `SCRIPT_NAME` prefix, multi-line `#?` join, mid-line match), R2 (AC2 unresolvable-install wording), R3 (clap `help` subcommand exit 2), R4–R7 (dead/misleading surface + two structural nits, proposals). The typed `review-change:fail` verdict receipt posts at the reviewed head; corrections go to a fold leg (per fix-now routes), then re-review attempt 2 covers the corrections + changed evidence.
- **F1–F7** — 2026-12-24 (leg 7), all seven attempt-1 findings folded (cycle 1) — per-row root causes and fixes below:
- **F1** — folded R1 (high, AC4 `-v` oracle parity) — root cause: `script_version` was a parallel implementation of `docs::parse_version` instead of its branch tree: lexicographic `sort(); reverse()` vs the oracle's `sort -Vr` (live: `1.9.0` beat `1.10.0`), a dropped `SCRIPT_NAME` prefix (docs.sh:26-29 under bin/sloth:23's unconditional `SCRIPT_NAME=$(basename "$1")`), a space-join of the multi-line `#?` header (the oracle echoes raw, line-per-line, docs.sh:13-16, prefix-free), and a line-leading-only match where the oracle's awk accepts a mid-line `x=1 SCRIPT_VERSION="5.0"`. Fix: `runner::print_version` re-derived from scripts/core/src/docs.sh:7-31 branch-for-branch; the version pick reuses `dot_cli::builtins::version_cmp` (now `pub`, the same `sort -V` contract row 03 keeps stable); `script_name` reduced to bin/sloth:23's bare `basename`. Tests-first receipts E41 (5 oracle-parity tests, each pinned live-divergent before the fix). Commit: the leg-7 fold commit.
- **F2** — folded R2 (AC2 unset-byte-identical failure branch) — root cause: the unresolvable-install guard printed a binary-specific stderr line instead of `bin/dot:24`'s oracle `Error: Could not find the .Sloth source code.` (stdout, exit 1). Fix: both `run_dot` and `run_up` failure branches print the oracle line on stdout with exit 1. Test: `cli_dot_unresolvable_install_matches_the_bin_dot_oracle` (env-cleared subprocess vs the real `bin/dot`, byte-equal stdout + rc). Live re-verified in a neutral cwd (unset and nonexistent-`SLOTH_PATH`).
- **F3** — folded R3 (AC9-adjacent `help` exit code) — owner decision **D8**: `sloth help [sub]` exits 0, the clap convention, symmetric with `--help`; the fall-through to the unknown-argv arm (exit 2) was a surface accident, not a chosen contract. Fix: the `help` argv routes through clap's own machinery with exit 0. Test: `cli_help_subcommand_exits_zero_like_the_flags`.
- **F4** — folded R4 — the `run_dot` override guard re-checked `dirs.scripts_dir.is_some_and(…)` after the tuple pattern had already bound `Some(override_root)`; the guard now reads the bound value directly.
- **F5** — folded R5 — the three-step `kept.append`/swap dance in `run_up` is one `forwarded = filter.kept; forwarded.extend(argv)` (order live-verified: filtered managers first, then the raw argv).
- **F6** — folded R6 (delete) — `passthrough::up_env` deleted: no caller, no battery, and its "exported as given to the child" docstring was false (`spawn` never sets it; the child inherits the ambient value).
- **F7** — folded R7 (delete + correct) — `OpenOutcome::argv()` deleted (never called; main.rs inlines the extend); `clipboard::plan`'s discarded `self_dir` parameter removed and the false "signature symmetry with the launcher" docstring replaced with the real contract (PATH-only lookup, no self-exclusion).
- **E41** — 2026-12-24 (leg 7), tests-first R1 battery run red then green: `cargo test --locked -p sloth-cli --test runner_tests` — 5 new oracle-parity tests (`version_pick_follows_the_oracle_version_sort`, `version_output_carries_the_script_name_prefix_like_the_oracle`, `version_matches_the_oracle_on_mid_line_assignments`, `version_header_lines_echo_like_the_oracle_unjoined`, `version_fallback_is_the_oracle_v0_0_0_with_prefix`) each failing against the pre-fix implementation with the live-verified divergence, passing after; the oracle receipt drives `docs::parse_version` in a subprocess under bin/sloth:23's `SCRIPT_NAME=basename` preamble (docs.sh:100-101's exact branch); final 17/17 green.
- **E42** — 2026-12-24 (leg 7), fold battery re-run: `cargo test --locked` 216 passed / 0 failed (was 209; +7: 5 runner oracle-parity + R2 oracle + R3 help) · `cargo fmt --check` 0 · `cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked --release` 0 · repo gate lint + static_analysis 0 (charter env) · live surface: `sloth sloth /tmp/fx.sh -v` → `fx.sh 1.10.0` (matches oracle), `sloth help`/`sloth help dot` exit 0, unset+nowhere `sloth dot`/`sloth up` byte-equal the `bin/dot` oracle in a neutral cwd.
- **G5** — 2026-12-24 (leg 8), review attempts used: 2 of 3 — re-review **REVIEW-FAIL** (cycle 2), post-correction attempt over the corrections + changed evidence with prior supported decisions carried forward. Corrections verified as folded: R1's core (version pick via `version_cmp`, SCRIPT_NAME prefix, mid-line `x=1 SCRIPT_VERSION="5.0"`, v0.0.0 fallback) and R2's oracle wording byte-equal to `bin/dot` on stdout+exit 1 live; R3/D8 help exit 0 live; R4–R7 deletions present; full battery re-run green (216/0, fmt 0, clippy 0, release 0, repo gate lint+static_analysis 0, obligations 8/8, unit-doc ok:true). Two residual R1-contract divergences survived at the edge cases (R8 header whitespace trimming, R9 missing awk end-anchor on assignment lines — both live-verified against the same `docs::parse_version` subprocess the E41 battery drives, which the E41 fixtures did not cover). Typed `review-change:fail` receipt posted at the reviewed head (cycle 2, findings 2). Attempt 3 is the last.
- **D8** — 2026-12-24 (leg 7), R3 owner decision (deciding leg per the attempt-1 verdict): `sloth help [sub]` renders help and exits 0 — clap's own convention; the unknown-argv exit-2 arm keeps guarding genuinely unknown subcommands only. Recorded here and carried to the re-review's evidence set.
- **F8** — 2026-12-24 (leg 9), folded R8 (AC4 `-v` header whitespace) — root cause: `version_text`'s header loop `.trim()`ed each `#?` line both ends where docs.sh:14's awk (`sub(/^#\? ?/, "", $0)`) strips only `#?` plus at most one leading space. Fix: the strip is `strip_prefix("#?")` + one optional space; the rebuilt branch also models the `$( )` capture around the awk output (docs.sh:13) — ALL trailing newlines drop, so a bare `#?` line vanishes only while it trails and all-bare headers fall through to `v0.0.0` (live-probed: `#?\n#?\n` → `x.sh v0.0.0`). The header concatenation is byte-raw (`O(p)` over the lines, no per-line `String` churn). Tests-first receipt in E43 (`version_header_whitespace_is_the_oracle_strip_not_a_trim`, `version_header_bare_marker_lines_match_the_oracle`). Part of the leg-9 fold commit.
- **F9** — 2026-12-24 (leg 9), folded R9 (AC4 `-v` assignment end anchor + `$NF`) — root cause: the assignment branch matched `SCRIPT_VERSION` anywhere with no `"?;?$` end anchor and re-derived the value from the marker substring instead of awk's `$NF` of the gsub-collapsed whole line. Fix: `version_text`'s declared filter is now `assignment_nth_field` — selection replays the ERE tail (`"? (.[^";]*) "? ;? $` against the tail after one mandatory `[=| ]` separator, mawk no-backtracking semantics) and the value is the gsub'd line's LAST whitespace field, so the oracle's quirks hold: `"5.0";` → `;`, `""` → the marker token, `1|2` → `2`, `SCRIPT_VERSION ="5.0"` never selects (single mandatory separator), an unclosed `"` still selects (`.` may be the quote). A 28-line differential check (single- + multi-line fixtures ran through the real `docs::parse_version` vs the rebuilt branch, byte `cmp`) plus the E43 tests-first battery pin every case; internal to `version_text`, no API change. Part of the leg-9 fold commit.
- **V1** — AC11 · rust/crates/sloth-cli/src/runner.rs:152 · reviewer review-change · HEAD 785a419d427a46cc6e83409848c2bb3a9cd0ad70 · recheck `cargo fmt --check` from rust/ (reproduces: exit 1, single hunk — the `let declared` chain at line 152; corroboration: `git diff a4d67c8 -- rust/` empty and `git show 1e8bc19:.../runner.rs | rustfmt --check` exit 0, pinning the drift to a4d67c8's own bytes; `cargo test --locked` 219/0 and clippy 0 stay green) · confirmed
- **G6** — 2026-12-24 (leg 10), review attempts used: 3 of 3 — re-review **REVIEW-FAIL** (cycle 3), post-correction attempt over the R8/R9 corrections + E43/F8/F9 with prior supported decisions carried forward. Corrections verified folded: 22 live fixtures byte-equal the `docs::parse_version` oracle on the release binary, incl. 6 probes beyond E43's set (multi-pick `sort -Vr`, inner vs trailing bare `#?`, header/assignment precedence, `SCRIPT_VERSION|5`, `x=foo ... y=bar` gsub, 3-way pick); the 3 E43 parity tests green; `runner_tests` 20/20; `cargo test --locked` 219/0 · clippy 0 · release 0 · repo gate lint + static_analysis 0 · obligations 8/8 PASS · unit-doc validate ok:true · relay check PASS. One residual finding: **F10** (WARNING, AC11) — the fold commit a4d67c8 ships a rustfmt drift on its own hunk (`let declared` chain, runner.rs:152), so `cargo fmt --check` exits 1 at HEAD under both installed toolchains; E43's `fmt 0` receipt does not hold (the PR's next CI Format job would fail this tree). The attempt-3 budget is exhausted (relay note: any further leg must start from Needs help for owner review) — next leg folds F10 (one-line format) and re-runs the battery, with the re-review route taken from the owner's decision recorded in the relay packet.
- **F10** — 2026-12-24 (leg 11), folded F10 (AC11 rustfmt drift, attempt-3 finding) — root cause: the leg-9 fold commit a4d67c8 introduced a rustfmt drift on its own hunk (the `let declared: Vec<String>` chain at rust/crates/sloth-cli/src/runner.rs:152 did not collapse to one line under rustfmt 1.10.0/1.11.0 stable), so the frozen AC11 gate exited 1 at HEAD while E43 recorded `fmt 0` (a mis-run cited check — the drift was inside the fold commit's bytes; `git diff a4d67c8 -- rust/` empty and the pre-fold leg-7 head formatted clean). Fix: the chain is one line (`content.lines().filter_map(assignment_nth_field).collect()`), pure formatting, semantics byte-identical (all 219 tests incl. the 20 runner oracle-parity tests stay green). Part of the leg-11 fold commit 77dd7df.
- **E44** — 2026-12-24 (leg 11), fold F10 battery at head 77dd7df: `cargo test --locked` 219 passed / 0 failed · `cargo fmt --check` 0 (was 1 at a15d397 — F10 closed) · `cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked --release` 0 · repo gate lint + static_analysis 0 (charter env) · `runner_tests` 20/20 oracle-parity green.
- **D9** — 2026-12-24 (leg 11), owner decision (ask cacd898e, `f10_route` = authorize_fold_rereview): authorize the exceptional fold of F10 plus one further coherence re-review (cycle 4) beyond the exhausted 3-attempt budget, then the close-out ladder on pass. Recorded here and in the relay log; the review cap is lifted for this one final pass only.
- **G7** — 2026-12-24 (leg 11), coherence review cycle 4 (owner-authorized, D9), scope = F10 correction at 77dd7df + battery receipts E44: fold verified (one-line format drift closed, semantics unchanged), 0 confirmed findings, verdict **APPROVED**; review receipt posted at the PR head and verified current (baton `Review:` line).

## Next

Relay complete. Legs 1–5 executed P1–P5; leg 6 ran coherence review
attempt 1 of 3 (REVIEW-FAIL, R1–R7 folded F1–F7 at leg 7); leg 8 ran attempt
2 of 3 (REVIEW-FAIL, R8–R9 folded F8–F9 at leg 9); leg 10 ran attempt 3 of 3
(REVIEW-FAIL, F10 — the leg-9 fold's own rustfmt drift, fixed at leg 11 by
owner-authorized exceptional fold D9); leg 11 folded F10 at 77dd7df, re-ran
the battery (E44), passed the owner-authorized cycle-4 coherence review (G7,
APPROVED) and ran the close-out ladder (`review-change:pass` receipt current
at the PR head, `relay check` PASS, baton State: Complete). Merging PR #348
is the owner's explicit call.

## References

- [#342 — Rewrite sloth as a single binary: dot/up/pbcopy/open subcommands,
  env-var config, self-update](https://github.com/gtrabanco/dotSloth/issues/342)
  — this unit's issue (`Closes #342` at PR time)
- Roadmap row 13 (docs/ROADMAP.md, docs/features/ROADMAP.md — registered at
  lane open)
- Unit 02 SPEC (`docs/features/02-rust-dot-cli/SPEC.md`) — workspace + shim
  pattern + docparser contract this unit builds on
- Unit 01 SPEC (`docs/features/01-rust-tooling/SPEC.md`) — docparser contract
- `rust/README.md` — the contracts the docs task extends
- Pre-spec: `docs/pre-spec/2026-12-24-sloth-single-binary.md`
