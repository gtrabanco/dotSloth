# Log — 341-cache-interpreter-resolution

## Leg 0 — bootstrap (conductor session, 2026-12-25)

- Owner invoked `unit-lane --from-issue 341` gated on the issue surviving the
  Rust roadmap change. Alive-check passed: `scripts/core/loader:61-64,113-116`
  still sources `shell/init-sloth.sh` for every interactive shell; Rust units
  01/02/13 migrated only CLI entrypoints (evidence in the SPEC's Why).
- `forge-read issue 341` (owner content, verdict allowed). Pre-spec written,
  claims verified, fix folder created from `_TEMPLATE` in the legacy unit-doc
  shape, triage block pasted verbatim, obligations O1–O8 added for the relay
  packet, `ac-hash` frozen at triage
  (`94408a400b8f307f34b5060f9201e8d3a0941e5079a4be0a918ad1b46ee16cb3`).
- phase-lint PASS (fingerprint 6559ac19c352855a384e7e5beaa52c7ec315f011079391583030a5134bb8263d).
- Gate at fa8d62f: core lint + static analysis exit 0 (SLOTH_PATH/DOTFILES_PATH
  env required — plain `./scripts/core/lint` without env fails on unbound var;
  `make lint` works).
- Owner answered the relay-seam question: **relay legs** (ask 3d927b2a,
  2026-12-25). Baton set Active per that answer; leg 1 seeds phase P1.
- Transport: resolved by `agentic_workflow_dispatch_relay` at dispatch (this
  log line is the dispatch-transport record placeholder — the dispatch receipt
  line is appended by each leg before its handoff).
- Next: leg 1 runs P1 (cache layer) under `/execute-phase`'s contract, commits,
  records evidence + progress in the unit doc, refreshes the baton, appends
  `## Leg 1`, dispatches leg 2 (P2) as its final operational action.

## Leg 1 — P1 cache layer (2026-12-25)

- Worktree relocated to `.worktrees/fix-341-cache-interpreter-resolution`
  (inside the repo root, gitignored): the planned sibling
  `../dotSloth-fix-341-cache-interpreter-resolution` is outside the agent write
  guard, which refuses every edit there. Branch `fix/341-cache-interpreter-resolution`
  opened from `97795e3`.
- Implemented `sloth::cached` + `sloth::mtime` + `sloth::python_user_base` in
  `shell/init-sloth.sh`:
  two-line cache records (mtime stamp + value) under
  `$XDG_CACHE_HOME/sloth` (fallback `~/.cache/sloth`, `chmod 700`; an
  unwritable dir disables caching instead of aborting startup) for
  `brew-prefix`, `gem-gempath` and `python-user-base`; the stamp is the
  producing binary's mtime (GNU `stat -c %Y` with BSD `stat -f %m` fallback,
  `unknown` if neither works — no cache hits, live resolution).
- `GEM_HOME` set and its `bin` already on `PATH` skips the whole gem block
  (issue #341's own wording); `USER_BASE` is resolved once and reused; helper
  vars and functions are unset at the trailing loader unset line.
- Decisions: cache layout stays one file per lookup (see `decisions.md` row
  from triage — no merge, no TTL); `sloth::cached` prints live output when the
  cache is disabled so the callers have a single code path; `GEM_HOME` gate
  closed on the issue's "and on PATH" wording (recorded in `decisions.md`).
- Commits: `279cc94` fix(shell) + `09501d0` docs(decisions); packet refresh is
  a separate chore on `main`.
- Checks at `279cc94`/`09501d0`: core lint 0, static_analysis 0, `bats --recursive
  tests/` 203 ok / 0 failures. Manual A/B harness (stub `brew`/`gem`/`python3`
  counting invocations, scratch HOME/XDG_CACHE_HOME) — cold: 3 spawns (brew,
  gem, python3), warm: 0 spawns, cold env dump byte-identical to `main`
  modulo the repo path, touching the stub `brew` re-resolves exactly one entry
  and rewrites its cache file, `HOMEBREW_PREFIX` preset skips the brew spawn,
  read-only cache dir falls back to live resolution with rc 0, `env -i`
  scratch shell sources to completion cold and warm.
- Not done in P1 (P2 scope): the bats battery
  `tests/shell/init_sloth.bats`, so no obligation row is `verified` yet; the
  timing receipt (AC6) still needs its loop.
- Next leg: P2 under the unit doc's Tasks P2 (bats battery AC1–AC6, AC8).

## Leg 2 — P2 bats battery (2026-12-25)

- Added `tests/shell/init_sloth.bats` (9 cases) driving the real
  `shell/init-sloth.sh` in a scratch tree (HOME, XDG_CACHE_HOME, dotfiles
  template, repo-shaped `SLOTH_PATH`) with counting `brew`/`gem`/`python3`
  stubs and a renderer holding the running bash: AC1 warm 0 spawns and
  cold==warm PATH, AC2 cold diff against the base `97795e3` init empty, AC3
  single python3 spawn, AC4 touch brew/gem each re-resolves exactly one entry
  and rewrites its cache file, AC5 GEM_HOME-on-PATH skips the gem block vs
  off-PATH still resolving, AC6 warm spawn count 0 + wall-time report, AC8
  scratch cold and warm completion.
- Harness lessons worth keeping: functions do not cross `env -i`, so probe
  snippets are pasted; `cp -R dir target` nests when the target exists — a
  nested `dotfiles_template` subdir makes the init file take its
  missing-paths fallback and reset PATH (first red run); `exports.sh` sets
  `GEM_HOME="$HOME/.gem"` unconditionally, so the AC5 fixture puts
  `$HOME/.gem/bin` on PATH rather than exporting its own GEM_HOME.
- Non-vacuous check (E4): the battery against the base `97795e3` init fails
  7 of 9 — AC1, AC3, AC4-brew, AC4-gem, AC5-skip, AC6, AC8; the two that pass
  are the ones whose behavior must hold on both sides (AC2 cold parity, AC5
  GEM_HOME-off-PATH still resolving).
- AC6 receipt (E5): 50 ms-per-spawn stubs, 5 runs — warm 248 ms total / 49 ms
  avg per sourced section vs pre-cache base 1301 ms / 260 ms avg, delta
  210 ms per shell (3 spawns removed plus the duplicate python3 call). The
  manual macOS `zsh -i -c exit` loop is not runnable here (Linux sandbox) —
  the SPEC keeps that manual row open (E6) while the automated layer passes.
- Obligations O1–O8 set `verified`; E1–E6 appended to the SPEC `### E lines`.
- Commit `858c336` test(shell) on the branch; packet refresh is a separate
  chore on `main`. Gate at `858c336`: lint 0, static_analysis 0, `bats
  --recursive tests/` 212 ok / 0 failures (203 existing + 9 new).
- Next leg: P3 (full gate re-run, push, PR with `Closes #341`, review receipt
  at the PR head, `runner relay check`) before `State: Complete`.
- Follow-up on the branch: `31c602e` (comment only) documents the AC6
  walk-clock bound — the 50 ms target is measured per sourced section in the
  receipt, the bats bound only catches a warm path that falls back to spawning
  interpreters. Verified AC1's cold==warm PATH comparison is real: 643-byte
  PATH on both runs, containing the resolved `prefix/bin` and `pybase/bin`
  entries. Checks re-run at `31c602e`: battery 9 ok, `bats --recursive tests/`
  212 ok, gate exit 0.

## Leg 3 — P3 push, PR #349, final review attempt 1 (2026-12-25)

- Slice: P3 operational finish (gate re-run, push, PR) plus the fresh-context
  final review that the leg-2 baton left pending (relay-runner: a fresh runner
  finding implementation complete with review pending performs the review).
- Gate at `31c602e`: lint 0, static_analysis 0, `bats --recursive tests/` 212
  ok, `bats tests/shell/init_sloth.bats` 9 ok; re-verified by this leg.
- Pushed `fix/341-cache-interpreter-resolution` to origin and opened PR #349
  against `main` with the AC1–AC8 table, evidence pointers, the AC6 manual
  caveat and `Closes #341` (body rendered and checked via `gh pr view`).
  `merge-tree` vs `origin/main` clean — no conflicts.
- Diff guard: `agentic-workflow diff-guard --base 299686a` → BREACH (672 lines
  / 10 files vs 400 / 8). Not shrunk (docs/tests untouched per anti-gaming);
  recorded as an open item (exception/owner decision), not a code blocker.
- Final review attempt 1 of 3 (fresh context; isolated axes run inline per
  `review-change` fallback): verdict **REVIEW-FAIL**, 2 fix-now findings
  persisted to branch `docs/fix/341-cache-interpreter-resolution/review-findings.md`
  and fail trace posted at `9f541df` (`review-change:fail`, cycle 1, findings 2):
  - **F1** `shell/init-sloth.sh:157` — `sloth::mtime` returns `unknown` when
    both `stat` forms fail, and `sloth::cached` writes/compares that stamp, so
    the cached entry never invalidates. Reproduced with a probe: cold
    `unknown` writes `unknown\nOLDVALUE`, warm `unknown` prints `OLDVALUE`.
    Contradicts the leg-1 decision ("`unknown` … no cache hits, live
    resolution") and weakens AC4.
  - **F2** `tests/shell/init_sloth.bats:248,252` — `date +%s%N` is GNU-only;
    BSD/macOS `date` prints literal `N`, so `_ms=$((...))` fails
    (`value too great for base`) and the AC6 case fails on the target platform;
    CI runs `make test` on `macos-latest` (`.github/workflows/ci.yml`).
- Note: `agentic-workflow ceremony review cite` is unusable in this repo
  (`docs/workflow/GATE_INVENTORY.md` absent); `relay obligations` passes only
  on the branch worktree (`--repo .worktrees/…`) — main's SPEC still holds the
  pre-P1 `planned` snapshot. `review-findings.md` is the legacy side carrier
  (the SPEC has no `## Findings` section).
- Branch commits: `9f541df` (ledger). Packet refreshed on main (this commit).
- Remaining: fold F1/F2, re-review attempt 2 of 3, pass receipt + `Review:`
  line, diff-guard exception, `State: Complete` (AC6 manual macOS row stays open
  in the SPEC E6).

## Leg 4 — fold F1/F2 + review attempt 2 of 3 (2026-12-25)

- Slice: fold the two fix-now findings from attempt 1, then run the fresh-context
  final re-review (attempt 2 of 3) at the corrected head.
- **F1 folded** (`shell/init-sloth.sh`): `sloth::cached` short-circuits to live
  resolution when the stamp is `unknown` (and when the cache dir is unusable),
  so no entry is written and none can match itself. New regression case
  `AC4 an unreadable mtime stamp is never cached` puts a failing `stat` on PATH;
  it fails on the pre-fix init (`[ ! -e …/cache/sloth/gem-gempath ]`) and passes
  after — the battery stays non-vacuous.
- **F2 folded** (`tests/shell/init_sloth.bats`): the AC6 timing reads the wall
  clock through `now_ms`, a portable millisecond helper that scales whole
  seconds up when `date +%N` prints a non-numeric value (BSD/macOS prints
  literal `N`). Simulated BSD output yields a numeric ms value instead of the
  `value too great for base` arithmetic error.
- Commits: `a0b5136` fix(shell,test) + `1deaf4c` docs(review-findings folded)
  + `71ea584` docs(SPEC E7 + progress). Pushed to origin.
- Checks at `a0b5136`/`71ea584`: `bats tests/shell/init_sloth.bats` 10 ok /
  0 failures; `bats --recursive tests/` 213 ok / 0 failures; core lint +
  static_analysis exit 0.
- Review attempt 2 of 3: **REVIEW-PASS** — receipt current at
  `71ea58412f2e700b4780259277926688cddd21dd` on PR #349
  (`review-receipt emit --pr 349 --head … --scope-base origin/main` →
  `{"current": true}`), `review-state` head recorded. Budget used 2 of 3.
- Remaining: diff-guard exception (BREACH 672 lines / 10 files vs 400 / 8 — a
  decision for the owner, not a code blocker) and the AC6 manual macOS row
  (E6). No code gap left; review gate satisfied for the current head.
- Next: leg 5 decides whether the diff-guard exception can be recorded and
  the packet set `State: Complete` (any branch commit voids the SHA-bound
  receipt — re-emit after committing), or whether the owner must answer the
  diff-guard question first.

## Leg 4 close-out (2026-12-25)

- Recorded the diff-guard breach as exception **G1** in the branch SPEC
  (`diff-guard --base 299686a` → 756 lines / 11 files vs 400 / 8; no honest
  split, no shrink — implementation is 78 lines, the rest is the mandated
  test layer and the unit doc/evidence carriers). Follows the feature-unit
  convention (G1/G2/G3 in 13-sloth-single-binary, G7/G9 in 02-rust-dot-cli).
- Committed `05968c8` docs(SPEC G1) and re-emitted the SHA-bound review
  receipt at that head — `review-receipt verify --pr 349` → current — then
  marked the baton `State: Complete` / `Phase: done`.
- `relay check` → PASS (`state: Complete`, `legs: 4 → 5`, `phase: done`,
  `dispatch: none`); `relay closeout` → PASS with
  `precondition: a current review-change receipt at the PR head` and
  `→ Next: /audit-pr https://github.com/gtrabanco/dotSloth/pull/349`.
- Finish line: AC1–AC8 automated layer green; AC6 manual macOS row (E6) stays
  open — the environment has no macOS shell. PR #349 remains OPEN and merge
  needs explicit human permission per repo rule.
