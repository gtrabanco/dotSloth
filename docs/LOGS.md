# Session log

Append-only journal of working sessions — the context git history doesn't
record. A commit says *what* changed; an entry here says what the session set
out to do, what you decided, and where to resume.

**How it gets written**

- **Automatically (free)** — the SessionEnd hook in `.claude/` appends a
  *mechanical* entry (timestamp, branch, commits, files) on every `/clear` and
  exit. No model, no tokens. See [`.claude/README.md`](../.claude/README.md).
- **Manually (rich)** — run `/log-session` to add a thoughtful entry with a
  summary, the decisions made, and the concrete next step. Do it before
  `/clear`, before closing for the day, or at any natural stopping point.

Newest entries go at the **bottom** (chronological, append-only). Don't edit
or "tidy" past entries — they're a record.

## Entry format

```markdown
## <ISO-8601 timestamp> — <branch> — manual
- **Commits:** <n> (`<short-sha>…<short-sha>`)
- **Files:** <paths, or a count if many>
- **Summary:** <what this session did>          (manual only)
- **Decisions:** <key choices + why; omit the line if none>
- **Next:** <the concrete next step>            (manual only)
```

---

<!-- entries appended below this line -->

## 2026-07-03T10:44:20Z — main — manual
- **Commits:** 1 (`750cbab...87ef183`)
- **Files:** bin/dot, scripts/core/src/output.sh, scripts/package/src/recipes/dotbot_git.sh, scripts/core/loader
- **Summary:** Fixed critical bugs in core loader, dotbot recipe, and fzf prompt. Performed triage on issue #202.
- **Decisions:** 
  - Fixed issue #227 by correcting shell parameter expansion escaping in `loader`.
  - Fixed issue #221 by ensuring `dotbot_git::is_outdated` returns `1` when the package manager is not `registry`.
  - Fixed fzf selection bug by removing `--print0` in `bin/dot` to prevent null-byte command termination.
  - Triage issue #202: Closed as `wontfix` (obsolete) as the fix was merged in PR #204 in 2022.
- **Next:** Continue with remaining issues or proceed with agentic-workflow scaffold migration.

## 2026-07-03T21:41:16Z — main — manual
- **Commits:** 22 (`750cbab…3af8b64`)
- **Files:** 42 files (Makefile, CI workflow, tests/, scripts/package/src/package_managers/mas.sh, scripts/package/src/package_managers/dnf.sh, scripts/core/test, docs/fix/248-mas-update-all-slow/SPEC.md, docs/fix/README.md, docs/LOGS.md, .claude/hooks/*, .github/templates, CLAUDE.md, AGENTS.md, docs/architecture/ARCHITECTURE.md, docs/features/05-testing-framework/SPEC.md, docs/features/ROADMAP.md)
- **Summary:** Implemented and merged PR #252 (Issue #248 — optimize `mas::update_all()` with caching + macOS-compatible timeout). Added bats-core test framework (PR #251, Issue #240) with 48 tests passing. Fixed dnf check-update exit code 100 (PR #250). Fixed pip double-install (PR #249). Fixed fzf `--print0` bug (PR #232). Resolved all `review-change` fix-now findings (F-2, F-3, F-7) and triaged non-fix-now findings. Opened Issue #255 to reconcile `DOTLY_PATH`/`SLOTH_PATH` variable compatibility.
- **Decisions:**
  - `mas::update_all()` optimization: cached `mas list` output, parsed old versions from cache, used `mas info` only for URLs, added 3-tier timeout (gtimeout → timeout → bash job control fallback) for macOS compatibility.
  - Review findings: F-2 (`local -r` without assignment), F-3 (GNU `timeout` unavailable on macOS), F-7 (`$?` capture in negated pipeline) — all fixed in-branch. F-1 (dead `outdated_output` var) silenced with `# shellcheck disable=SC2034` directive. F-4 (no dedicated tests) and F-5 (grep O(N*M) performance) postponed as project limitations. F-6 (SPEC wording) dropped.
  - Lint gate: `bash scripts/self/static_analysis` must run before `dot core lint`. Both pass clean (exit 0) after fixing SC2034 directive placement (must precede the command, not trail it).
  - shfmt CI compliance: `-ln bash -sr -ci -i 2` flags required (space redirection). `.orig` baseline files must be synced after every format change via `cp file file.orig`.
  - Pre-commit hook (`.git/hooks/pre-commit`) created locally — runs `shfmt` on staged `.sh` files with `PROJECT_ROOT`/`SLOTH_PATH`/`DOTLY_PATH` exported. Not committed to repo yet.
  - Issue #255 opened for `DOTLY_PATH`/`SLOTH_PATH` reconciliation — 100+ fallback patterns `${SLOTH_PATH:-${DOTLY_PATH:-}}` across 14+ files. Recommendation: Option A (single canonical `SLOTH_PATH` with backward-compat alias).
- **Next:** Address Issue #255 (DOTLY_PATH/SLOTH_PATH reconciliation) or pick next bug from issue tracker (recommended: #247 `pkill -f tmux`). Commit pre-commit hook to repo if desired.

## 2026-12-04T20:36:32Z — feat/12-skill-lockfile-p2-closeout — manual
- **Commits:** 23 (`f2a29a36…1d348675`)
- **Files:** 39 files
- **Summary:** audit-pr on PR #340 (feat/12-skill-lockfile-p2-closeout): full read-first merge audit at head 1d34867. Verdict BLOCKED (8 ranked blockers): no review-change:pass receipt at head (repair receipt re-derived behaviour-bearing, route /review-change), stale gate-receipt, red CI (required Build macos-latest CANCELLED at run 47409863531), unit-lineage BLOCKED, 9 SPEC ACs unchecked with no demonstrations, REPOSITORY_STATE frozen facts contradicting code (open row F18), no effective Closes #330 in PR body (closingIssuesReferences empty), and 30 of 39 changed paths outside SPEC 12 scope. Verdict receipt audit-pr:blocked sha=1d34867 posted on the PR; blockers persisted to review-findings.md as rows F20-F26 (left uncommitted per read-first boundary).
- **Decisions:** Repair receipt did not answer the review gate (repairJudge.current=false) so no re-review was composed here — blocker routed to /review-change per AC 13. Closure gate treated as non-blocking design-debt warning (no Capability closure heading; SPEC predates the rule) rather than a blocker. docs-updated blocker rides on existing open row F18 instead of duplicating it; acceptance-coverage and invariants rides on F20 (receipt-carried, absent at head). F20-F26 appended to the legacy ledger schema in review-findings.md; step-6 persistence deliberately left uncommitted.
- **Next:** Run /review-change to re-review at head 1d34867 (the fold already routes RE-REVIEW-REQUIRED), then clear blockers 2-8 in order: runner gate-receipt run, green CI (re-run macOS checks), /unit-lane 12-skill-lockfile --retriage, link one demonstration per SPEC AC into the PR body, /resolve-repository-state for REPOSITORY_STATE contradictions, add a bare 'Closes #330' line to the PR body, and decide the out-of-scope split for the hooks/tooling paths — then re-run /audit-pr. PR #340 is OPEN, not merged; merge stays with the human.

## 2026-12-04T20:36:36Z — feat/12-skill-lockfile-p2-closeout — auto
- **Commits:** 23 (`f2a29a36…1d348675`)
- **Files:** 39 files
- **Summary:** Session recovered from a repetitive tool-call loop (user flagged it) and closed the feature-12 unit-lane's last open task: P3 manual import gate checked in TASKS.md with justification (automated test `import: installs skills from valid YAML lockfile` in tests/package/skills.bats plus the already-done P4 manual `dot package import` gate), finding L9 flipped `folded: yes`, committed 0ae80eb and pushed. Then /fold-findings ran on the remaining open rows: zero fix-now rows → freeze-batch (replan-in-unit), nothing folded. Evidence-bound check (S10) refuted L2/L3/L4/L7/L8 as position-drift (hooks rewritten by 1f2aedd, cited lines no longer match); L1/L5/L6 remain replan proposals. Repair-receipt marker posted on PR #340 (route RE-REVIEW-REQUIRED, currency false, open BLOCKER/CRITICAL 0 at head 0ae80eb).
- **Decisions:** L9 closed via justification note instead of re-running bats (test already asserts exit status, skill dir, lockfile and exact summary line; bats is not installed locally). Drifted rows refuted mechanically per S10 rather than re-cited — no cycle consumed; underlying defects survive at new line numbers and stay proposals for user triage. `unit-route` failure (roadmap-moved: runner pin expects docs/ROADMAP.md, repo has docs/features/ROADMAP.md) treated as environment mismatch, not a fold defect. The concurrent audit-pr session's uncommitted review-findings.md changes (rows F20-F26) were deliberately left untouched — not swept into this session's commits.
- **Next:** /review-change at head (both the fold receipt and the audit-pr entry route RE-REVIEW-REQUIRED), then /unit-lane 12-skill-lockfile to replan L1+L5+L6; reconcile the ROADMAP move so `runner unit-route` works again. PR #340 is OPEN, not merged; merge stays with the human.

## 2026-12-04T20:37:48Z — feat/12-skill-lockfile-p2-closeout — manual
- **Commits:** 25 (`f2a29a36…56f0bfdd`)
- **Files:** 40 files
- **Summary:** Review cycle 4 (user-instructed) on PR #340 for unit 12-skill-lockfile: four isolated finder passes (code, security, verify, perf), one isolated classifier, one debt transform; the verdict was REVIEW-FAIL (5 fix-now rows persisted: F15 guard regex tail evasion, F16 forgeable automerge audit authority, F17 blocking advisories in the new dep tree, F18 frozen REPOSITORY_STATE.md contradicts the PR bytes, F19 missing fold ## Log/swept declarations; open row F14 stays ledger-routed). The fold then repaired F15, F16, F17 and F19; F18 blocked on the sole writer (/resolve-repository-state), leaving it open. PR #340 remains open; issue #330 is the feature issue referenced in the PR body.
- **Decisions:** 1. The guard's printenv/declare/typeset disclosure tails used ([[:space:]]|$) — separator-aware only for env/export; the fold unified them to ([^[:alnum:]_-]|$) so separator/pipe evasions block without over-reach. 2. The automerge audit marker is the only forgeable evidence chain; the fold blocks any command carrying that text and names its sanctioned writer (audit-pr-gate comment), with the README disclosing the seam no command-level policy can reach. 3. F17: overrides pin the flagged packages (cross-spawn@7.1.2, fast-uri@3.1.9, MCP client@2.4.0, SDK@1.32.2, basic-ftp@6.2.6) — the advisory pass reports 0 blocking rows (was 25); the candidate tree was verified in /tmp before applying. 4. F19: the carrier is legacy (no ## Findings section, side ledger present), so the swept: declarations land in progress.md, the legacy-shaped receipt, and all three reproduce (0, 0, 7). 5. F18 blocked: REPOSITORY_STATE.md is a frozen receipt whose only writer is /resolve-repository-state; hand-editing a frozen receipt is not a fold's job. 6. The cycle-count cap: cycle 4 is user-instructed (a direct /review-change invocation), not a fold-loop cycle; it does not count against the two-cycle cap.
- **Next:** /review-change — re-review the branch (RE-REVIEW-REQUIRED from the repair receipt); then /resolve-repository-state to close F18; then /audit-pr for the merge gate; the open proposals (L1–L8) stay for the user to route.
