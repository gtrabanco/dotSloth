# Log — 13-sloth-single-binary relay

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
