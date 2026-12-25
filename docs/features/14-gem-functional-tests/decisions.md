# decisions — 14-gem-functional-tests

Append-only open-questions log (`open-questions@1`). One row per question; a
row closes with an owner answer, a "Decide for me" + reason, or `none`.

| Date | Q | Type | Status | Resolution |
|---|---|---|---|---|
| 2026-12-25 | Relay legs or inline `/execute-phase 14-gem-functional-tests P1`? (triage prints `relay: bootstrap-needed`, seam `ask` — the owner's answer is required before any dispatch) | relay-seam | RESOLVED (owner answer, 2026-12-25) | **Relay legs** — baton set `State: Active`, leg 1 (P1 functional rewrite) seeded and dispatched via `agentic_workflow_dispatch_relay(packet: ".agentic-workflow/relays/14-gem-functional-tests", leg: "1")`. |
| 2026-12-25 | Stub strategy: reuse `mock_command` PATH stubs vs a dedicated fake-gem script with per-invocation recording? | design-closure (own decision, low criticality) | RESOLVED (Decide for me) | Reuse the existing harness (`mock_command` + `clear_mocks`): the issue's three scenarios are pure exit-code/stdout shapes, zero new harness capability needed; a recording fake adds surface with no current assertion needing it (`gem update` is asserted via output behavior). Cheap default recorded as an assumption. |
| 2026-12-25 | Which invocation shape — `unit-lane --fix 273` (docs/fix) or `--from-issue 273` (docs/features)? | plan-owned fact | RESOLVED (Decide for me) | `--from-issue`: the user's invocation was `--from-issue #273` and the issue is an enhancement requiring no production change — feature route with roadmap row; fixing tests is a quality deliverable, not a defect repair. The issue's tracked number stays bound to the roadmap row (Issue column #273) and the PR `Closes #273`. |

## path-protection-records@1

P1 functional rewrite of tests 5-6 in `tests/package/gem.bats` (SPEC AC1–AC5):
the conversion replaces the grep-based guards with mock_command-driven
behavioural assertions. No assertion is relaxed, deleted or skipped.

```text
path-protection-records@1
kind | paths | phase | date | authority | justification
justification | tests/package/gem.bats | P1 | 2026-12-25 | execute-phase | P1 functional rewrite of tests 5-6 (AC1-AC5): grep guards replaced by mock_command-driven functional assertions on gem::update_apps return code and output; the #265 false-positive and stderr-discard regressions stay covered
```
