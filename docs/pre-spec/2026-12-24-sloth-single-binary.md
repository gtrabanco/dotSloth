# Pre-spec — 2026-12-24 — sloth-single-binary

```text
pre-spec@1
id | 2026-12-24-sloth-single-binary
request | "--from-issue #342"
shape | feature
elicitor | glm
implementer | glm
same-family | The operator runs a single GLM-family model tier; no second family was available to run elicitation. Recorded per the layer's degradation rule — the checklist was filled from provenance first, so only the questions below survived it, and they are routed to design.
questions | Q1 Q2 Q3 Q4 Q5
```

## Checklist rows

```text
pre-spec-row@1
field | user-scenario
value | A dotSloth user installs one binary and types `sloth dot <context> <script>`, `sloth up`, `sloth pbcopy`/`sloth pbpaste`, `sloth open <file|url>`, `sloth self-update` — no runtime shell-script dependencies for those subcommands; `DOT_SCRIPTS_DIR`/`DOT_UP_EXTENSIONS` configure script-discovery and up-targets; the script-discovery model stays 100% compatible.
provenance | request
receipt | issue #342 § Goal, § Subcommands, § Configuration, § Acceptance criteria
```

```text
pre-spec-row@1
field | non-goals
value | Bounded by the issue itself: no TUI (split-terminal up view, interactive dot browsing — "To be designed separately"), no secrets mechanism (Infisical etc. — "deferred for investigation"), discovery-contract redefinition stays out until defined. Lane additions: no native rewriting of `bin/up`'s update engine (roadmap row 03 #238 owns it), no release/distribution infrastructure (Homebrew/publishing — Future rows of units 01/02), fallback Bash bodies kept, `scripts/core/src/*.sh` content unchanged.
provenance | repository
receipt | issue #342 § Deferred; docs/features/ROADMAP.md row 03; docs/features/02-rust-dot-cli/SPEC.md § Non-goals + ## Future
```

```text
pre-spec-row@1
field | observation
value | Commands: `cargo test --locked` (tests-first batteries), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo build --locked --release`; sandbox parity batteries vs `bin/sloth`/`bin/{open,pbcopy,pbpaste}` oracles (SLOTH_PATH=$PWD); rename-into-place receipt for self-update; repo gate `./scripts/core/lint && ./scripts/core/static_analysis`; CI ubuntu slice green on the PR.
provenance | repository
receipt | CLAUDE.md Commands + Performance commands; docs/features/02-rust-dot-cli/SPEC.md AC battery pattern (E6–E18); issue #342 § Acceptance criteria
```

```text
pre-spec-row@1
field | lane-collision
value | none — `rust/crates/sloth-cli` (new tree), `bin/sloth`, `bin/{open,pbcopy,pbpaste}` and `bin/up` (delegation only) are unoccupied: batch-field sensors report no open PR and feature 02's relay is Complete with PR #344 merged; roadmap rows 04–12 are done/merged.
provenance | repository
receipt | docs/ROADMAP.md rows 01–13; `gh pr list --state open` → none; relay baton 02-rust-dot-cli State: Complete
```

```text
pre-spec-row@1
field | reversibility
value | reversible — the unit is additive-plus-fallback: new crate(s), shims that keep the legacy bodies as tested fallback paths; reverting the diff restores today's entrypoints byte-for-byte; no data/config migration involved.
provenance | repository
receipt | docs/features/02-rust-dot-cli/SPEC.md shim pattern (A3) reused; bin/sloth current body = the fallback body
```

## Open questions

The provenance search could not settle five questions; they route to the
design step's batched ask: Q1 stack (this tree's workspace is Rust — merged
unit 02 — so Rust is the recommended default, not a new decision), Q2 the
bundling target the owner named (bundle `scripts/`+`shell/` in the binary? —
"Preferred approach" but phrased as a preference, not an order), Q3 which
layers `DOT_SCRIPTS_DIR` overrides (replace-all vs first-searched), Q4 the
`DOT_UP_EXTENSIONS` binding given Bash's `up extensions` registration system
(the issue's name vs the tree's existing mechanism), and Q5 execution
transport for this unit (relay legs per the owner's standing units-01–03
instruction — but this unit is row 13, not 01–03).
