# Baton — 14-gem-functional-tests

State: Active
Legs: 1 → 2
Phase: P2
Location: branch `feat/14-gem-functional-tests` @ 8fbc2c2 (base `b021803` = local main; worktree `../dotSloth-14-gem-functional-tests`)
Progress: P1 done at 8fbc2c2 — tests 5-6 in `tests/package/gem.bats` rewritten as mock_command-driven functional tests of `gem::update_apps` (9 tests; exit 1 empty / exit 0 empty / exit 0 populated + #265 false-positive and stderr-discard regressions; `gem.sh` untouched; grep bodies removed). Obligations O1–O4 `verified`; O5 (gate, P2) still `planned`; Evidence rows AC1–AC6 recorded, G1 diff-guard exception recorded (466 lines > 400 · 10 files > 8 — dominated by unit doc/evidence/test layer, no production code); unit-doc `validate` ok; phase-lint PASS fingerprint unchanged (5583c0c4…).
Gaps: P2 not started — run the verification gate + full suite, phase-lint the unit doc, flip O5 → `verified`, refresh Evidence/Progress, `runner diff-guard --base b021803 --unit 14` (exception G1 already recorded). Review attempt 1 of 3 (coherence review) pending after P2; PR + close-out ladder after review.
Checks: at 8fbc2c2 — `bats tests/package/gem.bats` 9 ok · `bats --recursive tests/` 206 ok · `./scripts/core/lint && ./scripts/core/static_analysis` exit 0 · `runner phase-lint docs/features/14-gem-functional-tests/SPEC.md` PASS (fingerprint unchanged) · `unit-doc 14-gem-functional-tests validate` ok · mutation probes: restoring `2>&1` fails test 9, removing exit-code check fails tests 5/8.
Review: none yet
Blockers: none
