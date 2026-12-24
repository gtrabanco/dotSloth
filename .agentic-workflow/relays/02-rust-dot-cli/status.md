# Baton — 02-rust-dot-cli

State: Active
Legs: 5 → 6
Phase: done
Location: branch `feat/02-rust-dot-cli` @ ea950fe (pushed to origin) — PR #344
https://github.com/gtrabanco/dotSloth/pull/344 (base `main`, `Closes #237`)
Progress: Legs 1–4 delivered P1–P4 (crate scaffold + CI cargo job; built-ins +
docparser help renderer; dispatch core; shim + completions emitter). Leg 5 did
P5: PR #344 opened against `main` with `Closes #237`; roadmap row 02 →
`done · [#344]` in both `docs/ROADMAP.md` and `docs/features/ROADMAP.md`;
the CI cargo job failed on its first PR run because
`shim_tests::release_binary_exists_at_the_workspace_target` asserts the
release binary that the job built only *after* `cargo test` — fixed by
reordering the job (release build → workspace build → tests), d3e98b3; the
ubuntu slice of the second run (51525785700) is green including the new
`🦀 Rust (dot-cli workspace)` job, macOS jobs stay queued on hosted-runner
capacity (environment, unit-01 E22 pattern); P5 evidence committed (ea950fe).
Evidence: `docs/features/02-rust-dot-cli/SPEC.md` `## Log` E19–E22, G10–G11,
P6 (never copied here).
Obligations: O1–O6 all verified — O4 (AC6) on the ubuntu CI slice (E22),
O6 (AC8) on the branch gate at d3e98b3 (G11).
Gaps: coherence review pending — attempt 1 of 3, over the whole relay result
against the charter (P1–P5 all executed and evidenced, all ACs
command-verified). After an APPROVED review: close-out ladder — post the
`/review-change` receipt at the PR head, record `Review: receipt current at
<40-hex> · pr <url>`, `relay check` PASS, baton `State: Complete`.
Checks: `cargo test --locked` (rust/) exit 0 · 119 passed (docparser 50 +
dot-cli 69: 9 resolve_tests + 25 builtins_tests + 24 dispatch_tests + 11
shim_tests) · `cargo fmt --check` exit 0 · `cargo clippy --all-targets -- -D
warnings` exit 0 · `cargo build --locked --release` exit 0 · repo gate
`./scripts/core/lint` + `./scripts/core/static_analysis` exit 0
(SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles) · `unit-doc validate
02-rust-dot-cli` ok:true.
Review: pending — attempt 1 of 3 (not started); PR head ea950fe.
Blockers: none. Notes carried for the coherence review (unchanged from leg 4,
all still open questions for it):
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
lines, 4 ≤ 8 files); at P4 also a breach (G9: 586 > 400 lines, 9 > 8 files).
No shrink performed. Case for the coherence review.
(4) The `bin/dot` shim's legacy fallback `-h` path keeps today's `docopts`
requirement; the binary renders the `##?` block through docparser for
AC1/AC3. D1 intent, not a parity break.
(5) The legacy body is not duplicated: the shim prepends 17 lines to the
existing `bin/dot` and `exec`s the binary when found, byte-identical by
construction (fallback battery).
(6) The stray untracked `AUTO_MERGE` file in the worktree root was never
committed and is still untouched.
CI note: ubuntu green at ea950fe (run 51526968728); macOS jobs queued on
hosted-runner capacity across runs (environment, not code — unit-01 E22).
Known pre-existing CI failure on main (`tests/core/files.bats`
`files::backup_move_if_path_exists`, macOS) is not this branch's.
