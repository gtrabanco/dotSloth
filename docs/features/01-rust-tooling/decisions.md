# Decisions — 01-rust-tooling

open-questions@1
id | date | type | question | blocks | search-receipt | options | route

## Open-question count

`questions: none — no questions: every claim was settled by provenance or research`
(the request, the tree, the forge thread, and the owner's 2026-12-22 verdict
answered everything the design needed; see sources.md rows INV-001…INV-013).
No open question was raised at lane open — the ledger carries zero entries;
the `## Open-question count` heading above closes the ledger's span so the
prose stays out of its grammar.

## Decisions

- **D1** (2026-12-22, decide-for-me, scope: unit-only) — Unit 01 delivers the
  workspace + `docparser` crate only; `dot-cli`/`up-cli` crates belong to
  units 02/03. Reason: `docs/ROADMAP.md` dependency column (02, 03 depend on
  01) implies 01 owns the shared base; issue #236's component list names
  docparser as the parsing foundation. Discarded: building all three crates
  here (scope creep against the roadmap split).
- **D2** (2026-12-22, decide-for-me, scope: unit-only with cross-unit
  consequence recorded) — Unit 01 stays additive: no bash-side wiring change,
  no `docopts` recipe removal, no `docs::parse` replacement. Reason: the branch
  stays independently mergeable; the removal sweep belongs to the units that
  land consumers (02/03). The retirements (docopts recipe, install legs,
  IGNORE_DOCOPT handling) are recorded in SPEC `## Future cost` as bindings on
  02/03.
- **D3** (2026-12-22, review leg 5, decision-required — recorded for owner,
  non-blocking) — Two roadmap files both claim "The single source of truth":
  `docs/ROADMAP.md` (added by this unit; read by the runner's unit-route pin
  and updated with rows 01-03) and `docs/features/ROADMAP.md` (pre-existing on
  main, last touched 2026-08-20, named by CLAUDE.md discovery). Governance —
  consolidate on `docs/ROADMAP.md` vs regenerate the legacy file — is
  repo-wide, outside unit 01's scope. `audit-docs` will keep flagging drift
  while both persist. Unit 01's in-scope duty (rows 01-03 consistency) is
  tracked as finding F1 in `review-findings.md`.
- **D4** (2026-12-22, correction leg 6) — F2 dispositioned `refuted` at
  fold step 0 (wrong citation, FOLD_PROCESS 0.4): the cited stale form
  never existed in `docs/ROADMAP.md` history (single row variant, PR link
  in the Status cell = prescribed end-state; line 45 is `## Conventions`);
  probable misread source = the Routes snapshot strip in
  `docs/workflow/REPOSITORY_STATE.md:131-135`. `REPOSITORY_STATE.md` was
  deliberately NOT touched: discovery facts stay frozen and the snapshot
  honestly mirrors `docs/fix/README.md`; unit 01 in-scope duty is the
  consolidated index + the legacy file (fix-now F1, folded 191bbc5).
  Classification of F2 untouched. Also recorded: `runner unit-doc validate`
  (canary 20261222.2) reports `ok:false — Half-migrated section: Objective`
  at HEAD and at reviewed head 762e314 (pre-existing; leg-5 records say
  validate ok — canary-skew suspect). Left to review attempt 2 to classify;
  the fold never fixes un-queued items.
- **D5** (2026-12-22, review leg 7 / attempt 2) — Both D4 items classified
  informational, non-blocking, owner scope: (1) REPOSITORY_STATE snapshot
  strips confirmed as F2's misread source (frozen file stays untouched, per
  D4); (2) `runner unit-doc validate` `ok:false — Half-migrated section:
  Objective` is pre-existing (`## Objective` since lane open; template shape
  uses `## Goal`) — the binding shape authorities stay green (phase-lint PASS
  4/4 fp 0c38152d…, scaffold-contract SCAFFOLD OK), and the canary validator
  (5.1.0-canary.20261222.2) exits 0 while reporting ok:false (exit-code/verdict
  skew). Rename-at-close-out rejected: churns the reviewed evidence chain for
  zero charter value; reshape belongs to the owner's runner-canary migration.
  Verdict APPROVED at attempt 2 of 3 — no attempt 3 (receipt:
  `review-findings.md` attempt-2 record; battery E26 in SPEC Log).

## Ask history

- Asked: none. The only design-tier candidate (stack choice) is
  authority-closed by the owner: issue #236 comment thread (clap-rs named with
  an alternatives table) and the 2026-12-22 Bun-eval verdict (`docs/LOGS.md`:
  "Roadmap units 01-03 stay Rust"). Re-asking would re-ask an answered question.

## Assumptions

- **A1** (assumed 2026-12-22) — Workspace at `rust/`, crate named `docparser`.
  Source: issue #236 body proposes this component name; no consumer exists
  yet, so renaming later is cheap. Correctable by the owner.
- **A2** — clap 4 (builder API — corrected 2026-12-22, leg 2: the P1 dependency
  pin E11 carries no derive feature, and main.rs uses the builder form;
  original "derive" assumption superseded), serde/serde_json for JSON,
  edition 2024. Exact versions are pinned in `rust/Cargo.toml` at P1 with the
  receipt recorded in the unit Log; a bump is a normal dependency PR.
- **A3** (assumed 2026-12-22) — Integration-test harness: `assert_cmd` +
  `predicates` dev-dependencies if spawn ergonomics demand it, else plain
  `std::process` in `tests/`. Decided at P2; either satisfies AC2/AC3.

## Residual promises

```text
residual-promise@1
surface | consumer | date | owner
docparser-cli | unit:02-rust-dot-cli | 2026-12-22 | unit-lane
docparser-cli | unit:03-rust-up-cli | 2026-12-22 | unit-lane
rust-workspace | unit:02-rust-dot-cli | 2026-12-22 | unit-lane
docs-index | unit:02-rust-dot-cli | 2026-12-22 | unit-lane
```

## Residual promise note

Every surface the unit lands resolves a named planned consumer (units 02/03)
— no `orphan` state is created.
