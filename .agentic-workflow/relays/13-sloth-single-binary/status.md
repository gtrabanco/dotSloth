# Baton — 13-sloth-single-binary

State: Active
Legs: 3 done (P1, P2, P3) → 4
Phase: P4
Location: branch `feat/13-sloth-single-binary` @ b2275f3 (P3 implementation commit 0ea4c6d, docs 49ba5fc..b2275f3, pushed to origin; worktree
`../dotSloth-feat/13-sloth-single-binary`)
Progress: P1 + P2 + P3 complete.
- P1: `sloth-cli` + `sloth-lib` scaffolded, env-config (D3/D4) green,
  bundle/extract/manifest (D2), CI surface extended.
- P2: `sloth dot` side-pass (AC2 D3 override first-searched via
  `dot_cli::dispatch`; AC3 parity to the `bin/dot` oracle), `sloth up`
  through the sloth interpreter (D6) with the D4 binary-side
  `DOT_UP_EXTENSIONS` filter + `--split` pass-through (AC6), `sloth sloth`
  runner paths (AC4/D7), `bin/sloth` unit-02-pattern shim (binary-first →
  legacy fallback, `DOT_SLOTH_LEGACY=true` escape hatch, pre-P2 byte parity).
- P3: native `sloth open`/`pbcopy`/`pbpaste` (`launcher.rs` + `clipboard.rs`,
  INV-011 selection rules: clipboard xclip → platform pbcopy/pbpaste →
  `Unsupported feature` exit 0; open PATH `open` minus self → WSL cmd.exe /
  xdg-open / gnome-open / cygstart → exit 4 linux+cygwin, exit 1 unknown);
  the three `bin/{open,pbcopy,pbpaste}` binary-first shims with their pre-P3
  bodies preserved as the fallback (D5) and `DOT_{OPEN,PBCOPY,PBPASTE}_LEGACY`
  escape hatches; `open`'s self-exclusion honored by re-entering the shim
  with `SLOTH_BIN_MODE=open`; `sloth <sub> --help` stays clap's.
Evidence: SPEC Log E20–E23, G2 (diff-guard exception recorded); obligations
O4, O5 verified (O3 was verified at P2).
Remaining AC surfaces: self-update (AC7/AC14, `self_update` crate + asset
template A1 + rename-into-place battery) + docs (`rust/README.md` sloth-cli +
sloth-lib contracts, root `README.md` sloth usage/env/fallback) +
fmt/clippy climate (AC10–AC12) in P4; PR + roadmap rows (P5); coherence
review (leg 6).
Checks: workspace `cargo test --locked` 198 pass / 0 fail (172 at P2 + 26
new P3: clipboard selection 4, launcher selection 7, oracle parity 5, shims
6, cli help 1, os/wsl 2, plus unit edge cases) · `cargo fmt --check` 0 ·
`cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked
--release` 0 · repo gate (charter env) lint + static_analysis 0 · `shellcheck
-S warning bin/open bin/pbcopy bin/pbpaste` 0 · `git diff --exit-code -- bin/dot
bin/up` clean.
Review: none yet — first review leg is leg 6 (coherence review attempt 1
of 3).
Blockers: none.

Pointers for leg 4:
- `sloth-cli` deps now: `clap` (workspace), `docparser`, `dot-cli`,
  `sloth-lib`. P4 adds `self_update` (INV-016; GitHub Releases backend,
  `bin_name: sloth`, asset template `sloth-{tag}-{os}-{arch}.tar.gz`, A1) —
  check the latest crate version and `cargo add` (Cargo.lock is committed).
- P3's `open` pattern: the binary re-enters the `bin/open` shim with
  `SLOTH_BIN_MODE=open` because the shim's `FULL_SCRIPT_PATH` is what makes
  self-exclusion exact; `main.rs` reads `SLOTH_BIN_MODE` only for `open`.
- `clipboard.rs` and `launcher.rs` are pure decision units (`plan()` returns
  `Run`/`Unsupported`/`Fail`); the CLI tests compare stdout+stderr+exit
  against the Bash `bin/{open,pbcopy,pbpaste}` oracles copied into a scratch
  `fixtures/bin/` (the repo copy would otherwise see itself on PATH).
- P3 diff-guard exception is SPEC G2 (1310 lines / 8 files, tests-first).
- `bin/{open,pbcopy,pbpaste}` preambles mirror `bin/sloth`'s three-level
  lookup; shellcheck + shfmt are clean — keep them so.
