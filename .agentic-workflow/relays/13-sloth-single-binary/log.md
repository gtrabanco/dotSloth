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
