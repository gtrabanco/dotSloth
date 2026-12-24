# Baton — 02-rust-dot-cli

State: Complete
Legs: 8 → 8
Phase: done
Location: branch `feat/02-rust-dot-cli` @ fc29889a1a508945533db3a6645573eb88622d5e (pushed to origin) — PR #344
https://github.com/gtrabanco/dotSloth/pull/344 (base `main`, `Closes #237`,
OPEN · MERGEABLE; `review-change:pass` receipt current at the PR head 59c902e)
Progress: Legs 1–4 delivered P1–P4; leg 5 did P5 (PR #344, roadmap row 02 →
done, CI cargo job green on ubuntu). Leg 6 ran coherence review attempt 1 of
3: FAIL on F1 (the frozen `ac-hash` no longer re-derives — the `###
Obligations` table sat inside the `sectionText("Acceptance criteria")`
window). Leg 7 folded F1 (ab30e62 + citation 707484d): obligations table
rehomed under `## Tasks`, ac-hash re-pinned
(`f5d8eef0…` → `906caff034c35dccd9370ed168e6947dec30ecc64f21c26654df239cdafa6a18`,
2820 bytes; AC bullets byte-identical to the freeze), O4/O6 completed
`planned → verified` from the leg-5 receipts E22/G11. Leg 8 ran coherence
review attempt 2 of 3 at head c414a68: **APPROVED** — fresh full pass (width
escalation from the fold diff), F1 closure verified independently (AC-window
digest re-derivation via the canonical `sectionText` helper, obligations 6/6
PASS, `unit-doc validate` ok:true), full battery + repo gate green at the
reviewed head, 0 confirmed findings. Review budget closed at 2 of 3.
Close-out ladder executed: `review-change:pass` receipt posted and current at
PR head fc29889 (scope manifest derived vs base `main`; re-emitted after the
leg-8 packet commit so the receipt names the true final head),
`Review:` line recorded below, `relay check` PASS, baton `State: Complete`.
Evidence: `docs/features/02-rust-dot-cli/SPEC.md` `## Log` E19–E22, G10–G11,
P6, R1, F1, P7, R2; root cause + fix narrative ride the F1 line.
Gaps: none inside relay scope. Merging PR #344 is the owner's explicit call
(repo hard rule — no merge without explicit human permission); roadmap row 02
already reads `done · [#344]`, units 03+ unlock per
`docs/features/ROADMAP.md` dependencies.
Checks: gate `./scripts/core/lint` + `./scripts/core/static_analysis` exit 0
at c414a68 (SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles) ·
`cargo test --locked` 119 passed · `cargo fmt --check` 0 ·
`cargo clippy --all-targets -- -D warnings` 0 ·
`cargo build --locked --release` 0 → `rust/target/release/dot-cli` ·
spot-runs: `-v`, `--prefix`, missing script exit 1,
`completions --shell bash | bash -n` exit 0 · ac-hash re-derives
(`sectionText("Acceptance criteria")` sha256 = 906caff0…, 2820/2854-byte
accounting unchanged) · `relay obligations` PASS 6/6 verified ·
`unit-doc validate 02-rust-dot-cli` ok:true · `ceremony findings read`
→ 0 rows · `review-receipt verify --pr 344` → current:true at fc29889 ·
CI run 51530765376: ubuntu green incl. `🦀 Rust (dot-cli workspace)`, macOS
pending on hosted-runner capacity (environment, note 9) · `relay check`
PASS · snapshot-verify 13 violations pre-existing baseline (equal),
phase-lint BLOCKED on the pre-existing P1 `.gitignore` relevant-files entry —
both baseline, not this relay · path-guard degraded verdict at the leg-7
fold, quoted in the repair receipt (missing-config, shipped defaults).
Review: receipt current at fc29889a1a508945533db3a6645573eb88622d5e · pr https://github.com/gtrabanco/dotSloth/pull/344
Review record: R1 (attempt 1, FAIL, closed by fold F1) and R2 (attempt 2,
APPROVED, cycle 2, fresh full pass) in the unit doc `## Log`; budget 2 of 3
used, no attempt 3.
Blockers: none. Notes carried forward:
(1) `dispatch::run_picker` returns `PickerUnavailable { exit_code: 1 }` for
both "fzf absent" and "fzf present" — interactive fzf TUI delegated to the
install's `bin/dot` per D2, not re-implemented; the P3 battery pins the guard
semantics (AC4).
(2) The design vector says "dotfiles-first-then-core"; the Bash `bin/dot`'s
`script_exist "${SLOTH_PATH}"` overwrites the dotfiles pick, so the port
keeps core-wins-when-both-exist (Bash oracle verified).
(3) diff-guard exceptions G7 (P3: 1123 > 400 lines) and G9 (P4: 586 > 400
lines, 9 > 8 files) — no shrink performed; review-accepted (attempt 1 raised
no finding; attempt 2 table clean).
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
(8) `snapshot verify`'s 13 baseline violations (G-line prose sha shapes,
provenance `written_by`/`schema` version shape, one cited-gate token) are
doc-grammar strictness over the unit's own history, untouched by this relay
— owner/next-lane record, not fixed here.
(9) CI: ubuntu green across runs; macOS jobs queued on hosted-runner
capacity across runs (environment, not code — unit-01 E22 pattern).
(10) The frozen-hash recipe (validate + review checklist) is
`bun -e sectionText("Acceptance criteria")` sha256 — with the table out of
the window, any future status flip inside `### Obligations` can no longer
drift the pinned digest.
(11) The strong-tier `$.commands.review-change` dispatch reference stays
unresolved (relay check prints it as unresolved, verdict PASS) — legs ran
inline per `resolve-passes` (`floor` source); informational, owner-side.
(12) Adversarial ladder surfaced in R2: the unit's risk tier is high, so
`/review-change --adversarial 2` is the recommendation if this surface is
reviewed again (opt-in; none requested).

Note: this terminal baton is deliberately left uncommitted (disk-durable),
following the unit-01 precedent — the leg-8 log entry IS committed at
fc29889 (packet commit), the receipt was re-emitted at that head so
currency holds, and only the `State: Active → Complete` cursor flip sits
this side of the receipt head. `runner relay check 02-rust-dot-cli` PASSes
on this file; re-verify with `runner relay closeout 02-rust-dot-cli` before
any future packet write.
