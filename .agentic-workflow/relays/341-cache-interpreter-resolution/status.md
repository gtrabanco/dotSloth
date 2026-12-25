# Baton — 341-cache-interpreter-resolution

State: Complete
Legs: 4 → 5
Phase: done
Location: branch `fix/341-cache-interpreter-resolution` @ 05968c8 (base `97795e3`; worktree `.worktrees/fix-341-cache-interpreter-resolution`; main checkout at `860bf5c`) · PR #349 https://github.com/gtrabanco/dotSloth/pull/349 (base `main`, `Closes #341`, OPEN)
Progress: P1 done (`279cc94`, `09501d0`) — cache layer in `shell/init-sloth.sh`. P2 done (`858c336`, `31c602e`) — `tests/shell/init_sloth.bats`, 9 cases (AC1–AC6, AC8). P3 done — PR #349 open; review attempt 1 → REVIEW-FAIL (F1/F2), F1/F2 folded at `a0b5136` (regression case added), review attempt 2 of 3 → **REVIEW-PASS**, receipt current at `05968c82a358059aad938bcbc1daada09ed9f399` on PR #349 (budget 2 of 3 used); diff-guard breach recorded as exception G1 in the SPEC; obligations O1–O8 `verified` (branch SPEC).
Evidence: `docs/fix/341-cache-interpreter-resolution/SPEC.md` `## Evidence` (E1–E7, G1) · branch `review-findings.md` ledger (F1/F2 `folded: yes`)
Gaps: AC6 manual macOS `zsh -i -c exit` loop unrun here (Linux sandbox, no macOS) — the manual row stays open in the SPEC as E6; the automated layer (bats timing + stub-env receipt E5) is green. Diff-guard exception G1 is recorded, not shrunk (anti-gaming). Nothing else open.
Checks: at final head `05968c8` — `bats tests/shell/init_sloth.bats` 10 ok / 0 failures · `bats --recursive tests/` 213 ok / 0 failures · `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && …/scripts/core/static_analysis` exit 0 · `review-receipt verify --pr 349 --head 05968c8…` current.
Note: `bats` 1.14.0 at `~/.local/share/bats-core` (`~/.local/bin/bats`). Runner CLI: `bun ~/.bun/install/global/node_modules/@gtrabanco/agentic-workflow/bin/agentic-workflow.mjs <subcommand>`. Any branch commit voids the SHA-bound receipt (re-emit with `review-receipt emit --pr 349 --head <40-hex> --scope-base origin/main`). Merge requires explicit human permission per repo rule.
Review: receipt current at 05968c82a358059aad938bcbc1daada09ed9f399 · pr https://github.com/gtrabanco/dotSloth/pull/349
Blockers: none
