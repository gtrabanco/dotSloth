# Review findings — 01-rust-tooling (coherence review attempt 1, relay leg 5)

Whole-relay final review vs charter + CLAUDE.md, at 762e314 (PR #343 head).
Schema: `| id | file:line | axis | severity | class | route | folded |`.

| id | file:line | axis | severity | class | route | folded |
|---|---|---|---|---|---|---|
| [F1](#finding-detail) | docs/features/ROADMAP.md:11-13 | docs-coherence | medium | fix-now | fix-now | yes |
| [F2](#finding-detail) | docs/ROADMAP.md:45 | docs-coherence | low | fix-now | fix-now | no (refuted) |

## Finding detail

- **F1** — Legacy `docs/features/ROADMAP.md` still shows rows 01-03 as
  `planned` with the pre-unit links (#203/#204, #205/#206, #207/#208) and the
  old docpars-migration wording, while the corrected index `docs/ROADMAP.md`
  (rows `in-progress`, links #236/#237/#238) ships in this branch. CLAUDE.md
  designates `docs/features/ROADMAP.md` as the roadmap read at discovery and
  "the source of truth for numbering, order, and dependencies", so the branch
  as-is leaves the two roadmaps in direct contradiction about this very unit —
  a future agent following CLAUDE.md discovery would read unit 01 as not
  started. The unit's own Impact claim ("roadmap rows 01-03 corrected to their
  real tracked issues") is only half-true as delivered. Fix: sync rows 01-03
  in `docs/features/ROADMAP.md` to the corrected consolidated rows (status,
  description, issue links) — the unit's declared `docs-index` surface; do not
  touch rows 04-12 or the file's governance role (that is F3, owner scope).
- **F2** — In `docs/ROADMAP.md` Fixes table, row 268 carries `done · [#324]`
  in the **Depends on** column (PR reference landed in the dependency cell).
  Move the PR link into the Description cell or a Status suffix consistent
  with the features rows' `done · [#PR]` convention.
  - **Step-0 disposition (2026-12-22, correction leg 6): refuted (wrong
  citation, FOLD_PROCESS step 0.4) — no cycle consumed.** The stale form the
  row describes does not exist at the reviewed head (`762e314`) nor anywhere
  in history: `git log --all -p --follow -- docs/ROADMAP.md` contains exactly
  one variant of the row — `| 268 | \`268-restorer-installer-tests\` | done ·
  [#324](https://github.com/gtrabanco/dotSloth/pull/324) | — | tests for
  restorer and installer bootstrap | … |` — with the PR link in the **Status**
  cell and `—` in Depends on, which is the end-state the finding prescribes.
  The real line 28 (not :45; line 45 is `## Conventions`) mirrors
  `docs/fix/README.md:17`. Cross-checked the snapshot the reviewer read
  (`docs/workflow/REPOSITORY_STATE.md:131-135`, fix-268 last row): its Status
  column shows bare `done · [#324]` and its Issue column bare `#268`; reading
  that dumb strip against ROADMAP.md's live header (last header before line
  28 is **Features**) reproduces the reviewer's misread. Classification
  untouched (call record). The task's "all rows green" guard scans these
  blocks as a fairness check only.

## Non-blocking observations (recorded, no fix in this unit)

- **F3 / D3 (decision-required, owner)** — Two files both open with "The
  single source of truth" (docs/ROADMAP.md added by this unit;
  docs/features/ROADMAP.md pre-existing, last touched on main 2026-08-20).
  Rows 04-12 already diverge cosmetically (e.g. row 12 PR-cell). Governance —
  consolidate on `docs/ROADMAP.md` (the runner's pin and unit-route read it)
  vs keep `features/ROADMAP.md` authoritative and regenerate the index from
  it — is a repo-wide documentation decision outside unit 01. Recorded as D3
  in the unit decisions ledger; `audit-docs` will keep flagging drift while
  both persist.
- **CI (not a finding)** — PR #343 checks run 51131987520 attempt 1 and the
  doc-push run 51139615706: ubuntu matrix 5/5 pass both times; macOS jobs
  cancelled (run 1, hosted-runner capacity annotation) / queued at check time
  (run 2, created 18:43:55Z, still queued 19:03Z). Environment pattern per
  E22, not code. PR `mergeable=MERGEABLE`, BLOCKED only by queued checks.
  Merge is the owner's call (repo hard rule).
- Clean bill elsewhere: AC1-AC6 re-verified green on HEAD; ac-hash intact
  (SPEC E23); non-goals diff-scan clean (no `.github/`, `scripts/`, `shell/`,
  `bin/` changes); no panics/`unwrap` on user input in library code; README
  examples reproduce byte-for-byte; commit hygiene clean (no AI stamps);
  runner validators green (phase-lint PASS 4/4 fp 0c38152d…, unit-doc
  validate ok, scaffold-contract SCAFFOLD OK; unit-route correctly refuses
  close-out while row 01 is `in-progress` pre-merge).

## Verdict

APPROVAL WITHHELD — 1 in-scope fix-now blocker (F1, F2 bundled, same file
surface). Attempt 1 of 3 used. Next: apply F1+F2 in a correction leg (this
review stays independent — it does not edit), then a fresh post-correction
review (attempt 2) folds the rows and approves if no new in-scope blocker
emerges.

## Fold record — correction leg 6 (2026-12-22)

- **F1 — FOLDED** · fold 191bbc554d9267f7b89603e368b1cdc72516e172 in `docs/features/ROADMAP.md` —
  rows 01-03 synced to the tasks' declared
  end-state (carried verbatim from the corrected consolidated rows of
  `docs/ROADMAP.md`, the tasks' end-state cut; B literal = fold-citation@1
  "spelled bare, backticks tolerated", sha backfilled in place before
  commit per FOLD_PROCESS step 6). Root cause: the branch shipped the
  corrected consolidated index created in P1 without syncing the legacy
  discovery roadmap the tasks declared as their docs-index surface. Row 01
  → `in-progress` (PR #343 open — the tasks' end-state; mirrors
  `docs/ROADMAP.md`, row stays in-progress until merge per policy). Rows
  02/03 → corrected consolidated rows 1:1 (`[#237]`, `[#238]`, Spanish
  descriptions per user instruction). Old-link placements swept: PR links
  (`#204`/#205/#207) out of Description cells, issue links (`#203`/#206/#208)
  into the Issue column. No regeneration, no governance call taken (F3/D3
  owner).
- **F2 — REFUTED (step-0, wrong citation — see the disposition note under
  the finding above; no cycle consumed, no diff exists).**
- Class escalation (S1): checked — one folded row (F1, docs-coherence); F2
  was refuted at step 0, so no mechanism+axis pair remains to escalate.

## Review record — attempt 2 (post-correction coherence review, relay leg 7, 2026-12-22)

Fresh-context re-review per the leg-6 REPAIR-RECEIPT (`Branch:
RE-REVIEW-REQUIRED (delta)`), baseline HEAD 4c29eca (fold 191bbc5 + record
commits). Delta under re-review: corrected rows 01-03 + F2 refutation
evidence; corrections were made by leg 6, so this leg reviews as an
independent reviewer and does not edit delivery surfaces.

### Delta verification

- **F1 (fold 191bbc5) — verified.** Independently reproduced as the fresh
  reviewer: `git diff --word-diff=plain 762e314 191bbc5 --
  docs/features/ROADMAP.md` deltas confined to rows 01-03 (`planned` →
  `in-progress` on row 01, [#203]→[#236], [#206]→[#237], [#208]→[#238], PR
  links #204/#205/#207 removed); rows 04-12 and the governance prose
  byte-untouched. Corrected cells byte-match `docs/ROADMAP.md` rows 11-13 (the
  corrected consolidated index). Stale-form sweep: 0 survivors of old PR/issue
  links #203-#208 in the legacy file. `folded: yes` tick landed in the same
  commit. Record commits after the fold (4c082f1, 4c29eca) touch only the
  relay packet and SPEC log lines — no delivery surface.
- **F2 (refuted step-0) — refutation upheld at HEAD.** Row 268 sits at
  `docs/ROADMAP.md:28` with `done · [#324]` in the **Status** cell and `—` in
  Depends on — exactly the end-state the finding prescribes; `:45` is a
  `## Conventions` bullet; `git log --all -p --follow -- docs/ROADMAP.md`
  carries exactly one row-268 variant across all history. Probable misread
  source located: the snapshot strips in `docs/workflow/REPOSITORY_STATE.md`
  (features strip ~131-135; the fix-268 strip at ~140) carry status-linked
  cells that reproduce the reviewer's column confusion when read against
  ROADMAP.md's live subheaders. Line cite drift only; disposition unchanged.

### Evidence corrections to the leg-6 claim table (conclusion unchanged)

- Claim-table row "only rows 01-03 changed" recorded `git diff --numstat
  762e314 191bbc5 -- docs/features/ROADMAP.md` = `2  2`; the command reads
  `3  3` — three changed rows, 01/02/03, the only value coherent with the
  claim and the same confinement conclusion. Transcription error in the leg-6
  receipt; the fold itself was re-verified correct.
- `runner unit-doc validate` (canary 5.1.0-canary.20261222.2) exits 0 while
  reporting `ok:false` — exit code and verdict disagree (validator skew)
  recorded for the D4 item below.

### D4 classification (attempt 2, per leg-6 handoff)

Both D4 items classify **informational, non-blocking — owner scope, not
queued here**:

1. **REPOSITORY_STATE Routes-snapshot observation** — misread-source
   hypothesis confirmed (see delta verification). The frozen discovery file
   stays untouched (frozen facts, D4). Owner scope if the double-strip
   confusion recurs in future reviews.
2. **`runner unit-doc validate` `ok:false — Half-migrated section: Objective`
   ** — reproduced at HEAD and at the reviewed head 762e314 (`## Objective` at
   line 56 in both; `_TEMPLATE/SPEC.md` shapes carry `## Goal`). Pre-existing
   since lane open: the same doc validated ok on the runner the legs 3-4
   receipts used, and the current canary added the stricter shape rule (with
   the exit-code/verdict mismatch noted above). The shape authorities that
   bind this relay are green: `scaffold-contract authoring` = SCAFFOLD OK,
   `phase-lint` PASS 4/4 (fingerprint 0c38152d… unchanged). Renaming the
   section now would churn the reviewed evidence chain at close-out for zero
   charter value; reshape/validator fix belongs to the owner's runner-canary
   migration.

### Whole-relay battery at HEAD 4c29eca (E26)

AC1 `cargo build --release` exit 0 · AC2 `parse --help` exit 0, unknown
subcommand exit 2 · AC3 fixture `test_performance` → `{"bindings":{},
"matched":"pattern 2","ok":true,"pattern_index":2}` exit 0, `--bogusflag` →
`no_match` exit 1 · AC4 `cargo test` 50/50 (11 cli + 10 hardening + 17
matcher + 12 parse) · AC5 repo gate `./scripts/core/lint` +
`./scripts/core/static_analysis` exit 0 (E9 env) · AC6 `cargo fmt --check`
+ `cargo clippy --all-targets -- -D warnings` exit 0 · ac-hash cfbbfa97…
reproduces at HEAD and at the freeze commit (recipe reproduced before
verdict; AC rows byte-identical cd5422e→HEAD) · code surface byte-unchanged
since 1934097 (E24 battery stands) · non-goals: 0 files under `.github/`,
`scripts/`, `shell/`, `bin/` · commit hygiene clean (no AI stamps) ·
runners: phase-lint PASS 4/4 fp 0c38152d…, scaffold-contract SCAFFOLD OK,
unit-route correctly refuses close-out while row 01 is `in-progress`
pre-merge · CI: ubuntu matrix 5/5 success in every completed run (incl.
51185851845 @ cede2a9 — its run-level "failure" is the macOS ×3
hosted-capacity cancellation, E22 pattern); PR #343 MERGEABLE, BLOCKED only
by queued doc-push runs.

## Verdict (attempt 2)

**APPROVED** — no concrete, evidence-backed in-scope blocker remains: F1
folded and verified, F2 refutation upheld, D4 items informational. Review
budget closed at 2 of 3 (no attempt 3). Relay close-out: roadmap row 01 stays
`in-progress` until #343 merges; merging is the owner's call (repo hard rule
— no merge without explicit human permission).
