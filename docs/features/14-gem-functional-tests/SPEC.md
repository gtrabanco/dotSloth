# 14 — gem-functional-tests

> Unit specification. Drafted from `docs/features/_TEMPLATE/SPEC.md` restructured
> to the unit-doc shape the router triages (legacy-shape precedent:
> `docs/fix/341-cache-interpreter-resolution/SPEC.md`). Source request:
> `unit-lane --from-issue #273`.

```text
doc-provenance@1
written_by: agentic-workflow@5.0.3
schema: @gtrabanco/agentic-workflow-schema@5.0.3
format: unit-doc@2
grammars: {"findings-table":1,"log-kind":1,"obligations":1,"unit-doc":1}
ac-hash: PENDING_STAMP
```

## Objective

Convert the two grep-based regression tests (tests 5-6 in
`tests/package/gem.bats`) into true functional tests of `gem::update_apps`
using the merged mock harness (feature 09, PR #303): stub `gem` with the three
exit-code/stdout scenarios the issue names, assert on the function's return
code and output instead of on source-file string presence, and keep the
#265 false-positive regression covered.

## Why

PR #270 (fix/265-gem-update-false-positive) added two bats tests that verify
implementation details by grepping `gem.sh` for specific strings
(`gem_outdated_exit`, `gem outdated 2> /dev/null`). They are fragile — any
rename or reformat of the source breaks them even when the #265 fix still
works — and they assert nothing about behavior. Issue #273 postponed the
upgrade until a mock/stub harness for external commands existed; that harness
is now merged (feature 09 mock-harness, PR #303 — the issue's own reopen
trigger). The grep guards replaced behavior assertions during the interim;
commands must now be judged by behavior.

## User outcome

The maintainer runs `bats tests/package/gem.bats` and gets behavioral proof:
`gem::update_apps` returns 1 with an error message when `gem outdated` fails,
reports "Already up-to-date" when it succeeds empty, parses and updates when
it returns packages, and never parses stderr or failure stdout as package
names. A future `dot up` regression of the #265 false positive is caught by a
test that fails for the right reason.

## Acceptance criteria

Induced from issue #273 § Acceptance criteria (owner-authored, ask-don't-infer
satisfied) plus the differential contract the grep guards were standing in for
(fix/265 SPEC ACs — held-constant behavior). Each maps to a test layer.

1. **AC1 — functional call replaces grep (issue AC 1+3).** Tests 5-6 in
   `tests/package/gem.bats` are rewritten as functional tests that source
   `gem.sh` and call `gem::update_apps`, asserting on return code and output;
   no assertion on `gem.sh` source-file string presence remains. (bats.)
2. **AC2 — gem stub (issue AC 2).** A stub for the `gem` command proven via
   the existing harness (`mock_command` PATH stubs in `tests/helpers/mocks/`,
   removed by `clear_mocks` in teardown) simulates: exit 1 + empty stdout
   (#265 failure), exit 0 + empty stdout (up-to-date), exit 0 + populated
   stdout (has updates). (bats.)
3. **AC3 — scenario assertions (issue AC 3).** Each scenario asserts on
   `gem::update_apps`'s return code and/or output: (a) exit 1 ⇒ return 1 with
   an error message naming the exit code, never "Already up-to-date"; (b) exit
   0 empty ⇒ return 0 + "Already up-to-date"; (c) exit 0 + `rails (7.1.0 <
   7.2.1)` ⇒ return 0 + `♦️ rails` / `└ 7.1.0 -> 7.2.1` and a `gem update
   rails` call. (bats.)
4. **AC4 — conversion, not duplication (issue AC 4).** The grep-based bodies
   are removed in the same change (tests 5-6 count stays 6 in the file):
   `bats --recursive tests/` green before and after. (bats.)
5. **AC5 — regression contract kept (fix/265 held-constant).** The
   false-positive pair is functionally covered: non-zero exit with non-empty
   stdout (error text) is never parsed as packages, and stderr lines are
   never parsed as package names. (bats.)
6. **AC6 — gate green.** `./scripts/core/lint &&
   ./scripts/core/static_analysis` exit 0 with the rewritten file; full bats
   suite green. (local + CI.)

## Impact

- **Consumes**: `tests/helpers/mock.sh` harness (`mock_command`,
  `clear_mocks`) — no harness modification required (verified live).
- **Touches**: `tests/package/gem.bats` only (one file). Production code
  (`scripts/package/src/package_managers/gem.sh`) untouched.
- **Blast radius**: negligible — test-only; worst case a flaky or wrongly
  asserting test fails CI and is reverted with its own diff.
- **Detection lead time**: the suite itself is the detector; it runs on every
  CI run against `main`.

## Non-goals

- No mock-harness changes — existing `mock_command`/`mock_command_script`/
  `clear_mocks` cover all named scenarios (issue AC 2 is satisfied by the
  existing harness; a "provided" harness already exists).
- No production-code edits, no golfing `gem.sh` to make tests easier.
- No new tests for other package managers (brew/npm/dnf) — separate concern.
- No added grep assertions as a safety belt — conversion, not duplication
  (issue AC 4 explicit).

## Future cost

| Trigger | Action |
|---|---|
| A package manager fix repeats the grep-guard pattern | This unit is the precedent: functional tests + `mock_command` stubs; open a sibling unit |
| The harness gains per-invocation call recording | Extend the `gem update` call assertion (AC3c) from output-mock to recorder; one test |

## Applicable tests

bats unit/integration in `tests/package/gem.bats` (the file itself is the
deliverable): source `gem.sh` in a scratch env, stub `gem` via
`mock_command`, call `gem::update_apps` under bats `run`, assert on
`$status`/`$output`. Repo testing philosophy: integration over heavy mocking
— the stub emulates the external command boundary, everything real (bash
parsing, awk/sed field extraction, output functions) runs for real.

## Known pre-existing issues

- `tests/package/gem.bats` header comment says "Covers the fix for #265" —
  stays true after conversion; updated wording only inside the rewritten
  section.
- `scripts/package/src/package_managers/gem.sh` `gem::self_update` sudo block
  is pre-existing and untouched by this unit — out of scope.
- Pre-existing issue #334 (shellcheck inline-disable) is unrelated — no
  shellcheck disables are added here.

## Tasks

### Obligations

| obligation-id | authority-source | affected-use-case-or-invariant | phase | task | implementation-owner | validator | required-evidence | status |
|---|---|---|---|---|---|---|---|---|
| O1 | AC2 | gem stub binds to the harness boundary | P1 | stub layer | lane | `mock_command` gem stubs record the three named scenarios | E lines | verified |
| O2 | AC1/AC3 | functional `gem::update_apps` assertions replace grep | P1 | rewrite tests 5-6 | lane | `bats -f "gem::update_apps" tests/package/gem.bats` exit 0 | E lines | verified |
| O3 | AC4 | no duplication; suite count and green before/after | P1 | conversion | lane | `bats --recursive tests/` exit 0 (213+ ok) | E lines | verified |
| O4 | AC5 | #265 false-positive + stderr scenarios functionally covered | P1 | regression pair | lane | dedicated regression tests exit 0 | E lines | verified |
| O5 | AC6 | repo gate green with the rewritten file | P2 | gate | lane | `./scripts/core/lint && ./scripts/core/static_analysis` exit 0 | E lines | verified |

- P1 — Functional rewrite of tests 5-6 in `tests/package/gem.bats`: source `gem.sh` + core libs in the test env, stub `gem` via `mock_command` (exit 1 empty; exit 0 empty; exit 0 populated), call `gem::update_apps` under `run`, assert return codes and outputs, add the false-positive pair (garbage stdout with non-zero exit; error text on stderr) and a `gem update` invocation assertion, remove the grep bodies in the same commit (validator: `bats tests/package/gem.bats` exit 0 and `bats --recursive tests/` exit 0)
- P2 — Gate & verify: run the verification gate, run the full suite, phase-lint the unit doc, update Evidence/Progress, diff-guard against base `b021803` (validator: `./scripts/core/lint && ./scripts/core/static_analysis` exit 0 and `runner diff-guard --base b021803 --unit 14` within budget)

## Evidence

### Triaged steps

```text
TRIAGE — 14-gem-functional-tests (feature)
Steps: research, design, plan, implement, tests, evidence, review, docs
Tiers: research: cheap, design: strong, plan: cheap, implement: cheap, tests: strong, evidence: strong, review: strong, docs: cheap
Skipped: release: small scope
Budget: strong
relay: bootstrap-needed — no packet at .agentic-workflow/relays/14-gem-functional-tests
relay-seam: ask (relay.seam; absent = relays) — the question stays open
relay-next: create .agentic-workflow/relays/14-gem-functional-tests/ (charter → docs/features/14-gem-functional-tests/SPEC.md) · ASK the owner: relay legs, or inline `/execute-phase 14-gem-functional-tests P1` · STOP for the answer · on "relay" set `State: Active` in .agentic-workflow/relays/14-gem-functional-tests/status.md then agentic_workflow_dispatch_relay(packet: ".agentic-workflow/relays/14-gem-functional-tests", leg: "1") as the final action · legs: 3 = 2 phases + 1 coherence review · final duty (coherence-review leg): push the branch, open the PR with `Closes #<issue>` and the unit doc as verification record, post the `/review-change` receipt at the PR head, record `Review: receipt current at <40-hex>[ · pr <url>]`, and run `runner relay check 14-gem-functional-tests` to PASS before writing `State: Complete`
```

| AC | command | exit/digest | output (≤2 lines) | verified-by |
|---|---|---|---|---|
| — | not yet executed | — | — | — |
| AC1 | `SLOTH_PATH=$PWD bats tests/package/gem.bats` (9 ok; filter `-f "gem::update_apps"` 6 ok) | exit 0 · 9 ok / 0 not ok | tests 5-9 are functional; no grep on `gem.sh` remains | bats |
| AC2 | `mock_command gem --exit-code {1,0} [--stdout ...]` in `setup()` + `clear_mocks` in `teardown()` | exit 0 (9 ok) | three scenarios: exit 1 empty, exit 0 empty, exit 0 populated (`rails (7.1.0 < 7.2.1)`) | bats |
| AC3 | `bats tests/package/gem.bats` (9 ok) | exit 0 | (a) status 1 + "Error checking for updates (exit code 1)" and no "Already up-to-date"; (b) status 0 + "Already up-to-date"; (c) status 0 + "♦️  rails" / "└ 7.1.0 -> 7.2.1" + `log::file` records "Updating ♦️ gem app: rails" | bats |
| AC4 | `SLOTH_PATH=$PWD bats --recursive tests/` (206 ok) · grep bodies removed | exit 0 · 206 ok / 0 not ok | tests 5-6 replaced (not duplicated): file has 9 tests, 2 grep bodies gone | bats |
| AC5 | `bats tests/package/gem.bats` (tests 8-9) + mutation probe | exit 0; mutations break tests 5, 8, 9 | non-zero exit with stdout error text never parsed; stderr text never parsed (restoring `2>&1` fails test 9) | bats |
| AC6 | `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && ./scripts/core/static_analysis` | lint exit 0 · static exit 0 | gate green with the rewritten file; full suite 206 ok | local |
| G1 | 2026-12-25 | `diff-guard --base b021803 --unit 14` → `Lines: 504 > 400 · Files: 8 > 8` — BREACH recorded as exception | recorded, not shrunk (anti-gaming) | measured at HEAD `6d6aaa1`: 504 lines / 8 files. Count is dominated by unit-doc/evidence carriers (SPEC, decisions, pre-spec, relay packet) and the mandated test layer; no production code is touched (`gem.sh` byte-identical at `b021803`..HEAD). One bounded test-only unit with no honest split; no shrink performed (no comments/docs/tests deleted). Recorded for the coherence review | lane |

### Diff-guard exception (2026-12-25)

`runner diff-guard --base b021803 --unit 14` → `DIFF-GUARD BREACH — 14` ·
`Lines: 504 > 400 · Files: 8 > 8` — recorded as **G1**, not shrunk
(anti-gaming). The unit is test-only and bounded; the count is dominated by
unit-doc/evidence carriers (SPEC, decisions, pre-spec, relay packet) and the
mandated bats test layer, with no production code touched
(`scripts/package/src/package_managers/gem.sh` byte-identical at
`b021803`..HEAD). Re-measured at P2 head `6d6aaa1`; the P1 measurement was
466 lines / 10 files against a working tree whose packet files were still
untracked.

### Plan step receipts (2026-12-25)

```text
verdict PASS
fingerprint: 5583c0c45ed302f9c6ea95008ce18793813f7032c9f0b86a32359d8c768deacf
P1 Phase-lint: PASS (6/6) · fingerprint P1:unit-doc:1:functional-rewrite
P2 Phase-lint: PASS (6/6) · fingerprint P2:unit-doc:1:gate-verify
```

## Progress log

2026-12-25 — SPEC drafted from issue #273 via `--from-issue` (pre-spec at
docs/pre-spec/2026-12-25-gem-functional-tests.md; dependency feature 09 PR #303
verified merged) → (uncommitted) — next: triage block pasted; P1 functional
rewrite.

2026-12-25 22:05 — P1 functional rewrite: tests 5-6 in `tests/package/gem.bats`
replaced by mock_command-driven functional tests of `gem::update_apps` (9 tests
in file; stderr-discard and #265 false-positive regressions covered; `gem.sh`
untouched) → bats tests/package/gem.bats 9 ok, bats --recursive tests/ 206 ok,
lint+static_analysis exit 0, mutation probes break tests 5/8/9 — next: P2 gate
& verify.

2026-12-25 22:25 — P2 gate & verify: `./scripts/core/lint && ./scripts/core/static_analysis` exit 0 (with `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template`); `SLOTH_PATH=$PWD bats tests/package/gem.bats` 9 ok; `SLOTH_PATH=$PWD bats --recursive tests/` 206 ok / 0 not ok; `phase-lint docs/features/14-gem-functional-tests/SPEC.md` PASS with fingerprint 5583c0c4… unchanged (both phases 6/6); `unit-doc 14-gem-functional-tests validate` ok; `relevant-files --base b021803` PASS (read-set absent, 8 changed); `relay obligations` 5 rows / 4 verified / O5 open until this entry → O5 flipped to `verified`; `relay check` PASS (packet Active, legs 1 → 2); `diff-guard --base b021803 --unit 14` re-measured at 504 lines / 8 files → BREACH, exception G1 refreshed (test-only unit, no production code, `gem.sh` byte-identical) — next: coherence review attempt 1 of 3.

## Next

Coherence review (attempt 1 of 3) against the head that closed P2.

## References

- Issue #273 (forge-read issue 273, owner content, verified 2026-12-25).
- PR #270 / fix/265 SPEC — the behavior contract the grep guards stood in for.
- Feature 09 mock-harness (PR #303, merged) — `tests/helpers/mock.sh`.
- `tests/core/git.bats` mock-tier tests — the in-repo pattern to follow.
- Pre-spec: `docs/pre-spec/2026-12-25-gem-functional-tests.md`.
