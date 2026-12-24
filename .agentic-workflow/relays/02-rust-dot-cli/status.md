# Baton — 02-rust-dot-cli

State: Active
Legs: 1 → 2
Phase: P2
Location: branch `feat/02-rust-dot-cli` @ 804c72f
Progress: Leg 1 (P1) done: `dot-cli` crate scaffolded (`rust/crates/dot-cli`, bin+lib, clap workspace dep wired, tempfile dev-dep added), `resolve::resolve_sloth_path`/`Resolution` ported tests-first (red exit 101 → green 59 workspace tests) and exported for unit 03, CI `cargo` job (ubuntu+macos, `rust/` cwd) added to `.github/workflows/ci.yml` (D3/O4). Diff-guard BREACH recorded as exception (518>400 lines / 11>8 files incl. 124-line generated Cargo.lock; G3 in unit doc) — no honest split inside P1. Evidence: E5–E8, G2, P2 in the unit doc `## Log`.
Evidence: `docs/features/02-rust-dot-cli/SPEC.md` · its `## Log` E/G/P lines, never copied here
Gaps: P2 (built-ins `-v`/`-l`/`--prefix`/`shellenv`/update delegation + `dot -h` via docparser lib + rust/README.md CLI contract), P3 (dispatch core <context> <script>, picker, exec-vs-source), P4 (bin/dot shim + `dot completions` + fmt/clippy hardening), P5 (PR with `Closes #237`, CI green, roadmap row 02 → done); coherence review pending. Known CI observation from main (not this branch): macOS `Tests` job fails on pre-existing `tests/core/files.bats` `files::backup_move_if_path_exists` (`realpath -m` unsupported on macOS); ubuntu matrix 5/5 green; the new `cargo` job has no PR run yet.
Checks: `cargo test` (rust/) exit 0 · 59 passed (50 docparser + 9 resolve_tests) · `cargo fmt --check` exit 0 · `cargo clippy --all-targets -- -D warnings` exit 0 · `cargo build --locked --release` exit 0 · `./scripts/core/lint && ./scripts/core/static_analysis` exit 0 (`SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles`)
Review: pending
Blockers: none
