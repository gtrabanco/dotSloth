# Baton — 02-rust-dot-cli

State: Active
Legs: 7 → 8
Phase: done
Location: branch `feat/02-rust-dot-cli` @ 707484d (pushed to origin) — PR #344
https://github.com/gtrabanco/dotSloth/pull/344 (base `main`, `Closes #237`)
Progress: Legs 1–4 delivered P1–P4; leg 5 did P5 (PR #344, roadmap row 02 →
done, CI cargo job green on ubuntu). Leg 6 ran the coherence review attempt 1
of 3: FAIL on one finding, F1 (the frozen `ac-hash` no longer re-derives —
the `### Obligations` table sat inside the `sectionText("Acceptance
criteria")` window). Leg 7 folded F1 (ab30e62 + citation 707484d): the
obligations table rehomed to the template's canonical slot under `## Tasks`
(after `### Dev scenarios`), the frozen ac-hash re-derived from
`sectionText("Acceptance criteria")` over the table-free window and re-pinned
(`f5d8eef0…` → `906caff034c35dccd9370ed168e6947dec30ecc64f21c26654df239cdafa6a18`,
2820 bytes; the AC bullet block was verified byte-identical to the freeze),
and O4/O6 completed `planned → verified` from the leg-5 receipts E22/G11 —
the same bookkeeping-lag mechanism, caught by `relay obligations` FAIL at
head. F1 closed via `ceremony findings update --folded true` (row left
`## Findings`, `## Log` F-line appended, fold citation backfilled with
ab30e62); repair receipt `fold-findings:repair` posted at PR head 707484d,
`reviewed=2ef32a9` — verify: current=true, route RE-REVIEW-REQUIRED (the
encoded re-review leg 8 satisfies).
Review record: R1 in the unit doc `## Log` (HEAD 2ef32a9, cycle 1, FAIL);
fold record F1 at ab30e62/707484d.
Evidence: `docs/features/02-rust-dot-cli/SPEC.md` `## Log` E19–E22, G10–G11,
P6, R1, F1; root cause + fix narrative rides the F1 line.
Gaps: coherence review attempt 2 of 3 at the new head (fresh full pass — the
correction changed bytes and the review record R1 cites the old head), per
the leg-6 plan and the receipt's RE-VIEW route. After APPROVED: close-out
ladder — post the `/review-change` pass receipt at the PR head, record
`Review: receipt current at <40-hex> · pr <url>`, `relay check` PASS, baton
`State: Complete`.
Checks: gate `./scripts/core/lint` + `./scripts/core/static_analysis` exit 0
at 707484d (SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles) ·
ac-hash re-derives (`bun -e sectionText` sha256 = 906caff0…, 2820 bytes; AC
bullets byte-identical to freeze, 2854 bytes incl. fence text) · `relay
obligations` PASS 6/6 verified · `unit-doc validate 02-rust-dot-cli` ok:true
· `ceremony findings read` → 0 rows · phase-lint verdict/fingerprint
byte-identical pre/post (BLOCKED on the pre-existing P1 `relevant-files:
entry \`.gitignore\` is neither a path nor a glob` — baseline, not this leg)
· `verify` 13 violations pre-existing at head (receipt-prose sha shapes +
provenance-version shape; baseline equal), obligations-open cleared 15→13 ·
`scaffold-contract authoring` `ACCEPTANCE ABSENT` / SCAFFOLD OK — baseline
equal (the gate stays blind to this doc's fenced stamp; known, R1) ·
path-guard `PATH-GUARD fail — malformed-declaration` at P5, degraded verdict
(quoted in the receipt; missing-config, shipped defaults in force — fold
proceeds per FOLD_PROCESS step 5) · diff stat 12+/12− confined to the SPEC
(+ F-line/packet commits).
Review: attempt 1 of 3 FAILED (R1) → F1 folded this leg; budget 1 of 3 used;
next attempt is a fresh full pass at head 707484d.
Blockers: none. Notes carried forward:
(1) `dispatch::run_picker` returns `PickerUnavailable { exit_code: 1 }` for
both "fzf absent" and "fzf present" — interactive fzf TUI delegated to the
install's `bin/dot` per D2, not re-implemented; the P3 battery pins the guard
semantics (AC4).
(2) The design vector says "dotfiles-first-then-core"; the Bash `bin/dot`'s
`script_exist "${SLOTH_PATH}"` overwrites the dotfiles pick, so the port
keeps core-wins-when-both-exist (Bash oracle verified).
(3) diff-guard exceptions G7 (P3: 1123 > 400 lines) and G9 (P4: 586 > 400
lines, 9 > 8 files) — no shrink performed; review-accepted at attempt 1 (no
finding raised).
(4) `bin/dot` shim legacy fallback `-h` keeps today's docopts requirement;
the binary renders the `##?` block through docparser for AC1/AC3 (D1 intent).
(5) Legacy body is not duplicated: shim prepends 17 lines to the existing
`bin/dot`, byte-identical by construction.
(6) A stray untracked `AUTO_MERGE` appears/disappears in the worktree root
(a host artifact of stash rounds); untouched, never committed.
(7) `runner unit-lineage --unit 02-rust-dot-cli` → LINEAGE BLOCKED
print-drift on the `## Triaged steps` block (the canary re-derivation
differs); pre-existing from lane open, not introduced by this relay —
record for the owner/next lane, not fixed here.
(8) `verify`'s 13 baseline violations (G-line prose sha shapes,
provenance `written_by`/`schema` version shape, one cited-gate token) are
doc-grammar strictness over the unit's own history, untouched by this relay
— owner/next-lane record, not fixed here.
(9) CI: ubuntu green across runs; macOS jobs queued on hosted-runner
capacity across runs (environment, not code — unit-01 E22 pattern).
(10) The frozen-hash recipe (validate + review checklist) is
`bun -e sectionText("Acceptance criteria")` sha256 — with the table now out
of the window, any future status flip inside `### Obligations` can no longer
drift the pinned digest.
