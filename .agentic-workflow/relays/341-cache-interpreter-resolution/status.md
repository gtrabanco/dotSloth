# Baton — 341-cache-interpreter-resolution

State: Active
Legs: 4 → 5
Phase: P3
Location: branch `fix/341-cache-interpreter-resolution` @ 71ea584 (base `97795e3`; worktree `.worktrees/fix-341-cache-interpreter-resolution`) · PR #349 https://github.com/gtrabanco/dotSloth/pull/349 (base `main`, `Closes #341`, OPEN)
Progress: P1 done (`279cc94`, `09501d0`) — cache layer. P2 done (`858c336`, `31c602e`) — `tests/shell/init_sloth.bats`, 9 cases (AC1–AC6, AC8). P3 nearly done: PR #349 open; review attempt 1 → REVIEW-FAIL (F1/F2), attempt 2 of 3 → **REVIEW-PASS**, receipt current at `71ea58412f2e700b4780259277926688cddd21dd` on PR #349, `review-state` head recorded. F1/F2 folded at `a0b5136` with a new regression case; `folded: yes` in `review-findings.md`.
Evidence: `docs/fix/341-cache-interpreter-resolution/SPEC.md` `## Evidence` (E1–E7) · branch `review-findings.md` ledger
Gaps: (1) diff-guard exception — `agentic-workflow diff-guard --base 299686a` = BREACH (672 lines / 10 files vs ceiling 400 / 8; single fix unit, no stacked-PR split, not shrunk per anti-gaming) — needs an owner decision or a recorded exception; (2) AC6 manual macOS `zsh -i -c exit` loop unrun here (Linux sandbox, no macOS) — manual row stays open in the SPEC (E6). Nothing else is open: all findings folded, review passed with budget 2 of 3 used.
Checks: leg 4 re-ran at `a0b5136`/`71ea584` — `bats tests/shell/init_sloth.bats` 10 ok / 0 failures · `bats --recursive tests/` 213 ok / 0 failures · `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/static_analysis` exit 0. New regression case `AC4 an unreadable mtime stamp is never cached` fails on pre-fix init, passes on the fix. Battery non-vacuous (E4). AC6 timing receipt 49 ms avg warm vs 260 ms base (E5).
Note: `bats` 1.14.0 lives at `~/.local/share/bats-core` (`~/.local/bin/bats`). `agentic-workflow` runner CLI: `bun ~/.bun/install/global/node_modules/@gtrabanco/agentic-workflow/bin/agentic-workflow.mjs <subcommand>`. Any new commit on the branch voids the SHA-bound review receipt — re-emit with `review-receipt emit --pr 349 --head <40-hex> --scope-base origin/main …` after committing.
Review: receipt current at 71ea58412f2e700b4780259277926688cddd21dd · pr https://github.com/gtrabanco/dotSloth/pull/349 (attempt 2 of 3, REVIEW-PASS; budget 2 of 3 used)
Blockers: none
