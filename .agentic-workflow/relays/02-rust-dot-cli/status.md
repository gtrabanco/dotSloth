# Baton — 02-rust-dot-cli

State: Active
Legs: 6 → 7
Phase: done
Location: branch `feat/02-rust-dot-cli` @ 18e71df (pushed to origin) — PR #344
https://github.com/gtrabanco/dotSloth/pull/344 (base `main`, `Closes #237`)
Progress: Legs 1–4 delivered P1–P4; leg 5 did P5 (PR #344, roadmap row 02 →
done, CI cargo job fixed — release build before tests — and green on the
ubuntu slice, run 51525785700; macOS queued on capacity). Leg 6 ran the
coherence review attempt 1 of 3: verdict FAIL on ONE finding, persisted as F1
in the unit's `## Findings` (docs-coherence · WARNING · blocking · source ·
fold) — the frozen `ac-hash` no longer re-derives (`d76d0186…` at head vs
declared `f5d8eef0…`) because the `### Obligations` table's `status` column
sits inside the `sectionText("Acceptance criteria")` window (the section runs
to the next `##`, `## Risk tier`) and was flipped `planned → verified` across
legs 1–4; the AC bullet block is byte-identical to the freeze (2820 bytes).
Also recorded: `scaffold-contract authoring` reports `ACCEPTANCE ABSENT` for
this doc shape (the `type:`/`ac-hash:` stamp is a fenced ```text block, not a
`---` YAML header) — the gate that would catch the drift is blind to it.
Review record: R1 in the unit doc `## Log` (HEAD 2ef32a9, cycle 1, FAIL);
typed `review-change:fail` receipt posted at PR head 2ef32a9 (a trace, never
currency; `review-receipt verify --pr 344` → `failed`, expected for a
REVIEW-FAIL). Ledger + R1 committed 18e71df and pushed.
Evidence: `docs/features/02-rust-dot-cli/SPEC.md` `## Log` E19–E22, G10–G11,
P6, R1; `## Findings` row F1.
Gaps: F1 open → correction leg must fold it (move the `### Obligations` table
out of the hashed `## Acceptance criteria` window — e.g. after `## Risk
tier` — then recompute and re-pin `ac-hash:` from `sectionText("Acceptance
criteria")`; the AC bullets must not change). Then coherence review attempt 2
of 3 (budget 1 of 3 used), then the close-out ladder: post the
`/review-change` pass receipt at the PR head, record `Review: receipt current
at <40-hex> · pr <url>`, `relay check` PASS, baton `State: Complete`.
Checks: `cargo test --locked` (rust/) exit 0 · 119 passed (docparser 50 +
dot-cli 69) · `cargo fmt --check` exit 0 · `cargo clippy --all-targets -- -D
warnings` exit 0 · `cargo build --locked --release` exit 0 · repo gate
`./scripts/core/lint` + `./scripts/core/static_analysis` exit 0
(SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles) · `unit-doc
validate 02-rust-dot-cli` ok:true.
Review: attempt 1 of 3 FAILED — F1 open; reviewed head 2ef32a91aa4a; review
record R1 committed at 18e71df (PR head 18e71df now; the review judged
2ef32a9, the correction leg changes bytes so the next review is a fresh full
pass at the new head).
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
(6) Stray untracked `AUTO_MERGE` in the worktree root — untouched, never
committed.
(7) `runner unit-lineage --unit 02-rust-dot-cli` → LINEAGE BLOCKED
print-drift on the `## Triaged steps` block (the canary re-derivation differs);
pre-existing from lane open, not introduced by this relay — record for the
owner/next lane, not fixed here.
(8) CI: ubuntu green across runs (latest 51528395015 at 18e71df pending/run);
macOS jobs queued on hosted-runner capacity across runs (environment, not
code — unit-01 E22 pattern).
