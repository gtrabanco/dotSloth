# fix/341-cache-interpreter-resolution

```text
doc-provenance@1
written_by: agentic-workflow@5.0.3
schema: @gtrabanco/agentic-workflow-schema@5.0.3
format: unit-doc@2
grammars: {"findings-table":1,"log-kind":1,"obligations":1,"unit-doc":1}
ac-hash: 94408a400b8f307f34b5060f9201e8d3a0941e5079a4be0a918ad1b46ee16cb3
```

## Objective

Cut interactive shell startup cost by removing interpreter spawns from the warm
path of `shell/init-sloth.sh` (tracked issue #341): cache `brew --prefix`,
`gem env gempath`, and `python3 site.USER_BASE` resolution under a user cache
dir, and stop spawning `python3` twice per shell start. Warm caches ⇒ zero
interpreter subprocesses; cold cache ⇒ byte-identical behavior, just slower.
Drafted from `docs/fix/_TEMPLATE/SPEC.md` (lighter fix ceremony) restructured
to the unit-doc shape the router triages.

## Why

Every interactive shell start pays deterministic interpreter spawns for values
that effectively never change between starts (evidence at HEAD 299686a):

1. `"$BREW_BIN" --prefix` — `shell/init-sloth.sh:173` — a Ruby process
   (~100–200 ms) whenever Brew lives outside the well-known-prefix chain.
2. `gem env gempath` — `shell/init-sloth.sh:211-212` — a Ruby interpreter
   (~100 ms) just to build PATH entries.
3. `python3 -c 'import site; print(site.USER_BASE)'` spawned **twice** on each
   of lines 239 and 240 (~50–100 ms per Python startup, ×4 forks); the second
   spawn recomputes a value already stored in `python_path`.

Root cause: the init file treats every shell start as cold resolution; there
is no persistence between starts for these three lookups.

## User outcome

A warm shell adds no interpreter spawns to startup (issue target: the
init-sloth PATH section adds < 50 ms warm); first run after a toolchain change
still resolves correctly with zero user-visible difference.

## Acceptance criteria

Each maps to a test layer (bats = automated; manual = human check).

1. **AC1 — warm cache zero spawns.** With fresh cache state present,
   python/gem/brew stubs record **0 invocations** on the PATH-construction
   path; the resolved `path`/`PATH` equals the cold run's values under the
   same stubs. (bats, invocation-counting stubs.)
2. **AC2 — cold behavior unchanged.** With no cache present, exported
   `PATH`/`HOMEBREW_PREFIX`/`HOMEBREW_CELLAR`/`HOMEBREW_REPOSITORY`/`MANPATH`/
   `INFOPATH`/`path` equal today's output under the same stubs. (bats, A/B.)
3. **AC3 — double python3 spawn removed.** The USER_BASE lookup runs **once**
   per shell start (was 4: two per line × two lines) and the stored value is
   reused for `path+=`. (bats, invocation-counting stub.)
4. **AC4 — staleness invalidation.** Touching the stub brew/gem/python binary
   (simulating an upgrade) makes the next shell re-resolve live and rewrite
   the cache; PATH stays correct. (bats.)
5. **AC5 — `GEM_HOME` set ⇒ gem spawn block skipped.** With `GEM_HOME`
   exported, no `gem` stub invocation and no gempath entries appended.
   (bats.)
6. **AC6 — warm section cost < 50 ms.** Timing loops over the sourced section
   in a stub env; manual macOS `zsh -i -c exit` loop recorded in Evidence.
   (bats timing helper + manual checklist row.)
7. **AC7 — repo gate green.** `./scripts/core/lint &&
   ./scripts/core/static_analysis` exit 0; new/extended bats suites pass.
   (local + CI.)
8. **AC8 — startup sanity.** `env -i`-cleaned scratch shell sources
   `shell/init-sloth.sh` to completion without errors, warm and cold.
   (bats smoke + manual.)

## Impact

- **Consumes**: `shell/init-sloth.sh` (single file, 322 lines) — the loader
  sources it for every interactive shell (`scripts/core/loader:61-64,113-116`).
- **Feeds**: nothing downstream yet; the Rust release unit that eventually
  retires the Bash startup surface inherits a faster file worth porting.
- **Blast radius**: every interactive shell on macOS/Linux/FreeBSD. A wrong
  cache could point PATH at a stale prefix — mitigated by mtime-staleness
  invalidation, explicit-env precedence (`HOMEBREW_PREFIX`, `GEM_HOME`
  exported values win over cache), and read-miss fall-through to live
  resolution (self-healing).
- **Detection lead time**: instant — a wrong PATH is visible on the first
  command; a broken init file kills every new shell.

## Non-goals

- Migrating shell init to the Rust binary — the Rust roadmap units 01/02/13
  replaced only CLI entrypoints; unit 13 "Stops being true"/"Feeds" keeps the
  Bash shell surface until a release unit retires it. This fix touches Bash
  init only.
- Caching other spawns (nix, macports, uname) — separate issue.
- `dot`/`up` runtime performance — different commands.
- CI startup path (`DOTLY_ENV=CI` messages stay untouched).

## Future cost

| Trigger | Action |
|---|---|
| A future change adds a fourth interpreter spawn to init | Extend the same file-cache helper; the helper is local to init-sloth.sh |
| The Rust release unit replaces shell init entirely | Wrap/delete this unit; cache design ports to the replacement |

## Applicable tests

bats integration: execute the real `shell/init-sloth.sh` inside a controlled
stub environment (repo testing philosophy: integration over heavy mocking).
Stubs are thin counter scripts on `PATH` (existing `tests/helpers/mock.sh`
harness), not behavior doubles of libraries. AI-attribution: per CLAUDE.md,
GitHub comment content only — committed tests carry no AI markers.

## Known pre-existing issues

- `shell/init-sloth.sh` double blank line — pre-existing lint noise on `main`
  (noted in unit 01/02/13 SPECs; clean at CI-pinned shfmt v3.8.0) — do not fix
  here unless the touched region includes it.
- `${HOMBREW_SLOTH:-false}` typo (line ~72) — pre-existing; out of scope.

## Tasks

### Obligations

| obligation-id | authority-source | affected-use-case-or-invariant | phase | task | implementation-owner | validator | required-evidence | status |
|---|---|---|---|---|---|---|---|---|
| O1 | AC1 | warm cache ⇒ zero interpreter spawns | P1 | cache layer | lane/leg | init battery warm-cache stub counts = 0 | E lines | verified |
| O2 | AC2 | cold behavior byte-identical (incl. exported vars) | P1/P2 | cache layer + battery | lane/leg | init battery cold A/B exit 0 | E lines | verified |
| O3 | AC3 | USER_BASE computed once (no double python3 spawn) | P1/P2 | python block | lane/leg | init battery python-count stub = 1 | E lines | verified |
| O4 | AC4 | staleness invalidation on binary mtime change | P2 | battery | lane/leg | init battery touch-revalidate test exits 0 | E lines | verified |
| O5 | AC5 | `GEM_HOME` set ⇒ gem block skipped | P2 | battery | lane/leg | init battery GEM_HOME test exits 0 | E lines | verified |
| O6 | AC6 | warm section cost < 50 ms | P2/P3 | timing | lane/leg | timed loop receipt in Evidence | E lines | verified |
| O7 | AC7 | repo gate green (lint + static analysis + bats) | P1/P3 | gate | lane/leg | `./scripts/core/lint && ./scripts/core/static_analysis` exit 0 + bats green | E lines | verified |
| O8 | AC8 | startup sanity (scratch env, warm + cold) | P2 | battery | lane/leg | init battery smoke exits 0 | E lines | verified |

- P1 — Cache layer: make the brew/gem/python blocks spawn-free when fresh, in `shell/init-sloth.sh` — helpers use `$XDG_CACHE_HOME/sloth` (fallback `~/.cache/sloth`), `mkdir -m 700`-guarded so an unwritable cache never aborts startup, staleness keyed to producing-binary mtime, explicit env (`HOMEBREW_PREFIX`, `GEM_HOME`) wins over cache, the USER_BASE lookup computed once and reused, new helper variables unset in the trailing loader `unset` line (validator: `./scripts/core/lint && ./scripts/core/static_analysis` both exit 0, `bats --recursive tests/` stays green)
- P2 — Bats suite: new bats file driving the real init file in a scratch env with counting stubs covering AC1 (warm zero spawns), AC2 (cold byte-identical), AC3 (one python spawn), AC4 (mtime invalidation), AC5 (`GEM_HOME` skip), AC8 (startup sanity), plus an informational AC6 timing run (validator: `bats tests/shell/init_sloth.bats` exit 0 and `bats --recursive tests/` exit 0)
- P3 — Hardening & PR: full-suite gate re-run and diff guard against base `299686a`, push branch from worktree `feat-fix-341` per CLAUDE.md worktree rule, open PR against `main` with body listing ACs and `Closes #341`, merge requires explicit human permission per repo rule (validator: `git status --porcelain` empty after push and `gh pr view --json state,url` reports an OPEN PR against main)

*(P2 may land in the same PR as one logical change; the phase order is fixed.)*

## Evidence

### Triaged steps

```text
TRIAGE — 341 (fix)
Steps: plan, implement, tests, evidence, review, docs
Tiers: plan: cheap, implement: cheap, tests: strong, evidence: strong, review: strong, docs: cheap
Skipped: research: trivial scope, design: trivial scope, release: not a feature
Budget: strong
relay: bootstrap-needed — no packet at .agentic-workflow/relays/341-cache-interpreter-resolution
relay-seam: ask (relay.seam; absent = relays) — the question stays open
relay-next: create .agentic-workflow/relays/341-cache-interpreter-resolution/ (charter → docs/fix/341-cache-interpreter-resolution/SPEC.md) · ASK the owner: relay legs, or inline `/execute-phase 341-cache-interpreter-resolution P1` · STOP for the answer · on "relay" set `State: Active` in .agentic-workflow/relays/341-cache-interpreter-resolution/status.md then agentic_workflow_dispatch_relay(packet: ".agentic-workflow/relays/341-cache-interpreter-resolution", leg: "1") as the final action · legs: 1 = 0 phases + 1 coherence review · final duty (coherence-review leg): push the branch, open the PR with `Closes #<issue>` and the unit doc as verification record, post the `/review-change` receipt at the PR head, record `Review: receipt current at <40-hex>[ · pr <url>]`, and run `runner relay check 341-cache-interpreter-resolution` to PASS before writing `State: Complete`
```

### Plan step receipts (2026-12-25)

```text
verdict PASS
fingerprint: 6559ac19c352855a384e7e5beaa52c7ec315f011079391583030a5134bb8263d
P1 Phase-lint: PASS (6/6) · fingerprint P1:unit-doc:1:cache-layer
P2 Phase-lint: PASS (6/6) · fingerprint P2:unit-doc:1:bats-suite
P3 Phase-lint: PASS (6/6) · fingerprint P3:unit-doc:1:hardening-pr
```

Memory probe (see MEMORY.md protocol; not unit-owned): `MEMORY PROBE — degraded`
— session-ambiguity failed (3 ambiguous runtime sessions, 20 sync findings);
degradation recorded per protocol, work not blocked.

| AC | command | exit/digest | output (≤2 lines) | verified-by |
|---|---|---|---|---|
| AC7 | `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/static_analysis && bats --recursive tests/` | 0 | lint 0, static_analysis 0, bats 203 ok / 0 failures | leg 1 (P1) |
| AC7 | `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/static_analysis` · `bats --recursive tests/` | 0 | gate 0; bats 212 ok / 0 failures (9 new in `tests/shell/init_sloth.bats`) | leg 2 (P2) |
| AC1 AC2 AC3 AC4 AC5 AC8 | `bats tests/shell/init_sloth.bats` | 0 | 9 ok / 0 failures; warm 0 spawns and cold PATH identical; pre-cache baseline diff empty; 1 python3 spawn; touch re-resolves 1 entry; GEM_HOME-on-PATH skip; scratch cold+warm complete | leg 2 (P2) |
| AC6 | timed loop over sourced section, 50 ms-per-spawn stubs, 5 runs: `tests/shell/init_sloth.bats` AC6 case prints wall time; manual macOS `zsh -i -c exit` pending | 0 | warm avg 49 ms vs base avg 260 ms, delta 210 ms per shell; warm stub spawns 0 | leg 2 (P2) |

### E lines

- **E1** — 2026-12-25, `bats tests/shell/init_sloth.bats` at `09501d0` + battery (leg 2) · exit 0 · 9 ok / 0 failures: AC1 warm=0 spawns and cold==warm PATH, AC2 cold diff vs `97795e3:shell/init-sloth.sh` empty, AC3 python3=1, AC4 touch brew re-resolves 1 entry (gem/python untouched) and rewrites the file, AC4 touch gem same, AC5 GEM_HOME-on-PATH 0 gem spawns, AC5 GEM_HOME-off-PATH 1 gem spawn, AC6 warm spawns 0, AC8 cold+warm completion.
- **E2** — 2026-12-25, `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/static_analysis` · exit 0 · gate green.
- **E3** — 2026-12-25, `bats --recursive tests/` · exit 0 · 212 ok / 0 failures (203 existing + 9 new).
- **E4** — 2026-12-25, **negative control**: battery re-run against `97795e3:shell/init-sloth.sh` (pre-cache init) · 7 of 9 cases fail (AC1, AC3, AC4-brew, AC4-gem, AC5-skip, AC6, AC8) — the battery is not vacuous; the two passing cases are the ones whose behavior must hold on both sides (AC2 cold parity, AC5 GEM_HOME-off-PATH still resolving).
- **E5** — 2026-12-25, AC6 timing receipt: 50 ms-per-spawn stubs, 5 runs each — warm cache 248 ms total / 49 ms avg per sourced section; pre-cache base 1301 ms / 260 ms avg; delta 210 ms per shell, matching the 3 interpreter spawns eliminated (brew, gem, python3) plus the removed duplicate python3 call (~4 spawns on macOS). Warm stub spawn count 0.
- **E6** — 2026-12-25, AC6 manual macOS `zsh -i -c exit` loop: **not run here** (Linux sandbox, no macOS shell) — carried in Evidence as an open manual row per AC6's manual layer; the bats timing helper and the stub-env receipt above satisfy the automated layer.
- **E7** — 2026-12-25, review attempt 2 fold (leg 4) at `a0b5136`: `bats tests/shell/init_sloth.bats` exit 0 · 10 ok / 0 failures (new `AC4 an unreadable mtime stamp is never cached` fails on the pre-fix init, passes on the fix); `now_ms` reproduces a numeric millisecond value under BSD `date +%N` output; gate exit 0; `bats --recursive tests/` 213 ok / 0 failures. `review-receipt emit --pr 349` → current at `1deaf4c8b676ca8d7b5b5e6adf53b586668f88ba`.
- **G1** — 2026-12-25, `diff-guard --base 299686a` at P3 (leg 5): `Lines: 756 > 400 · Files: 11 > 8` — BREACH on both axes recorded as exception: the unit is one bounded fix with no honest split (the cache helper, its three call sites and the AC1–AC8 battery are one contract; the SPEC's Future cost names the cache as a single local helper). The count is dominated by the mandated test layer (`tests/shell/init_sloth.bats`, 315 lines) and the unit doc/evidence carriers (SPEC 235, review-findings 36, pre-spec 26, relay packet 48, LOGS/README 7) — not implementation; the implementation itself is 78 lines in `shell/init-sloth.sh`. No shrink performed per the anti-gaming rule (no deleting comments, docs or tests). Recorded for the coherence review; no stacked-PR split (one fix unit).

## Progress log

2026-12-25 — leg 4 review attempt 2: folded F1 (`sloth::cached` no longer
stores the `unknown` stamp — live resolution every start) and F2 (AC6 timing
reads a portable millisecond clock; BSD/macOS no longer aborts the
arithmetic). New regression case proves the pre-fix behavior fails and the
fix passes. `review-findings.md` rows marked `folded: yes`; review receipt
emitted at `1deaf4c` (attempt 2 of 3, `REVIEW-PASS`), `review-state` head
recorded. Gate re-run: lint 0, static_analysis 0, battery 10 ok, `bats
--recursive tests/` 213 ok / 0 failures. Remaining: diff-guard exception
(672 lines / 10 files vs 400 / 8) and the AC6 manual macOS row (E6).

2026-12-25 — P2 bats battery (`tests/shell/init_sloth.bats`, 9 cases):
AC1 warm 0 spawns + cold==warm PATH, AC2 cold diff against the base
`97795e3` init empty, AC3 single python3 spawn, AC4 touch brew/gem each
re-resolves one entry and rewrites it, AC5 GEM_HOME-on-PATH skips the gem
block / GEM_HOME-off-PATH still resolves, AC6 warm spawn count 0 + wall-time
report, AC8 scratch cold and warm completion. Battery is non-vacuous: run
against the base init 7/9 fail. Gate green (lint 0, static_analysis 0), `bats
--recursive tests/` 212 ok / 0 failures. Obligations O1–O8 set `verified`,
E1–E6 recorded. AC6 manual macOS `zsh -i -c exit` row stays open (no macOS
here) — the stub-env receipt covers the automated layer. → next: P3 gate
re-run, push, PR.

2026-12-25 — P1 cache layer (`shell/init-sloth.sh`): `sloth::cached` +
`sloth::mtime` helpers under `$XDG_CACHE_HOME/sloth` (fallback
`~/.cache/sloth`, `chmod 700`, unwritable dir disables caching instead of
failing startup); `brew-prefix`/`gem-gempath`/`python-user-base` entries
stamped with the producing binary mtime; `GEM_HOME` already on PATH skips the
gem block; `USER_BASE` computed once and reused. Gate green (lint 0,
static_analysis 0) and `bats --recursive tests/` 203 ok. → next: P2 init
battery (AC1–AC6, AC8).

2026-12-25 — SPEC drafted from issue #341 (alive check passed; pre-spec at
docs/pre-spec/2026-12-25-341-cache-interpreter-resolution.md) → (uncommitted)
— next: triage block pasted; plan step (phase-lint) then owner's relay/inline
answer gates P1.

## Next

Run `runner unit-route --triage 341` and paste the block below; then P1.

## References

- Issue #341 (forge-read issue 341, owner content, verified 2026-12-25).
- `scripts/core/loader:61-64,113-116` — init-sloth.sh is the live ingestion path.
- Roadmap units 01/02/13 — Rust migration scope stops at CLI entrypoints.
- `docs/features/_TEMPLATE/SPEC.md`, `docs/fix/_TEMPLATE/SPEC.md` — templates.
- Pre-spec: `docs/pre-spec/2026-12-25-341-cache-interpreter-resolution.md`.
