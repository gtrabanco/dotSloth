# Baton — 02-rust-dot-cli

State: Active
Legs: 4 → 5
Phase: P5
Location: branch `feat/02-rust-dot-cli` @ d317a16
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
Leg 4 (P4) done: `bin/dot` three-level A3 exec shim — `$SLOTH_PATH/rust/target/
release/dot-cli` → `dot-cli` on PATH → the legacy inline body (the pre-P4
`bin/dot` file itself, unchanged), `DOT_DOT_CLI_LEGACY=true` escape hatch;
`completions.rs` — `dot completions --shell bash|zsh|fish|powershell|elvish`
via `clap_complete` 4.6.12 over a clap `Command` definition of the dot
surface, missing/unknown `--shell` → clap misuse exit 2; `main.rs` dispatches
`completions` before `builtins::classify`; `rust/README.md` carries the
completions + shim contract; 11-test `shim_tests` battery (red → green) →
f19d9bf.
Evidence: E13–E18, G6–G9, P4/P5 in the unit doc `## Log` (never copied here).
Obligations: O1–O3, O5 verified (E11/E14/E18); O4 (CI run on PR) and O6 (repo
gate at PR) stay planned until the P5 PR leg.
Gaps: P5 (PR `Closes #237` against `main`, CI green incl. the new cargo job,
`Review: receipt current at <40-hex>` after `/review-change`, roadmap row 02 →
done); coherence review pending (attempt 1 of 3).
Checks: `cargo test` (rust/) exit 0 · 119 passed (docparser 50 + dot-cli 69:
9 resolve_tests + 25 builtins_tests + 24 dispatch_tests + 11 shim_tests) ·
`cargo fmt --check` exit 0 · `cargo clippy --all-targets -- -D warnings` exit
0 · `cargo build --locked --release` exit 0 → target/release/dot-cli · repo
gate `./scripts/core/lint` + `./scripts/core/static_analysis` exit 0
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
lines, 4 ≤ 8 files — tests-first battery + implementation); at P4 also a
breach (G9: 586 > 400 lines, 9 > 8 files — shim + completions emitter + the
11-test battery, plus the `clap_complete` workspace pin). No shrink performed.
(4) The `bin/dot` shim's legacy fallback `-h` path keeps today's `docopts`
requirement (docopts is not installed here, so the fallback answers the
docopts-missing error); the binary renders the `##?` block through docparser
for AC1/AC3. That asymmetry is the D1 intent (only the binary's own path
stops shelling to docopts), not a parity break.
(5) The legacy body is not duplicated: the shim prepends 17 lines to the
existing `bin/dot` and `exec`s the binary when found, so the legacy path is
byte-identical by construction (verified by the fallback battery comparing the
pre-P4 script against the new file under `DOT_DOT_CLI_LEGACY=true`).
(6) A stray untracked `AUTO_MERGE` file sits in the worktree root (a Git
merge-ort artifact, not ours; left untouched, not committed).
Known CI observation from main (not this branch): macOS `Tests` job fails on
pre-existing `tests/core/files.bats` `files::backup_move_if_path_exists`;
the new cargo job has no PR run yet (AC6 verified at P5).
