# Baton — 15-ci-binaries

State: Needs help
Legs: 8 → 9
Phase: done
Location: branch `feat/15-ci-binaries` @ a4c7f98 (worktree /home/agent/projects/dotSloth-feat/15-ci-binaries; branch + PR #351 pushed to origin; review receipt `review-change:pass` re-pinned current at this settled head; typed `audit-pr:blocked` machine receipt posted at this settled head; `gate-receipt verify` current)

Progress: P1–P3 done (legs 1–3) · review attempts 1 FAIL → 2 PASS → 3 PASS
(corrections; **budget 3/3 spent — leg 9 must NOT re-review**) · **leg 8 =
CI-watch consumed by falsified premise**: the owner's wait_macos option
(ask 411f3aab, "legs complete → green rollup → MERGE-READY → merge") met
reality on 2026-12-26: macOS hosted-runner capacity RETURNED, the legs ran,
and they FAIL deterministically on two pre-existing defects that are
byte-identical to origin/main and outside this PR's 24-file diff —
`bin/open` bash-3.2 `readarray` (2 rust passthrough-oracle failures →
issue #352) and `files::backup_move_if_path_exists` GNU `realpath -m`
(3 bats failures → issue #353). The 15-ci-binaries surface itself is
platform-clean: 26/26 rust-side in the failing suite, 269/272 bats on macOS;
ubuntu legs 100% green on every run (cargo workspace job + 272-test battery).
An in-lane fix is doubly impossible: `bin/open`'s body is frozen by the D5
byte-preservation test contract, and any behavior-bearing delta voids the
attempt-3 review receipt with 0 attempts left (cliff → Needs help with
nowhere to go).

Evidence: SPEC `## Log` **E6** (five-run CI trail, md5 identity of both
surfaces vs origin/main, determinism, platform-clean splits) + **R6**
(disposition: premise falsified, triage-over-fix, machine records refreshed)
· decisions.md **D4** (unit-side row, evidence-linked, fix-routes rejected
with reasons) · issues [#352](https://github.com/gtrabanco/dotSloth/issues/352)
and [#353](https://github.com/gtrabanco/dotSloth/issues/353) carry root cause
+ CI run ids + fix direction · PR #351 body refreshed with the honest AC3
disposition · gate-receipt re-run pass 2/2 (verify current at the settled head) · commits 9bc954d
(docs R6/E6 + D4) on top of leg 7's silently-clean CI fixes.

Gaps (to the finish line): **the owner's merge decision on PR #351
(`Closes #346`), now under NEW facts** — a green rollup is unreachable from
this unit, so the two live routes are: (a) merge PR #351 informed (E22-style
admin override; `🚀 Build (*)` required contexts are the retired legacy jobs
that can never report on this branch), accepting macOS CI stays red on
#352/#353 until those land; or (b) hold the merge until #352/#353 are fixed
on their own lanes (fixes should ride THIS branch or successor branches while
receipts stay valid — no re-review owed by this unit; the two fixes are
conventionally small). The machine gate honestly reports BLOCKED on ci
(names #352/#353 with the full evidence trail) + closure/invariants n/a
contracts.

Checks (head a4c7f98): `review-receipt verify --pr 351` exit 0 **current**
(scope manifest 9824b4fa…; re-pinned after the R6 record commit per the
legs-6/7 emission-order pattern) · `gate-receipt verify` **current** (pass
2/2, re-run at 9bc954d) · typed `audit-pr:blocked sha=a4c7f98… blockers=3`
posted on the PR (ci + closure + invariants; hygiene tree-clean/branch-pushed/
pr-ready all pass) · `bats --recursive tests/` 272 ok (leg 7 re-verified;
no behavior-bearing change since) · lint + static_analysis exit 0 (inside the
gate receipt) · `relay check` PASS fp 2acf7473bac4029f (packet-only commits after the start of this line keep the check verdict) · obligations 8/8
verified · frozen ac-hash unchanged.

Review: attempt 1 REVIEW-FAIL (6 findings) → attempt 2 REVIEW-PASS (delta
fold) → attempt 3 REVIEW-PASS (corrections) — budget 3/3 SPENT. The receipts
at a4c7f98 are the gate currency; the R6 record-only delta was absorbed by
re-pinning (receipts current, never re-derived findings). No further review
is owed or permitted.

Blockers: **owner decision needed** — merge PR #351 informed (route a) or
hold for #352/#353 fixes first (route b). No further leg can advance the
merge gate without that answer; every remaining in-scope engineering item is
done, green on ubuntu, and honestly recorded. A leg 9 only makes sense AFTER
the owner answers: post-merge it flips `State: Complete` with the merge as
AC3's final live receipt; on route (b) it folds the two fixes (they inherit
the current receipts only if they land BEFORE any new behavior-bearing review
would be owed — treat them as this unit's corrections riding the same lane).

<!-- dispatch-transport record: appended by the leg-8 dispatcher before hand-off -->
