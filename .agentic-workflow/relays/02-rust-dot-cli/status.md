# Baton — 02-rust-dot-cli

State: Active
Legs: 2 → 3
Phase: P3
Location: branch `feat/02-rust-dot-cli` @ be5b2da
Progress: Leg 1 (P1) done: crate scaffold, SLOTH_PATH resolution, CI cargo job
(1ec77c6). Leg 2 (P2) done: `rust/crates/dot-cli/src/builtins.rs` — `classify`
argv gates (the `args::total_is 1` shape), `current_version` (git describe /
brew branch), `latest_version` (ls-remote + version-order max / brew branch),
`render_help` (docparser-validated `##?` block → `docs::parse_docopt` text:
`\$`/`` \` `` un-escape, `$0` → script name, green backtick spans on TTY only,
plain text off-TTY), `run`/`emit`/`Outcome` + `Operator`/`ProcessOperator`/
`Env`; `main.rs` wired (delegation execs `${SLOTH_PATH}/bin/dot` with the
Bash argv); 25-test `builtins_tests` battery (red exit 101 → green); O1
verified; `rust/README.md` carries the dot-cli CLI contract (built-in table,
`only` gate, resolution/error shape, library use, D2 boundaries) → be5b2da.
Evidence: E9–E12, G4–G5, P3 in the unit doc `## Log` (never copied here).
Gaps: P3 (dispatch core `<context> <script>` resolution dotfiles-first, picker
+fzf guard, exec-vs-source grep set, argv forwarding, missing-script error),
P4 (`bin/dot` shim A3 3-level lookup, `dot completions --shell`, fmt+clippy
hardening, AC5/AC9 batteries), P5 (PR `Closes #237`, CI green, roadmap row 02
→ done); coherence review pending (attempt 1 of 3).
Checks: `cargo test` (rust/) exit 0 · 84 passed (50 docparser + 34 dot-cli:
9 resolve_tests + 25 builtins_tests) · `cargo fmt --check` exit 0 ·
`cargo clippy --all-targets -- -D warnings` exit 0 · `cargo build --locked
--release` exit 0 → target/release/dot-cli 417576 bytes · repo gate
`./scripts/core/lint` + `./scripts/core/static_analysis` exit 0
(SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles).
Review: pending
Blockers: none. Note for the coherence review: diff-guard at P2 is a line
breach recorded as exception (G5: 1156 > 400 lines, 6 ≤ 8 files — P2's
tests-first validator content is the battery + its implementation; no shrink).
Known CI observation from main (not this branch): macOS `Tests` job fails on
pre-existing `tests/core/files.bats` `files::backup_move_if_path_exists`;
the new cargo job has no PR run yet (AC6 verified at P5).
