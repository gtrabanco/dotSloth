# Review findings — fix/341-cache-interpreter-resolution

Ledger for fix-now findings from `review-change` (attempt 1 of 3, reviewed head
`31c602ecf7a9697cb27322642924ec5db7b6e08f`, scope `origin/main...HEAD`).

| id | file:line | axis | severity | class | route | folded |
|----|-----------|------|----------|-------|-------|--------|
| F1 | shell/init-sloth.sh:157 | correctness | medium | fix-now | fix | no |
| F2 | tests/shell/init_sloth.bats:248 | portability | medium | fix-now | fix | no |

## Details

### F1 — `unknown` mtime stamp is cached and never invalidates

`sloth::mtime` (`shell/init-sloth.sh:157`) returns the literal `unknown` when
both `stat` forms fail. `sloth::cached` (`shell/init-sloth.sh:169`) then writes
that `unknown` stamp together with the resolved value and, on the next shell,
compares the stamp to itself and returns the stale value without re-resolving
(probe: cold `unknown` writes `unknown\nOLDVALUE`; warm `unknown` prints
`OLDVALUE`). This contradicts the documented design intent recorded at leg 1
("`unknown` if neither works — no cache hits, live resolution") and weakens
AC4 staleness invalidation in the one path the design names as its fallback.

### F2 — `date +%s%N` is GNU-only; AC6 arithmetic fails on macOS/BSD

`tests/shell/init_sloth.bats:248,252` uses `date +%s%N`. BSD/macOS `date`
does not support `%N` and prints a literal `N` (`1735170000N`), so the
arithmetic `_ms=$(((_t1 - _t0) / 1000000))` fails with `value too great for
base` — AC6 fails on the target platform. CI runs `make test` (bats) on
`macos-latest` and `ubuntu-latest` (`.github/workflows/ci.yml`).

## Not blocking (notes)

- The AC2 cold-parity battery drives a python3 stub that always emits a
  non-empty `USER_BASE`, so the empty-output case is untested. In that
  degenerate case the new code skips adding `/bin` (base added it); judged a
  minor, degenerate divergence, not a blocker.
- `agentic-workflow diff-guard --base 299686a` reports BREACH: 672 lines / 10
  files vs ceiling 400 / 8. Not shrunk (docs/tests untouched by anti-gaming
  rule); single fix unit, no stacked PR split. Recorded for the successor.
