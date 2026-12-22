# Sources — 01-rust-tooling claim ledger

| id | claim | source | provenance | certainty |
|---|---|---|---|---|
| INV-001 | Roadmap row 01 is `rust-tooling`: migrate docpars/docopts to own Rust tooling; status planned→in-progress at lane open; no deps | `docs/ROADMAP.md` § Features row 01 (mirrored from legacy `docs/features/ROADMAP.md:11` this unit) | repository | confirmed |
| INV-002 | The parsing surface is `docopts`/`docpars`, consumed through `docs::parse` | `scripts/core/src/docs.sh:83-107` | repository | confirmed |
| INV-003 | Entry points route through docs::parse unless IGNORE_DOCOPT/IGNORE_DOCPARS | `bin/dot:185-200`, `bin/sloth:36-46` | repository | confirmed |
| INV-004 | 32 scripts call `docs::parse` | `rg -l 'docs::parse' scripts \| wc -l` = 32 (run 2026-12-22) | repository | confirmed |
| INV-005 | Usage grammar in scripts: short/long flags, bracketed alternatives `[-h \| --help]`, command words | `scripts/shell/bash:10-17` | repository | confirmed |
| INV-006 | Install path requires cargo (docpars) and docopts + python3-pip + python-yq | `scripts/core/src/install.sh:57,73-74,112,131-132` | repository | confirmed |
| INV-007 | docpars depends on archived docopt.rs; owner evaluated alternatives and favors clap-rs | issue #236 body + owner comment 2026-07-03 (forge-read) | repository (forge) | confirmed |
| INV-008 | Owner deferred features 01-03 (not cancelled) with reopen trigger "when features 01-03 enter active planning" | `docs/features/SHIP_DECISIONS.md` § Deferred features; issue #236 owner comment 2026-07-06 | repository | confirmed |
| INV-009 | 2026-12-22 owner re-evaluation: Bun 1.5 AOT+trim measured 19.4-77 MB vs Rust 5-10 MB binaries, 20-75 ms vs 2-5 ms startup; verdict "units 01-03 stay Rust" | `docs/LOGS.md:96-102` (fm0 manual entry, commit 5bf4624) | repository | confirmed |
| INV-010 | Old roadmap links (#203/#204, #205-#208) are unrelated bugfix issues/PRs; real tracked issues are #236 (this unit), #237, #238 — closed NOT_PLANNED pending reopen | forge-read issue 203 / pr 204 (2026-12-22); `gh issue list --search rust in:title` | repository (forge) | confirmed |
| INV-011 | This unit invocation = owner picking up the deferred unit | `docs/LOGS.md:102` ("proceed with roadmap units 01-03 in Rust when picked up") + session request `unit-lane 01` | owner answer | confirmed |
| INV-012 | clap 4 family is the CLI dependency | issue #236 (clap-rs named); exact version pinned in `rust/Cargo.toml` at P1 | repository + version-pinned doc (pin recorded at P1) | confirmed (family) |
| INV-013 | Workspace at `rust/`, crate `docparser` | issue #236 body proposes the component; no `rust/` exists in tree (`rg -l -i 'rust\|cargo'` outside docs = recipes + install only) | repository | confirmed |
| INV-014 | Rust edition 2024 is current stable at pickup | pin verified at P1 with `rustc --version` receipt in `rust/Cargo.toml` | model memory → verified at P1 | inferred |
| INV-015 | Integration tests via `assert_cmd`+`predicates`, else `std::process` | decided at P2; not load-bearing | model memory | inferred |

### Notes

- INV-014/INV-015 are the only inferred rows; neither is expensive-to-undo
  (a Cargo.toml line / a dev-dependency), so neither earns an owner question.
- Tiering: INV-001..INV-013 tier 0 (provenance). INV-014/015 tier 2 defaults,
  dated assumptions A2/A3 in `decisions.md`.
- Precondition closure: operational prerequisites = Rust toolchain on the dev
  environment (P1 receipt: `rustc --version` recorded in Log) and the fixture
  scripts' usage text (exists: `scripts/shell/bash:10-17`,
  `scripts/shell/zsh`). No confirmed-absent prerequisite.
- Three-direction closure — backward: owner stack verdict + deferral rationale
  bind the design; sideways: units 02/03 are the consumers (dependency column);
  forward: only documented promise coined is the `docparser parse` CLI
  contract, delivered + documented in `rust/README.md` at P2 (not a prose
  promise).
