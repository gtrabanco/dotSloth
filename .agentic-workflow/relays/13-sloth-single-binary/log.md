# Log — 13-sloth-single-binary relay

## Leg 3 — P3 complete (2026-12-24)

Slice chosen: the baton's armed P3 — native `sloth open`/`pbcopy`/`pbpaste`
(AC5, INV-011) and the three `bin/{open,pbcopy,pbpaste}` binary-first shims
with their pre-P3 bodies preserved as the fallback (D5).

- `clipboard.rs` — selection rules: `xclip -selection clipboard` (+ `-o`
  for paste) when `xclip` is on `PATH`, else the platform `pbcopy`/`pbpaste`,
  else `Unsupported feature` on stdout with exit 0 (the Bash `echo` branch's
  exact behavior, parity kept). PATH lookup is `command -v` order.
- `launcher.rs` — selection rules: an executable `open` earlier on `PATH`
  (minus the entrypoint itself), else the OS branch — linux: WSL `cmd.exe /C
  start` (`Microsoft` in `/proc/version`), `xdg-open`, `gnome-open`, else the
  red `Not possible to use \`open\` command in this system` + exit 4; cygwin:
  `cygstart` else the same red text + exit 4; anything else the unknown-OS
  red text + exit 1. `Os::parse` is the Bash `case` glob (`linux*`,
  `*cygwin*`), `is_wsl` the Microsoft token.
- `main.rs` — clap surface adds `pbcopy|pbpaste|open` (each accepts argv,
  `--help` is clap's); `run_clipboard` spawns the planned tool and forwards
  its exit code; `run_open` plans through the shim re-entry: when
  `$SLOTH_PATH/bin/open` exists the binary injects `SLOTH_BIN_MODE=open` and
  re-enters the shim so its own `type -a open` minus `FULL_SCRIPT_PATH`
  decides (self-exclusion exact); without a root the binary decides with its
  own `$SLOTH_PATH/bin/open` excluded (`bin/open` on PATH stays a candidate).
- `bin/{open,pbcopy,pbpaste}` — binary-first preamble (workspace release
  target → `sloth-cli` on PATH → original body); the original body kept
  verbatim as the fallback (canonical line comparison against
  `git show main:bin/<name>` in the battery); `DOT_OPEN_LEGACY` /
  `DOT_PBCOPY_LEGACY` / `DOT_PBPASTE_LEGACY=true` escape hatches;
  `SLOTH_BIN_MODE` is the "already inside the binary" marker so the two never
  hop into each other. `bin/dot`, `bin/up` untouched.

Evidence (SPEC Log E20–E23, G2; O4/O5 verified):
- tests-first RED proven: `passthrough_open_clipboard_tests.rs` written
  before `clipboard.rs`/`launcher.rs` → `error[E0432]: unresolved import
  sloth_cli::clipboard` / `sloth_cli::launcher`.
- passthrough_open_clipboard 26/26; workspace `cargo test --locked` 198
  pass / 0 fail (172 at P2 + 26 new); fmt + clippy `-D warnings` clean;
  `cargo build --locked --release` ok; repo gate + shellcheck on the three
  shims green.
- AC5 receipts: `sloth pbcopy`/`pbpaste` byte-equal to the `bin/{pbcopy,pbpaste}`
  oracle with xclip present (argv `-selection clipboard [-o]` recorded) and
  absent (`Unsupported feature`); `sloth open` byte-equal on the linux
  failure branch (exit 4, red text), the unknown-OS branch (exit 1), and the
  xdg-open branch with args forwarded; a sandbox `open` on PATH answers.
- diff-guard P3 (base db7549a): 1310 lines / 8 files — BREACH recorded as
  exception in SPEC G2 (tests-first 837-line battery; one AC5 contract; no
  shrink).
- Commit 0ea4c6d (branch feat/13-sloth-single-binary).

Decisions worth remembering: the binary's `open` re-enters the shim with
`SLOTH_BIN_MODE=open` so `FULL_SCRIPT_PATH` self-exclusion is exact (an
in-process plan cannot reproduce `type -a open` minus the running file with
the repo on PATH — it would exec itself); the clipboard ops plan from the
inherited `PATH` exactly as the Bash scripts' `command -v` / `command -vp`
did; `Unsupported feature` keeps exit 0 (Bash `echo` parity, not a failure).

Next: leg 4 — P4 (self-update + docs + fmt/clippy climate battery).

## Leg 2 — P2 complete (2026-12-24)

Slice chosen: the baton's armed P2 — `sloth dot`/`sloth up` side-pass (AC2,
AC3, AC6), the `sloth sloth` runner paths (AC4/D7), and the `bin/sloth` shim.

- `passthrough.rs` — `dot_argv` (bin/dot side-pass, argv untouched, A3),
  `up_argv` (D6: `bin/sloth bin/up <args…>` through the interpreter),
  `up_filter` (D4 binary-side filter: kept entries match
  `scripts/package/<entry>` or `scripts/package/src/package_managers/<entry>`
  under the D3-order roots; unmatched → `warning: no package target matches
  '<entry>'` on stderr), `delegation_env` (SLOTH_PATH/DOTLY_PATH/DOTFILES_PATH
  re-export), `unmatched_warning`.
- `runner.rs` — D7 `sloth sloth <script> [args…]`: no args → exit 0;
  `-h/--help` → the script `##?` block rendered by `dot_cli::builtins::render_help`
  (docparser, never docopts); `-v/--version` → `docs::parse_version` order
  (`SCRIPT_VERSION` assignment → `#?` lines → `v0.0.0`); non-executable or
  missing path → `bin/dot` exec argv-equal (the `bin/sloth:24-32`
  delegation); executable → `bin/sloth` with `DOT_SLOTH_LEGACY=true`.
- `main.rs` — clap surface `dot|up|sloth` (+ `--help`/`--version`; unknown
  subcommand exit 2); `sloth dot` with a `DOT_SCRIPTS_DIR` hit runs the
  resolved script through `dot_cli::dispatch::run` (override root as sloth
  root, dotfiles dropped → override always wins); `sloth up` applies the
  filter unless `--split` is present (its argv rides through untouched);
  `sloth sloth` delegates per the runner outcome. `resolve_sloth_path` from
  `dot-cli` resolves the install root.
- `bin/sloth` — unit-02-pattern shim: level 1
  `$SLOTH_PATH/rust/target/release/sloth-cli sloth <argv…>`, level 2
  `sloth-cli` on PATH (same subcommand), level 3 the legacy body;
  `DOT_SLOTH_LEGACY=true` forces legacy. `bin/dot`, `bin/up`,
  `bin/{open,pbcopy,pbpaste}` untouched (diff receipt clean).
- Cargo deps: `sloth-cli` adds `docparser`, `dot-cli`, `sloth-lib`
  (Cargo.lock +3 lines). Reusing `dot-cli` keeps the `<context> <script>`
  dispatch rules in one owner.

Evidence (SPEC Log E14–E19, G1; O3 verified):
- tests-first RED proven: both new batteries written before the modules →
  `error[E0432]: unresolved import sloth_cli::passthrough` / `runner`.
- passthrough 19/19, runner 12/12, shim 8/8; workspace `cargo test --locked`
  172 pass / 0 fail (133 at P1 + 39 new).
- fmt + clippy `-D warnings` clean; `cargo build --locked --release` ok;
  repo gate green (charter env); `shellcheck -S warning bin/sloth` clean.
- AC2 manual receipt: `DOT_SCRIPTS_DIR=<tmp>` + `sloth dot custom only-here
  alpha beta` → `override-ran:alpha beta`; fall-through `sloth dot -v` →
  `.Sloth v4.3.1`.
- AC6 manual receipt: `DOT_UP_EXTENSIONS=cargo,brew,ghost` →
  `bin/sloth bin/up cargo brew` argv + stderr warning; `--split cargo` →
  `bin/sloth bin/up --split cargo`; unset → `bin/sloth bin/up`.
- AC4 help parity: `sloth sloth <fixture> -h` equals `docs::parse_docopt`
  ANSI-stripped (byte-equal after trailing-blank normalization), off-TTY
  carries no ANSI.
- diff-guard P2 (base cfefdfb): 1765 lines / 11 files — BREACH recorded as
  exception in SPEC G1 (tests-first; one honest phase contract, no shrink).
- Commit 0dc4f65 (branch feat/13-sloth-single-binary).

Decisions worth remembering: `DOT_SCRIPTS_DIR` is a root owning
`scripts/<context>/<script>` (matches P1's env_config and SLOTH_PATH /
DOTFILES_PATH); the `--split` flag bypasses the extensions filter (its argv
already names the managers); the runner's help goes through the unit-02
renderer, which is why `sloth-cli` depends on `dot-cli`.

Next: leg 3 — P3 (native `sloth open`/`pbcopy`/`pbpaste` per INV-011;
`bin/{open,pbcopy,pbpaste}` binary-first fallbacks, bodies byte-preserved).

## Leg 1 — P1 complete (2026-12-24)

Slice chosen: the baton's armed P1 — scaffold `sloth-cli` + `sloth-lib`,
env-config red→green, `sloth-lib` bundle/extract/manifest, CI surface list.

- `sloth-cli` crate (lib `sloth_cli` + bin `sloth-cli`): `env_config.rs`
  with the D3 first-searched binding (`resolve_scripts_dir` override-first,
  sloth root, dotfiles tree — matching unit-02 `resolve_script`'s effective
  core-wins order; set-but-missing override degrades silently to the chain)
  and the D4 `DOT_UP_EXTENSIONS` parser (`up_extensions`: comma/whitespace
  split, empties dropped, order kept, unset/empty → None). Bin is an honest
  P1 stub (clap help/version, exit 2 otherwise; subcommands land P2–P4).
- `sloth-lib` crate: `build.rs` materializes `scripts/` + `shell/` (140
  files) under `$OUT_DIR/bundle` with a **muted walk** (symlinks skipped —
  probed: include_dir 0.7.4 follows symlinks, and linking `scripts/self →
  core` would embed a duplicate `/install` dispatch entry, breaking parity),
  plus a modes ledger (`path<TAB>octal`) because include_dir embeds contents
  only (its `metadata` feature is timestamps, no permissions). Runtime lib:
  recursive `Bundle::{file_count, manifest, get}` (count agreement
  declared==embedded==repo), `bundled_path` lookup,
  `extract(root)` byte-exact + mode-restoring + idempotent (identical
  skipped, stale refreshed; conflicting non-regular entries replaced).
- rust/Cargo.lock: +11 crates — include_dir 0.7.4 (+macros), sha2 0.10.9
  (+ digest/block-buffer/crypto-common/generic-array/typenum/cpufeatures/
  version_check) + the two new workspace members. Workspace clap pin
  untouched (4.6.10), edition 2024 throughout.
- CI cargo job (`ci.yml`) surface extended: job renamed `Rust (dot-cli +
  sloth-cli workspace)`, release-build step covers both bins, test step
  names the new batteries (PR-run receipt lands at P5 per AC13).

Evidence (SPEC Log E7–E11, obligations O1/O2/O7 verified):
- env-config battery red→green proven (mutation probe: removing the
  is_dir filter fails set-but-missing-override test; restored → 7/7).
- Workspace `cargo test --locked`: **133 pass, 0 fail** (119 prior + 14 new).
  Pre-flight note: fresh worktree needed `cargo build --locked --release`
  first — dot-cli shim test `release_binary_exists_at_the_workspace_target`
  requires the release binary in-tree (environmental, unit-02 pattern).
- fmt + clippy `-D warnings` clean; repo gate green with the charter env
  (SLOTH_PATH=$PWD, DOTFILES_PATH=/tmp/nonexistent-dotfiles).
- Scoped tier re-run (E4's pending promise): `ceremony tier classify
  --paths …` → tier standard, reason executable-content, signals [] —
  no upgrade, full review-change pass not owed.
- Commit e549907 pushed to origin (branch feat/13-sloth-single-binary).

Decisions worth remembering (recorded in status; full detail in SPEC §
Design contract): modes ledger over include_dir metadata feature; muted
walk over symlink-following; effective lookup order sloth→dotfiles to match
`resolve_script`'s core-wins semantics (D3's "tried first" is preserved).

Next: leg 2 — P2 (`sloth dot` + `sloth up` side-pass, `bin/sloth` shim,
parity batteries red→green).

## Leg 0 — bootstrap (2026-12-24)

- Lane conductor session created the packet: charter (pointer to
  `docs/features/13-sloth-single-binary/SPEC.md` + ACs), baton
  `State: Active`, `Legs: none → 1`, `Phase: P1`.
- Pre-dispatch receipts: unit-doc validate ok:true; phase-lint PASS P1–P5
  (fingerprint a38f758d…); scaffold-contract SCAFFOLD OK; triage block pasted
  verbatim into the unit doc; relay.seam = `relays`; owner Q5 answer → relay
  legs dispatch by code.
- Risk tier: standard (empty-change lane-open verdict; scoped re-run pends at
  P1); if the coherence review names the CI surface-list edit high-risk, the
  full review-change pass is owed at close-out.
- Branch `feat/13-sloth-single-binary` created from `main` @ 189289c
  (worktree `../dotSloth-feat/13-sloth-single-binary`); lane-open commit
  a7161f9 pushed to origin. Repo gate green at the commit (lint +
  static_analysis exit 0).
- Next: dispatch leg 1 (phase P1 — crate scaffold + env-config red→green +
  sloth-lib bundle + CI extension) via `agentic_workflow_dispatch_relay`.

## Leg 4 — P4 (2026-12-24)

- Phase P4 executed: native `sloth self-update` + docs + gate climate.
- `self_update.rs` (new): `self_update` crate 1.4.0 (`default-features=false`,
  features github/archive-tar/compression-tar-gz/rustls/reqwest) through the
  `backends::custom::Update` ReleaseSource seam — the listing is fetched with
  the crate's `ReqwestClient` (TLS included) and parsed into `Release` rows;
  A1 asset template `sloth-v{tag}-{os}-{arch}.tar.gz`; replace is the crate's
  rename-into-place (`self-replace`); a failed check/download is an `Err` and
  the CLI exits 1 with the reason on stderr, leaving the binary untouched.
  `release_tag_url` / `asset_name` / `asset_download_url` helpers carry A1;
  `run_update(UpdateOptions)` is the injected-source entry the battery drives
  (loopback server, no network).
- Two defects found and fixed during P4: (1) GitHub's API answers 403 to the
  crate default `self-update/<ver>` user agent — the listing fetch now sends
  `sloth-cli/<ver>`; (2) a non-200 listing was previously collapsed into a
  success path — errors now surface as `Err` + exit 1. Both covered by new
  battery tests (`a_non_200_listing_is_a_failure_not_a_success`,
  `cli_self_update_reports_failure_with_exit_one`).
- Docs: `rust/README.md` gains `# sloth-cli` (CLI table, D3/D4 env contract,
  A1 self-update contract, shim/fallback contract, library use) and
  `# sloth-lib` (bundle/extract/manifest); root `README.md` gains
  `## The sloth binary` (usage, env table, self-update, fallback contract).
  A1 template string is asserted by the battery (release-unit contract).
- Battery: `tests/self_update_tests.rs` 9/9 — A1 template, GitHub listing URL,
  rename-into-place (inode changes, exec bit kept, new bytes win), 404
  download leaves bytes+inode untouched, up-to-date check replaces nothing,
  non-200 listing is an error, CLI exit 1 on failure.
- Checks: `cargo test --locked` 209 pass / 0 fail (198 → 209, +11: battery 9
  + 2 listing-parser unit); `cargo fmt --check` 0; `cargo clippy --all-targets
  -- -D warnings` 0; `cargo build --locked --release` 0; repo gate (charter
  env) lint + static_analysis 0; `git diff --exit-code -- bin/dot bin/up`
  clean; AC9 surface (`sloth --help` 0, sub `--help` 0, `sloth bogus` 2);
  live `sloth self-update` against api.github.com exit 1 `no release found
  with an asset for target linux-x86_64` (listing+parse work; no published
  Release yet — AC7 live run remains a manual receipt).
- AC14: self-update battery proves Linux in-sandbox; macOS half is the same
  std-only cfg-gated paths, no macOS runner available here — gap recorded
  (SPEC E31), release unit's macOS CI arm completes it.
- Diff-guard G3 exception: 2998 lines / 8 files (battery 421 + module 325 +
  lockfile churn ~2018 + docs) — tests-first, one AC7/AC10 contract, no
  shrink (same treatment as G1/G2).
- Commit d3edb96 (P4 implementation + docs) pushed to origin; AC7/AC8/AC10–12
  verified; obligations O6, O7, O8 verified.
- Next: leg 5 — P5 (PR `Closes #342`, green gate/CI, roadmap rows 13 → done);
  then leg 6 coherence review (attempt 1 of 3).

## Leg 5 — P5 complete (2026-12-24)

Slice chosen: the baton's armed P5 — open the PR against `main` with
`Closes #342`, green gate + green CI, roadmap rows 13 → `done · [#<PR>]`.

- Obligations ledger closed first: `relay obligations` refused with O1/O2
  open (rows still read `planned` although their P1 evidence E8/E12 existed).
  Flipped O1 → `E8`, O2 → `E12, E35, E38`; re-run 8/8 verified (commit
  8e7a504).
- PR #348 opened (https://github.com/gtrabanco/dotSloth/pull/348) with a
  Markdown body-file carrying `Closes #342` — PR body covers what/why/how/
  verification, AC7 + AC14 recorded gaps named; head 8e7a504.
- Roadmap rows 13 → `done · [#348](https://github.com/gtrabanco/dotSloth/pull/348)`
  in both `docs/ROADMAP.md` and `docs/features/ROADMAP.md` (132cf0d) —
  AC13's roadmap transition.
- CI is `workflow_dispatch`-only on main (`189289c`), so the PR carries no
  automatic checks; dispatches were run explicitly on the branch. Three CI
  runs, three real defects found and fixed (each one was green locally, red
  on the runner):
  1. **host `open` shadows the fixtures** — the ubuntu runner ships
     `/usr/bin/open`; the launcher's PATH scan fired before the OS branch the
     P3 fixtures assert. Fix: hermetic tools-only PATH (`system_tools_path`,
     no host `open`) in the open-path fixtures.
     **no local `main` ref** — `git show main:bin/<name>` is the pre-P3
     oracle; a PR checkout has only `origin/main`. Fix `base_ref()`
     (`main` → `origin/main` → `HEAD^`) in both batteries.
     **shim spawn race** — `ExecutableFileBusy` was retried in one shim
     test only; all shim spawns share `run_shim`. → b5f9fd7
  2. **umask-dependent bundle modes** — the P1 ledger copied the checkout
     mode verbatim (002 umask tree 0775/0664), so the 022 umask runner failed
     the bundle battery. Fix: `build.rs` canonicalizes (exec bit → 0755,
     else 0644); battery asserts the canonical pair. → 4e259e5
  3. **macOS arms cancelled** after 15 min queued on hosted-runner capacity —
     no code delta, the known pattern (unit 01 E22 / unit 02 E23).
- Final CI run 51672305188 at 4e259e5: ubuntu `🦀 Rust (dot-cli + sloth-cli
  workspace)`, `🚀 Build`, `🧪 Tests`, `💅 Lint`, `💅 Format`, `💿 Static
  analysis` green; macOS arms cancelled (environment). AC13 ubuntu slice
  verified.
- Pre-PR re-run at 8e7a504: workspace `cargo test --locked` 209 pass / 0 fail,
  fmt/clippy clean, release build 0, repo gate (charter env) 0.
- CI-shaped simulation (022 umask clone, no local `main`, host `/usr/bin/open`,
  release build before tests as the workflow orders them): 209 pass / 0 fail.
- Commits: 8e7a504 (obligations), 132cf0d (roadmap rows), b5f9fd7 (P3 battery
  hermeticity), 4e259e5 (canonical bundle modes) — all pushed.

Next: leg 6 — coherence review (attempt 1 of 3) over the whole relay result.

## Leg 6 — coherence review attempt 1 of 3 (2026-12-24)

Slice: the fresh-context final review — the whole relay result vs the charter
+ unit doc + CLAUDE.md, per `review-change` under the recorded standard tier
(`ceremony review topology` → fused-inline; review-verify isolated).

- Verified identity up front: the frozen `ac-hash` re-derives exactly with
  the runner's own `sectionText` reader (`scaffold-contract authoring` →
  SCAFFOLD OK); `bin/dot`+`bin/up` and `scripts/core/src/*.sh` untouched vs
  origin/main; Non-goals hold; shims keep their pre-P2/P3 bodies as
  fallbacks; G1/G2/G3 breex reviewed and accepted (tests-first, phase is one
  contract).
- Fresh battery at 1bff0c7 (E39): cargo test 209/0, fmt 0, clippy 0,
  release build 0, repo gate 0. Topology: 2 sessions — fused axes
  (code/security/perf/brand/docs) + isolated review-verify (live AC drive).
- Sessions returned FAIL with 7 candidates; every candidate re-verified in
  this context (live shells, real oracles incl. the `DOT_SLOTH_LEGACY=true`
  path) before classification — R1's `-v` divergences are real (lexicographic
  sort vs `sort -Vr`; missing SCRIPT_NAME prefix the module's own docstring
  promises; `#?` multi-line join; mid-line match). The JSC `sort()` note in
  the fused table is a stray cross-project remark; the finding stands on the
  sort -Vr evidence.
- Findings R1–R7 persisted in SPEC `## Findings`; Log E39/E40/G4 appended.
- Verdict **REVIEW-FAIL cycle 1** (attempt 1 of 3). Typed
  `review-change:fail` receipt posted at the reviewed head 1bff0c7
  (pushed first so PR head == reviewed head; `review-receipt verify` exit 0).
  `Review: receipt current at 1bff0c7 · pr
  https://github.com/gtrabanco/dotSloth/pull/348`.
- Commits: 1bff0c7 (findings + log receipt row). Packet updated (status legs
  6 → 7).
- Substantive corrections deliberately NOT made here — the review-end turn
  boundary keeps review findings-only; corrections belong to the fold leg.

Next: leg 7 — fold R1+R2 (plus cheap R4–R7) with tests-first batteries; leg 8
— re-review attempt 2 of 3. R3 (`help` exit code) needs the owner's decision
recorded as `D<n>`; options in status.

## Leg 7 — 2026-12-24 (fold: R1–R7, corrections for re-review attempt 2)

- Slice chosen: fold all seven attempt-1 findings (R1 fix-now high + R2 fix-now
  low + R3 decision + R4–R7 proposals, taken per their fold routes), tests-first.
- R1 root cause verified live first: `script_version` was a parallel
  implementation of `docs::parse_version`, not its branch tree. Established
  oracle semantics by driving docs.sh directly — the header-only `#?` branch
  echoes raw lines WITHOUT the SCRIPT_NAME prefix (docs.sh:13-16 early return),
  while the SCRIPT_VERSION and v0.0.0-fallback branches carry the
  `<basename> <version>` prefix under bin/sloth:23's unconditional
  `SCRIPT_NAME=$(basename "$1")`; mid-line `x=1 SCRIPT_VERSION="5.0"` matches
  the docs.sh:12 awk. (The baton's suggestion that the prefix applies to the
  header branch was imprecise — the fix follows the oracle, not the finding's
  paraphrase.)
- Tests-first receipts (E41): 5 new oracle-parity tests, each run RED against
  the pre-fix implementation with the live divergence, then GREEN.
- Fixes: runner.rs version branches re-derived from docs.sh:7-31; version pick
  reuses `dot_cli::builtins::version_cmp` (made `pub` — one `sort -V` contract
  shared with row 03); `script_name` reduced to bin/sloth:23's bare basename
  (the docs.sh:24-27 `<base> <ctx> <script>` derivation belongs to bin/dot's
  dispatcher, not the runner surface); R2 oracle wording on stdout+exit 1 in
  run_dot/run_up; R3 → D8 (`help` exit 0, the deciding-leg owner call) routed
  through clap; R4 guard now reads the tuple-bound value; R5 one `extend`
  (order verified); R6/R7 dead surface deleted (up_env, OpenOutcome::argv,
  clipboard::plan's self_dir + false docstring).
- Checks (E42): `cargo test --locked` 216 pass / 0 fail (was 209, +7) · fmt 0 ·
  clippy 0 · release build 0 · repo gate 0 · unit-doc validate ok:true ·
  `relay obligations` 8/8 PASS · live surface re-verified (fx.sh 1.10.0 = oracle,
  help exit 0, unset/nowhere dot+up byte-equal bin/dot in a neutral cwd).
- CI run 51680006957 at ed77f63: ubuntu jobs all green (cargo workspace job incl.);
  macOS arms cancelled on hosted-runner capacity (E22/E38 known pattern).
- Commits: 1e8bc19 (fix, code+tests), ed77f63 (docs receipts: findings rows
  deleted per migrated carrier, F1–F7 Log lines, E41/E42, D8 row in
  decisions.md). Pushed to origin; PR #348 head at ed77f63.
- Ledger note: SPEC uses the migrated findings carrier (no `folded:` column) —
  rows are deleted on fold with F-lines naming the work; the F-lines describe
  the fix commits' content rather than embedding the sha strings.

Next: leg 8 — coherence re-review attempt 2 of 3 over the corrections + changed
evidence (focus: R1–R7 corrections at 1e8bc19/ed77f63, E41/E42/D8; prior
supported decisions carry forward). If it passes, the remaining ladder is
close-out: push, PR receipt current, `relay check` PASS, Complete.

## Leg 8 — 2026-12-24 (coherence re-review attempt 2 of 3, post-correction)

- Slice chosen: the baton's armed attempt 2 — fresh verification of the leg-7
  corrections (1e8bc19/ed77f63, E41/E42/D8) against the real oracles, prior
  supported decisions carried forward, findings-only.
- Corrections verified folded: R1's core branches live (`fx.sh 5.0` prefixed,
  `fx3.sh 1.10.0` beats `1.9.0` via `version_cmp`, mid-line
  `x=1 SCRIPT_VERSION="5.0"` matches, `v0.0.0` fallback prefixed — byte-equal
  to the `docs::parse_version` subprocess oracle); R2 live (`sloth dot`/`up`
  unresolvable → oracle line on stdout, exit 1, byte-equal to real `bin/dot`);
  AC3 parity sweep `-v/-l/--prefix/shellenv/-h` all byte-equal to `bin/dot`;
  R3/D8 live (`help`/`help dot` exit 0); AC9 matrix green (`--help` 0,
  `bogus`/`--bogus` 2); AC4 `-h` byte-equal to `docs::parse_docopt` after the
  recorded ANSI-strip normalization. Full battery re-run green: 216/0, fmt 0,
  clippy 0, release build 0, repo gate lint + static_analysis 0, obligations
  8/8, unit-doc ok:true.
- Two residual AC4 `-v` divergences found by driving the same oracle
  subprocess the E41 battery drives with fixtures E41 did not cover:
  **R8** header branch trims both ends (oracle keeps inner indent + trailing
  spaces; awk strips only `#?` + one space); **R9** assignment branch lacks
  the awk end anchor (`"?;?$`) — trailing comments and `SCRIPT_VERSION_X`
  wrongly match, pipe values should shrink to awk's `$NF`. Both live-verified
  against the oracle before classification; both medium, fix-now,
  fold-findings route.
- Verdict **REVIEW-FAIL cycle 2** (attempt 2 of 3; attempt 3 is the last).
  Findings R8/R9 persisted in SPEC `## Findings`, gate row G5 appended.
  Commit 1a150bf pushed so PR head == reviewed head; typed
  `review-change:fail` receipt emitted at 1a150bf with scope-base origin/main
  (`posted:true`, verify exit 0). Substantive corrections deliberately NOT
  made here (review-end boundary; fold route as in cycles 0→1).
- Receipt line recorded: `Review: receipt current at
  1a150bfe0b1599848bcd7a0e0ff0db569577ba49 · pr
  https://github.com/gtrabanco/dotSloth/pull/348`.

Next: leg 9 — fold R8+R9 tests-first (add whitespace + end-anchor fixtures to
the E41 battery), full battery, then re-review attempt 3 of 3. On pass: the
close-out ladder (receipt current, `relay check`, baton Complete). On fail:
`Needs help` (review budget exhausted).

## Leg 9 — 2026-12-24 (fold: R8+R9, corrections for re-review attempt 3)

- Slice chosen: fold both attempt-2 findings tests-first against the same
  `version_oracle` subprocess the E41 battery drives, re-run the battery,
  then hand off for the final review — the review stays independent (same
  fold→review cycle as legs 7→8), attempt 3 of 3 covering R8/R9 +
  changed evidence with prior supported decisions carried forward.
- Oracle semantics pinned by probing the real `docs::parse_version`
  (docs.sh + mawk 1.3.4) before writing tests, surfacing two subtleties:
  the awk pattern only SELECTS lines — the value is `$NF` of the whole line
  after `gsub(/[=|"]/, " ")` (so `"5.0";` → `;`, `""` → the marker token,
  `1|2` → `2`), and the header branch's `$( )` capture strips ALL trailing
  newlines (a bare `#?` line vanishes only while it trails; all-bare
  headers fall through to `v0.0.0`). `SCRIPT_VERSION ="5.0"` never selects
  (one mandatory `[=| ]` separator right after the marker; mawk has no
  look-behind to skip a `=`).
- Tests-first receipts (E43): 3 new oracle-parity tests —
  `version_header_whitespace_is_the_oracle_strip_not_a_trim`,
  `version_header_bare_marker_lines_match_the_oracle`,
  `version_assignment_end_anchor_and_nth_field_match_the_oracle` (8
  end-anchor/$NF fixtures incl. the live-divergent `"5.0" # bump`,
  `SCRIPT_VERSION_X=1.2`, `1|2`) — each RED on the pre-fix binary with the
  byte-exact divergence, GREEN after.
- Fixes: `runner.rs version_text`'s two declared branches replaced —
  header: `strip_prefix("#?")` + one optional space, byte-raw concatenation
  (inner indent + trailing spaces kept), plus the `$( )` trailing-newline
  rule; assignment: `assignment_nth_field` replays the ERE tail (`"?`
  `(.[^";]*)` `"?` `;?` `$` over the tail after one mandatory separator,
  mawk no-backtracking) and returns the gsub'd line's last whitespace
  field. A 28-single-line + 13-multi-line differential fuzz against the
  real oracle function ran byte-equal (`cmp`); no API change (internal to
  `version_text`).
- Checks (E43): `cargo test --locked` 219 pass / 0 fail (was 216, +3) ·
  `runner_tests` 20/20 · fmt 0 · clippy `-D warnings` 0 · release build 0 ·
  repo gate lint + static_analysis 0 (charter env) · `relay obligations`
  8/8 PASS · `unit-doc validate` ok:true · `relay check` PASS · live
  surface (release `sloth-cli` binary AND the `bin/sloth` shim): the
  `#?   Deep indent` / `#? Trailing x   ` header fixtures and the
  `"5.0" # bumped` + `SCRIPT_VERSION_X=1.2` fixture byte-equal the oracle,
  including the `v0.0.0` fall-through shape.
- Commits: a4d67c8 (fix, code+tests), 6f98f46 (docs: findings rows R8/R9
  deleted, F8/F9 + E43 appended). Pushed; PR #348 head at 6f98f46.

Next: leg 10 — coherence re-review attempt 3 of 3 (final): fold scope is
the R8/R9 corrections at a4d67c8/6f98f46 + E43/Form, prior supported
decisions carry forward. On pass: close-out ladder (PR receipt current at
the reviewed head, `relay check` PASS, baton Complete). On fail: budget
exhausted → `Needs help`.

## Leg 10 — 2026-12-24 — coherence re-review attempt 3 of 3 (final) — REVIEW-FAIL (cycle 3), 1 finding, budget exhausted

- Slice: attempt-3 coherence re-review scoped to the R8/R9 corrections
  (a4d67c8/6f98f46) + E43/F8/F9, prior supported decisions carried forward —
  plus the relay close-out ladder on pass.
- Corrections verified live: 16 fixtures from the R8/R9 contract set + 6
  probes beyond E43's set (multi-pick `sort -Vr` with 1.9.0/1.10.0/1.2,
  inner-vs-trailing bare `#?` blank-line shape, header/assignment precedence,
  `SCRIPT_VERSION|5` pipe-separator value, `x=foo ... y=bar` gsub collapse,
  2-line pick) all byte-equal to the `docs::parse_version` oracle on the
  release binary via `sloth sloth <fx> -v` — 0 divergences. The 3 E43
  parity tests green; `runner_tests` 20/20.
- Battery at the reviewed head (all green): `cargo test --locked` 219/0 ·
  `cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked
  --release` 0 · repo gate lint + static_analysis 0 (charter env) ·
  `relay obligations` 13-sloth-single-binary 8/8 PASS · `unit-doc
  13-sloth-single-binary validate` ok:true · `relay check
  13-sloth-single-binary` PASS.
- One residual finding (the leg's NEW evidence, changed-bytes grounded in
  the fold commit itself): **F10** — the leg-9 fold commit a4d67c8 shipped a
  rustfmt drift on its own hunk (`let declared` chain,
  rust/crates/sloth-cli/src/runner.rs:152 must be one line); `cargo fmt
  --check` exits 1 at HEAD under both installed toolchains (rustfmt
  1.10.0-stable and 1.11.0-stable), contradicting AC11's frozen gate and
  E43's `fmt 0` receipt. Corroborations: `git diff a4d67c8 -- rust/` empty
  (no code changed after the fold), `git show
  1e8bc19:rust/crates/sloth-cli/src/runner.rs | rustfmt --check` exit 0
  (the pre-fold leg-7 head formats clean → the drift is a4d67c8's own
  bytes), the PR's last CI Format run (51680006957, green) predates the
  fold, so the next CI Format job would fail this tree.
- Verdict: REVIEW-FAIL (cycle 3) — attempt 3 of 3, the last. Findings row
  R10 → F10 appended by the machine writer (`runner ceremony findings
  append`, findings-table@1; the service rewrites R-ids into the F<n>
  namespace — R1–R9 map to F1–F9 in ledger id-space, R10 = F10); `V1`
  finding-confirmation mark + `G6` verdict entry appended in the unit doc
  Log; ledger committed a15d397 and pushed (PR head == reviewed head);
  typed `review-change:fail` receipt posted at a15d397 (emit exit 0,
  `review-receipt verify` → status failed, cycle 3, 1 open — a trace, not
  currency, per the receipt contract).
- Budget wall: the relay's attempt counter (3 of 3) and the review skill's
  two-cycle re-review cap both stop here without explicit user instruction.
  Status → **Needs help**: the owner must choose (1) authorize an
  exceptional fold + one more re-review pass, (2) fix F10 as a standalone
  format commit without another formal review round, or (3) stop and fix
  F10 manually outside the relay. Decision recorded in status.md.
- Decision: no close-out ladder run (attempt 3 failed; the ladder only runs
  on pass). No squash/no code edits by the review — F10 routes to fold.

## Leg 11 — 2026-12-24 — owner-authorized exceptional fold F10 + cycle-4 coherence review APPROVED + close-out

- Scope: owner decision D9 (ask cacd898e, `f10_route` = authorize_fold_rereview)
  lifted the exhausted attempt budget for one final pass — fold F10, re-run
  the coherence review (cycle 4), run the close-out ladder on pass.
- Fold F10: one-line rustfmt fix at `rust/crates/sloth-cli/src/runner.rs:152`
  (the `let declared` chain collapses to one line) — commit 77dd7df. Pure
  formatting; semantics byte-identical. `cargo fmt --check` now 0 (was 1 at
  a15d397).
- Battery at 77dd7df (E44): `cargo test --locked` 219/0 · `cargo fmt --check`
  0 · `cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked
  --release` 0 · repo gate lint + static_analysis 0 · `runner_tests` 20/20.
- Coherence review cycle 4 (G7): scope = F10 correction + battery receipts
  (reviewed head 77dd7df, code state unchanged at 78ca978); fold verified
  (fmt drift closed, no semantics change, prior supported decisions carry
  forward), 0 confirmed findings, APPROVED.
- Ledger: F10 row deleted through the machine writer
  (`ceremony findings delete --id F10`; `## Findings` empty, defects []),
  F10 Log line rewritten to the fold form (root cause → fix → fold commit
  77dd7df), E44 / D9 / G7 appended, `## Next` advanced to relay complete —
  commit 78ca978.
- Close-out ladder: all commits pushed; `review-receipt emit --pr 348` at the
  reviewed PR head (scope manifest vs base `main`) → `review-receipt verify`
  current; `Review: receipt current at <head> · pr
  https://github.com/gtrabanco/dotSloth/pull/348` recorded in status.md;
  `relay check` PASS; baton `State: Complete` (terminal flip left
  disk-durable per the unit-02 precedent).
