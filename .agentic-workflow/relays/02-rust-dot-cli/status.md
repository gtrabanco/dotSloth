# Baton — 02-rust-dot-cli

State: Active
Legs: 3 → 4
Phase: P4
Location: branch `feat/02-rust-dot-cli` @ 7f08d3e
Progress: Leg 1 (P1) done: crate scaffold, SLOTH_PATH resolution, CI cargo job
(1ec77c6). Leg 2 (P2) done: `builtins.rs` — `classify`, `current_version`,
`latest_version`, `render_help` (docparser-validated `##?` block →
`docs::parse_docopt` text, plain off-TTY / green backticks on TTY), `run`/
`emit`/`Outcome` + `Operator`/`ProcessOperator`/`Env`; `main.rs` wired to the
delegation execs; `rust/README.md` carries the dot-cli CLI contract (be5b2da).
Leg 3 (P3) done: `dispatch.rs` — `resolve_script` (executable-bit `-x` gate,
core overwrites the dotfiles pick — bug-for-bug `bin/dot:155-157`),
`decide_exec_mode`/`is_legacy_exec` (the constant-string `bin/dot:181-187`
grep set via Rust string ops), `should_run_docopt_match` (the `IGNORE_DOCOPT`
OR-semantics bug reproduced as-is, A4), `parse_version`, `render_script_help`
(script `-h` through docparser, byte-identical to `docs::parse_docopt`),
`list_scripts_path`/`list_context_scripts`, `fzf_available`/`run_picker`
(no-fzf → exit 1 picker semantics), `run`/`execute`/`source` (`bash -c` source
bridge, `source` returns child's exit code); `main.rs` wired to the dispatch
outcomes; 24-test `dispatch_tests` battery (red 101 → green) → 7f08d3e.
Evidence: E13–E15, G6–G7, P4 in the unit doc `## Log` (never copied here).
Gaps: P4 (`bin/dot` shim A3 3-level lookup, `dot completions --shell`,
fmt+clippy hardening, AC5/AC9 batteries), P5 (PR `Closes #237`, CI green,
roadmap row 02 → done); coherence review pending (attempt 1 of 3).
Checks: `cargo test` (rust/) exit 0 · 108 passed (docparser 50 + dot-cli 58:
9 resolve_tests + 25 builtins_tests + 24 dispatch_tests) · `cargo fmt --check`
exit 0 · `cargo clippy --all-targets -- -D warnings` exit 0 · `cargo build
--locked --release` exit 0 → target/release/dot-cli 440808 bytes · repo gate
`./scripts/core/lint` + `./scripts/core/static_analysis` exit 0
(SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles).
Review: pending
Blockers: none. Notes for the coherence review / successor:
(1) `dispatch::run_picker` returns `PickerUnavailable { exit_code: 1 }` for
both "fzf absent" and "fzf present" — the interactive fzf TUI is delegated to
the install's `bin/dot` per D2 and is not re-implemented in Rust; the P3
battery pins the guard semantics (AC4) and the CLI end-to-end path is
exercisable only without fzf, which is the AC4-covered case. Confirm this
boundary at review.
(2) The design vector says "dotfiles-first-then-core"; the Bash `bin/dot`'s
`script_exist "${SLOTH_PATH}"` line runs unconditionally after the dotfiles
check and overwrites the pick, so the port keeps core-wins-when-both-exist
(verified against the Bash oracle). Flagged for the coherence review.
(3) diff-guard at P3 is a line breach recorded as exception (G7: 1123 > 400
lines, 4 ≤ 8 files — tests-first battery + implementation).
Known CI observation from main (not this branch): macOS `Tests` job fails on
pre-existing `tests/core/files.bats` `files::backup_move_if_path_exists`;
the new cargo job has no PR run yet (AC6 verified at P5).
