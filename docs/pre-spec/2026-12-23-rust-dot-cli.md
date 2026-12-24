# Pre-spec — 2026-12-23 — rust-dot-cli

```text
pre-spec@1
id | 2026-12-23-rust-dot-cli
request | "02"
shape | feature
elicitor | glm
implementer | glm
same-family | The operator runs a single GLM-family model tier; no second family was available to run elicitation. Recorded per the layer's degradation rule — the checklist was filled from provenance first, so only one question survived it (Q1, below), and it is routed to design.
questions | Q1
```

## Checklist rows

```text
pre-spec-row@1
field | user-scenario
value | A dotSloth user types `dot <context> <script> [args…]` or one of `dot`'s built-ins (`-h/--help`, `-v/--version`, `-l/--latest`, `--prefix`, `self-update`/`update`, `async-update`, `shellenv`) in their shell; the Rust binary resolves the request identically to the current Bash `bin/dot` — parsing its own CLI robustly and dispatching to `SLOTH_PATH` scripts and core helpers.
provenance | repository
receipt | bin/dot:19-92 built-in dispatch; bin/dot:143-183 `<context> <script>` dispatch; bin/dot:44-48 `docs::parse` help
```

```text
pre-spec-row@1
field | non-goals
value | Bounded: `up` stays Bash (unit 03 owns it); no `docopts`/`docpars` removal beyond `bin/dot`'s own help path; no changes to user dotfiles' scripts; no release/distribution work (Homebrew, binary publishing); no `scripts/core/src/*.sh` rewrites other than what `bin/dot`'s replacement strictly requires.
provenance | repository
receipt | docs/ROADMAP.md row 03 (`rust-up-cli` depends on 01); docs/features/01-rust-tooling/SPEC.md § Non-goals + § Future cost
```

```text
pre-spec-row@1
field | observation
value | Commands: `cargo test` (red tests first), `dot --help`/`dot -v`/`dot --prefix`, `docparser parse`-based help rendering, `SLOTH_PATH=$PWD dot <context> <script>` dispatch smoke via bats or direct runs; repo gate `./scripts/core/lint && ./scripts/core/static_analysis`.
provenance | repository
receipt | rust/README.md § Build and test; docs/features/01-rust-tooling/SPEC.md AC3 pattern (command-verified receipts); CLAUDE.md Commands (gate)
```

```text
pre-spec-row@1
field | lane-collision
value | none — batch-scheduler surface free: no other unit occupies `rust/`, `bin/dot`, or `shell/*completions*`; deliverable siblings (04–12) are all `done` and merged.
provenance | repository
receipt | docs/ROADMAP.md § Features (rows 04-12 done); git worktree list (single lane for this unit); docs/features/01-rust-tooling/SPEC.md residual-promise@1 names unit 02 as planned consumer
```

```text
pre-spec-row@1
field | reversibility
value | Additive Rust crate + `bin/dot` wrapper swap; undone by reverting the branch diff (no data migration, no installer change). Reversible.
provenance | assumption
receipt | assumed 2026-12-23 — repository rule (ANY-02 default): Additive change, no data bearing surface
```

## Open question

```text
open-questions@1
id | date | type | question | blocks | search-receipt | options | route
Q1 | 2026-12-23 | open-question | Unit 02's CLI architecture: which dispatch shape does the Rust `dot` binary adopt — (A) Rust owns parsing + built-ins but execs into existing Bash core (shelling to `scripts/core/src/*.sh` / `docs::parse`), (B) full port of all Bash dependencies of `bin/dot` into Rust, or (C) hybrid thin-Rust-CLI + unchanged Bash body below `docs::parse`? | Nothing proceeds without it: it decides the crate boundary, how far `scripts/core` shrinks, and what AC the tests pin. Searched: bin/dot (full), rust/README.md (full — docparser contract), docs/features/01-rust-tooling/SPEC.md (§ Non-goals, § Future cost), scripts/core/src/docs.sh:83-107, dot.sh, sloth_update.sh, docs/ROADMAP.md, CLAUDE.md, ARCHITECTURE.md, issue #237 body (propose full Rust subcommands). | Option A — Rust front (clap parsing, JSON help via docparser, arg-triage) + exec into Bash core; keeps risk low, preserves all current behaviors, dependency on docparser contract. Option B — port `dot::list_scripts_path`, fzf-prompt, version check, docs::parse replacement to Rust, leaving Bash only for script execution; bigger diff, but kills the remaining docopts dependency in `dot`'s dispatch path fully. Option B-lite (recommended hybrid): Rust owns parsing (clap), built-ins (--help via docparser help render, -v/-l/--prefix via small Rust-side helpers), fzf-selection, script-path resolution and old-style-exec decision; Bash still executes the loaded target script through `docs::parse` (which still shells to docopts) — docopts removal is unit 03's declared cross-unit retirement sweep. | design
```

<!-- decisions land in docs/features/02-rust-dot-cli/decisions.md at design close -->
