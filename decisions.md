# Decisions — 01-rust-tooling

Questions ledger (fm0, authoritative header — 11 columns: id | date | type | route
| question | blocks | search-receipt | options | decision | closed-by | scope).
No entry has been added since the block; no entry requires a Decision update.

```text
open-questions@1
header: open-questions@1
fields: Unit: 01-rust-tooling
        Open questions: 0
        Pending: none
        Route back: none
        Continuation: none
        Decision: none
questions:none — the request (unit pickup of a roadmap row), the tree (docs/features/ROADMAP.md row 01, scripts/core/src/docs.sh, scripts/core/src/install.sh), the forge (issue #236 body + owner comments naming clap-rs and the component split) and the owner's 2026-12-22 re-evaluation (docs/LOGS.md, commit 5bf4624) answer every question the SPEC needed; no design decision was pending at open time.
```

## Assumptions

- **A1** `(assumed 2026-12-22)` — Workspace at `rust/`, crate named
  `docparser`. Source: issue #236 body proposes this component name; no
  consumer exists yet, so renaming later is cheap. Correctable by the owner.
- **A2** `(assumed 2026-12-22)` — clap 4 with derive feature; serde/serde_json
  for the JSON output; edition 2024. Exact versions are pinned in
  `rust/Cargo.toml` at P1 (receipt recorded there); a version bump is a
  normal dependency PR.
- **A3** `(assumed 2026-12-22)` — Integration-test harness: `assert_cmd`+`predicates`
  dev-dependencies if spawn ergonomics demand it, else plain `std::process` in
  `tests/`. Decided at P2; either satisfies AC2/AC3.

## Ask history

- Asked: none. The lane's only potential design question (stack choice) is
  authority-closed by the owner: issue #236 comment thread (clap-rs named with
  alternatives table) and the 2026-12-22 Bun-eval verdict in `docs/LOGS.md`
  ("Roadmap units 01-03 stay Rust"). Re-asking would violate the never-re-ask rule.
- `Decide for me` recorded:
  - **D1** (2026-12-22) — `docparser` first, `dot-cli`/`up-cli` crates belong
    to units 02/03 respectively. Reason: `docs/ROADMAP.md` dependency column
    (02, 03 depend on 01) implies 01 owns the shared base; issue #236's
    component list names docparser as the parsing foundation. Alternatives
    considered: building all three crates in unit 01 (rejected — scope creep
    against the roadmap split). Discarded: none.
  - **D2** (2026-12-22) — Unit 01 delivers the tooling + parser without
    the bash-side wiring change (no `docopts` recipe removal, no `docs::parse`
    replacement). Reason: keeping the branch additive and independently
    mergeable; the removal sweep belongs to the units that land consumers
    (02/03). Scope: unit-only for 01; cross-unit consequence recorded in SPEC
    Context/Non-goals for 02/03 to pick up (retirements: docopts recipe,
    install.sh docopts/python-yq/crypto leg — retired by 02/03, not here).
