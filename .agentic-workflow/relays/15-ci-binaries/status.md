# Baton — 15-ci-binaries

State: Complete
Legs: 11 → 11
Phase: done
Location: merged — PR #351 merged by the owner at 2026-12-27T03:46:20Z as
merge commit `775c4dac` on `main` (branch `feat/15-ci-binaries` fully
merged; worktree /home/agent/projects/dotSloth-feat/15-ci-binaries)

Progress: P1-P3 done (legs 1-3); review attempts 1 FAIL -> 2 PASS -> 3 PASS
(budget 3/3 spent, verdict stands); legs 8-11 = the AC3 live-receipt arc:
triage (#352/#353) -> fix_first (d2e2c6e bin/open bash-3.2 candidate loop,
c42f6db realpath fallback) -> change_label (484ffa5 macos-latest ->
macos-15, D6) -> two more CI-surfaced latent defects fixed (614d223
caller's-spelling preservation; bce872b self-update A1 target mapping) ->
PR #351 MERGED BY THE OWNER (775c4dac) with every fix aboard; issue #346
auto-closes with the merge.

Review: receipt current at bce872b451b8d8a189a456926b3cce5bc2a4743c · pr https://github.com/gtrabanco/dotSloth/pull/351
(the post-review macOS-hardening commits were owner-ordered — asks
b9a13636, 57c77d64 — and carry their own container + battery +
CI-where-granted verification per SPEC E7/E8, no new review cycle per the
owner's explicit instruction).

Finish-line evidence (AC3's live receipts, final):
- Merge-commit CI run 52052548333 on main: ubuntu 6/6 green; Format
  (macos-15) and Tests (macos-15) GREEN ON MAIN with all fixes merged —
  the 272-test bats battery proven on real macOS (also green twice on the
  PR head before the merge).
- Rust (macos-15) is the single CI cell the platform never granted on the
  final heads (cancelled at the 15-min give-up with runner_id 0 across 10
  spaced PR-head reruns + 5 main reruns — the documented GH-hosted macOS
  arm64 starvation, community 212075/214411, actions/runner#4833). The
  identical job real-ran once (614d223, 3m54s) and failed ONLY on the
  since-fixed self-update test; the workspace is 219/219 locally with that
  fix. Disposition in SPEC E8/R8; the residue is a platform lottery, not a
  code open item.
- AC1/AC6's live receipts (first release run: asset list, freebsd cross
  outcome) become observable at the first v*.*.* tag push per the runbook
  — by design post-merge facts, non-blocking per the frozen acceptance doc.

Checks (final): cargo workspace 219/219; bats --recursive tests/ 272/272
(also green on real macOS twice via CI); lint + static_analysis 0;
gate-receipt pass 2/2 current at 8174ed0 (pre-merge; the merge is the
owner's own act); container proofs 8/8 both realpath shapes + bash-3.2
parity; all three defect surfaces (#352/#353 + the self-update bug) fixed
with verification narrations on the issues; relay check PASS at the
pre-merge heads (fp 4bf02cbf93c3f071 -> 9971f0608e89d65d per leg).

Blockers: none. The relay is complete: the finish line (AC1-AC8) is met
with the merge as AC3's closing live receipt; both surfaced defect issues
are fixed/CI-verified; the machine gate's honest residue (Rust-macos CI
observation) is a platform-side lottery recorded in E8/R8.

Post-merge notes for any future lane: the first v*.*.* tag push triggers
the release workflow (AC1/AC6 live receipts land there); the macOS
runner-label decision (macos-15) is recorded in D6; if that pool stops
serving, unit-02's E22 pattern (informed override) is the precedent.
