# Relay — 14-gem-functional-tests

goal: Run unit 14 `gem-functional-tests` (roadmap row 14, issue #273) through
relay legs: convert the two grep-based regression guards (tests 5-6 in
`tests/package/gem.bats`) into functional tests of `gem::update_apps` — stub
`gem` with `mock_command` (feature 09 harness, merged PR #303) for the three
exit-code/stdout scenarios (exit 1 empty; exit 0 empty; exit 0 populated),
assert on return code and output, keep the #265 false-positive and
stderr-discard regression coverage, remove the grep bodies (conversion, not
duplication).

Unit doc (authoritative plan, acceptance criteria, tasks):
`docs/features/14-gem-functional-tests/SPEC.md`

Finish line: P1 and P2 executed and evidenced (E rows for AC1–AC6);
coherence review done (attempt 1 of 3); close-out ladder run — push branch,
open PR with `Closes #273`, post the `/review-change` receipt at the PR head,
record `Review: receipt current at <40-hex> · pr <url>`, `relay check` PASS,
baton `State: Complete`.

Boundaries: the unit doc's `## Non-goals` (referenced, not restated) — no
harness changes, no production-code edits (`gem.sh` untouched), no other
package managers, no grep assertions re-added.

Leg order (triage-cut, `## Triaged steps` + `## Tasks`): P1 → P2 → coherence
review (attempt 1 of 3). One phase per leg; never two. Tiers (`unit-route
--triage` block): implement cheap, tests/evidence/review strong.

Env notes for legs: worktree `../dotSloth-14-gem-functional-tests`, branch
`feat/14-gem-functional-tests`, base `b021803` (local main; origin/main is 8
relay-ledger commits behind because PR #349 is still open). bats-core 1.14.0
at `~/.local/bin/bats` (run as `SLOTH_PATH=$PWD bats tests/package/gem.bats`).
Verification gate: `./scripts/core/lint && ./scripts/core/static_analysis`
(requires `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template`). Runner CLI
in legs: `bun ~/.bun/install/global/node_modules/@gtrabanco/agentic-workflow/bin/agentic-workflow.mjs <subcommand>`.
Base for diff-guard: `b021803`.
