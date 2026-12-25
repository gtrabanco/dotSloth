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

