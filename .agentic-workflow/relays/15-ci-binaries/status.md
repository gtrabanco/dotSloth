# Baton — 15-ci-binaries

State: Needs help
Legs: 9 → 10
Phase: done
Location: branch `feat/15-ci-binaries` @ ec4c684 (worktree /home/agent/projects/dotSloth-feat/15-ci-binaries; branch + PR #351 pushed to origin; `gate-receipt verify` current pass 2/2 at db48321; review receipt current at the pre-record head — see Checks)

Progress: P1–P3 done (legs 1–3) · review attempts 1 FAIL → 2 PASS → 3 PASS
(**budget 3/3 spent — no re-review owed or permitted**) · leg 8 = triage
(issues #352/#353) · **leg 9 = fix_first executed (owner ask b9a13636)**:
both macOS defects FIXED on this branch and verified container-side —
`d2e2c6e` bin/open bash-3.2-portable candidate collection (#352, D5-fixture
sanctioned substitution, proven on real bash 3.2.57 vs 5.3) and `c42f6db`
files.sh portable canonicalization (#353, POSIX cd+pwd-P fallback, proven
7/7 on BOTH realpath shapes via podman). Local verification totals:
`cargo test --workspace` 219/219, `bats --recursive tests/` 272/272 (one
pre-existing AC6 timing flake re-run green), lint + static_analysis 0.
Issue comments posted on #352/#353 with the fix narrations.

Evidence: SPEC **E7** (fix verification + run 51983608987 rollup) +
**R7** (disposition: AC3 now blocks only on platform runner acquisition) ·
decisions.md **D5** (owner fix_first row) · #352/#353 comments · gate
receipt pass 2/2 at db48321 · commits d2e2c6e + c42f6db + db48321.

Gaps (to the finish line): **the macOS CI legs cannot be OBSERVED green** —
run 51983608987's `💅 Format (macos)` acquires a runner (~22 s) and passes
on every attempt, but `🧪 Tests (macos)` + `🦀 Rust (macos)` were cancelled
5/5 rerun attempts at exactly 15 min with runner_id 0 and zero steps: the
documented GitHub-hosted macOS capacity-starvation signature (community
discussions 212075/214411, actions/runner #4833; probabilistic per job;
ubuntu 100% green throughout). The owner's fix_first authorization said
"merge on a green rollup" — that observation is now a platform lottery this
repo cannot control. The owner chooses: (a) keep re-running CI until the
two macOS legs win the lottery (mechanical, no code work left — a leg-10
runner can babysit `gh run rerun --failed` cycles), or (b) merge now with
the E7 disposition recorded (platform-side blockage, fixes verified
container-side — an E22-shaped informed override, consistent with unit-02's
precedent). NO code work remains: both fixes are in, all receipts current.

Checks (head db48321): gate-receipt pass 2/2 **current** · lint +
static_analysis 0 · cargo 219/219 · bats 272/272 · container proofs green
both shapes · `bats tests/core/files.bats` 8/8 · doc_search/test edits:
none since leg 7 (no path-protection deltas) · frozen ac-hash unchanged ·
relay check PASS (pre-record fp 2d4421bcb5672cae; re-check after the packet
commit).

Review: attempt 1 FAIL → 2 PASS → 3 PASS — **budget 3/3 SPENT**. The
attempt-3 receipt stays the review currency for the unit's surface; the two
fix commits (d2e2c6e/c42f6db) are behavior-bearing but were explicitly
ordered by the owner AFTER the budget was spent — they carry their own
container-plus-battery verification (E7) instead of a new review cycle, per
the owner's ask b9a13636. A leg-10 runner must NOT open a new review.

Blockers: **owner observation choice** — wait-for-lottery vs informed-merge
with the E7 disposition. Everything else is done, pushed, and receipted.

<!-- dispatch-transport record: appended by the leg-9 dispatcher before hand-off -->
