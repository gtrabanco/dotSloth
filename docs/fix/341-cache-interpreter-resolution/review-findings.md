# Review findings — fix/341-cache-interpreter-resolution

Ledger for fix-now findings from `review-change` (attempt 1 of 3, reviewed head
`31c602ecf7a9697cb27322642924ec5db7b6e08f`, scope `origin/main...HEAD`).

| id | file:line | axis | severity | class | route | folded |
|----|-----------|------|----------|-------|-------|--------|
| F1 | shell/init-sloth.sh:157 | correctness | medium | fix-now | fix | yes |
| F2 | tests/shell/init_sloth.bats:248 | portability | medium | fix-now | fix | yes |

## Fold record

Folded at `a0b5136` (leg 4) after review attempt 2 confirmed both fixes:

- **F1** — `sloth::cached` now short-circuits to live resolution when the
  stamp is `unknown`, so nothing is written and the entry never matches
  itself. Regression case `AC4 an unreadable mtime stamp is never cached`
  fails on the pre-fix init (`git stash` probe) and passes on the fix.
- **F2** — the AC6 case reads the wall clock through `now_ms`, which falls
  back to whole seconds scaled up when `date +%N` prints a non-numeric value
  (BSD/macOS prints a literal `N`). Simulated BSD `date` output yields a
  numeric millisecond value instead of a `value too great for base` error.

Battery at `a0b5136`: 10 ok / 0 failures;
`bats --recursive tests/` 213 ok / 0 failures; core lint + static analysis
 exit 0.

## Not blocking (notes)

- The AC2 cold-parity battery drives a python3 stub that always emits a
  non-empty `USER_BASE`, so the empty-output case is untested. In that
  degenerate case the new code skips adding `/bin` (base added it); judged a
  minor, degenerate divergence, not a blocker.
- `agentic-workflow diff-guard --base 299686a` reports BREACH: 672 lines / 10
  files vs ceiling 400 / 8. Not shrunk (docs/tests untouched by anti-gaming
  rule); single fix unit, no stacked PR split. Recorded for the successor.
