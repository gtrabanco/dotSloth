# Sources — 01-rust-tooling claim ledger

| id | claim | source | provenance | certainty |
|---|---|---|---|---|
| INV-001 | Roadmap row 01 is `rust-tooling`, migrate docpars/docopts to own Rust tooling, planned, no deps | `docs/features/ROADMAP.md:11`, mirrored to `docs/ROADMAP.md` this unit | repository | confirmed |
| INV-002 | The parser surface is `docopts`/`docpars` consumed via `docs::parse` | `scripts/core/src/docs.sh:83-107` | repository | confirmed |
| INV-003 | Every entry script routes through docs::parse unless IGNORE_DOCOPT/IGNORE_DOCPARS | `bin/dot:185-200`, `bin/sloth:36-46` | repository | confirmed |
| INV-004 | 32 scripts call `docs::parse` (`rg -l 'docs::parse' scripts | wc -l` = 32) | repo grep, 2026-12-22 | repository | confirmed |
| INV-005 | Usage grammar in scripts: short/long flags, `[-h \| --help]` alternatives, command words, `-h --help` style help lines | `scripts/shell/bash:10-17` | repository | confirmed |
| INV-006 | Install path requires cargo (docpars), plus docopts + python3-pip + python-yq for the other leg | `scripts/core/src/install.sh:57,73-74,112,131-132` | repository | confirmed |
| INV-007 | docpars depends on archived docopt.rs; owner documents abandonment + evaluated alternatives (clap-rs favored) | issue #236 comment 2026-07-03 (forge-read), issue body | repository (forge) | confirmed |
| INV-008 | Owner deferred features 01-03 with reopen trigger "when features 01-03 enter active planning"; deferral NOT cancellation | `docs/features/SHIP_DECISIONS.md` (Deferred features — rationale); issue #236 comment 2026-07-06 | repository | confirmed |
| INV-009 | 2026-12-22 owner re-evaluation: Bun 1.5 AOT+trim measured 19.4-77 MB binaries vs Rust 5-10 MB, 20-75 ms vs 2-5 ms startup; verdict "units 01-03 stay Rust" | `docs/LOGS.md:96-102` (fm0 manual entry, commit 5bf4624) | repository | confirmed |
| INV-010 | Issues #203/#204 (linked by the old roadmap row) are unrelated bug fix+PR; the real tracked issues are #236 (this unit), #237 (dot), #238 (up) — closed NOT_PLANNED pending reopen | `gh issue view 236` via forge-read (state NOT_PLANNED, reopen-comment 2026-07-06); `gh issue list` search | repository (forge) | confirmed |
| INV-011 | Unit-01 invocation now = owner picking up the deferred unit ("proceed with units 01-03 in Rust when picked up") | `docs/LOGS.md:102` (Next line) + session request `unit-lane 01` | owner answer | confirmed |
| INV-012 | clap 4 stable line is the target dependency family | issue #236 (clap-rs named as the choice); `Cargo.toml` pins exact version at P1 | repository + version-pinned doc (pin recorded at P1) | confirmed (family) |
| INV-013 | Workspace location/crate name `rust/` + `docparser` | issue #236 body proposes crate `docparser`; repo has no rust/ today (`rg -l -i rust|cargo` outside docs = recipes+install only) | repository + owner answer (issue body) | confirmed |
| INV-014 | Rust edition 2024 is current stable | toolchain check deferred to P1 (`rustc --version` receipt will pin it); `Cargo.toml` records the pin | model memory → verified at P1 | inferred |
| INV-015 | assert_cmd is the hedged integration-test harness; fall back to std::process if not needed | decision deferred to P2; not load-bearing for design | model memory | inferred |

### Notes

- INV-014/INV-015 are the only inferred rows; neither is expensive-to-undo
  (a Cargo.toml line / a dev-dependency), so neither earns an owner question.
- Tiering: INV-001..INV-013 tier 0 (provenance). INV-014/015 tier 2 defaults,
  dated assumptions A2/A3 in `decisions.md`.
- Precondition closure: operational prerequisites = Rust toolchain on dev/CI
  (checked at P1 with a version receipt; CI workflow addition is out of scope,
  unit builds locally — recorded in Deploy & rollback n/a note and SPEC scope),
  and the fixture scripts' usage text (exists: scripts/shell/bash:10-17,
  scripts/shell/zsh). No confirmed-absent prerequisite.
