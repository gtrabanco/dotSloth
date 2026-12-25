# Baton — 14-gem-functional-tests

State: Active
Legs: 2 → 3
Phase: done
Location: branch `feat/14-gem-functional-tests` @ cef8c17 (base `b021803` = local main; worktree `../dotSloth-14-gem-functional-tests`)
Progress: P1 at 8fbc2c2 and P2 at cef8c17 both done — O1–O5 `verified`, Evidence AC1–AC6 recorded, G1 diff-guard breach re-measured at 504 lines / 8 files with the exception recorded (test-only unit, `gem.sh` byte-identical at `b021803`..HEAD). No phase remains.
Evidence: `docs/features/14-gem-functional-tests/SPEC.md` · its `## Evidence` table and `## Progress log`
Gaps: coherence review (attempt 1 of 3) has not run; the close-out ladder is untouched — branch not pushed, no PR opened, no `/review-change` receipt posted at a PR head. Evidence row AC4/AC6 cite the P1 suite counts (206 ok); the P2 run reproduced the same 206 ok.
Checks: at cef8c17 — `SLOTH_PATH=$PWD bats tests/package/gem.bats` 9 ok · `SLOTH_PATH=$PWD bats --recursive tests/` 206 ok / 0 not ok · `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && ./scripts/core/static_analysis` exit 0 · `phase-lint docs/features/14-gem-functional-tests/SPEC.md` PASS (fingerprint 5583c0c4… unchanged) · `unit-doc 14-gem-functional-tests validate` ok · `relay obligations` 5/5 verified PASS · `relay check` PASS (packet Active, legs 1 → 2) · `relevant-files --base b021803` PASS · `diff-guard --base b021803 --unit 14` BREACH 504/400 lines · 8/8 files → G1 recorded.
Review: none yet
Blockers: none
