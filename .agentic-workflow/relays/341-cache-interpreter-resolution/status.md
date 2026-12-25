# Baton — 341-cache-interpreter-resolution

State: Active
Legs: 2 → 3
Phase: P3
Location: branch `fix/341-cache-interpreter-resolution` @ 31c602e (base `97795e3`; worktree `.worktrees/fix-341-cache-interpreter-resolution`, inside the repo root because the agent write guard only permits paths under it — the planned sibling `../dotSloth-…` was refused)
Progress: P1 done (`279cc94`, `09501d0`) — cache layer in `shell/init-sloth.sh`. P2 done (`858c336`, comment-only follow-up `31c602e`) — `tests/shell/init_sloth.bats`, 9 cases: AC1 warm 0 spawns and cold==warm PATH, AC2 cold diff vs `97795e3` init empty, AC3 single python3 spawn, AC4 touch brew/gem each re-resolves one entry and rewrites its file, AC5 GEM_HOME-on-PATH skips the gem block / off-PATH still resolves, AC6 warm spawn count 0 + wall-time report, AC8 scratch cold+warm completion. Obligations O1–O8 `verified`; E1–E6 in the SPEC `### E lines`. Battery is non-vacuous: against the base init 7/9 fail (E4).
Evidence: `docs/fix/341-cache-interpreter-resolution/SPEC.md` · its `## Evidence` rows, never copied here
Gaps: P3 full-suite gate re-run + diff guard vs base `299686a`, push branch, open PR against `main` with body listing ACs and `Closes #341` (merge needs explicit human permission — never merge without it), post the `/review-change` receipt at the PR head, record `Review: receipt current at <40-hex>[ · pr <url>]`, then `runner relay check 341-cache-interpreter-resolution` to PASS before `State: Complete`. AC6's manual macOS `zsh -i -c exit` loop is still unrun here (Linux sandbox, no macOS): the stub-env receipt covers the automated layer, the manual row stays open in the SPEC (E6).
Checks: `bats tests/shell/init_sloth.bats` 9 ok / 0 failures · `bats --recursive tests/` 212 ok / 0 failures · `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/static_analysis` exit 0 (all verified at `31c602e`)
Note: `bats` is not in the base environment — installed 1.14.0 to `~/.local/share/bats-core` (`~/.local/bin/bats`, outside the repo). The battery copies `shell/` and `dotfiles_template/.` into a scratch root per case (the template copy is needed — a nested `dotfiles_template` subdir makes init-sloth.sh take its missing-paths fallback and reset PATH). AC6 timing receipt: 50 ms-per-spawn stubs, warm 49 ms avg vs base 260 ms avg, delta 210 ms per shell.
Review: pending
Blockers: none
