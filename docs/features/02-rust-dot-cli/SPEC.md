# 02 — rust-dot-cli

> One-line: migrate the `dot` command from Bash to a Rust `dot-cli` crate —
> clap-rs parsing, docparser-based usage match in `dot`'s own dispatch path,
> and unchanged user-visible behavior (issue #237).

type: feature
scope: high
ac-hash: PENDING
roadmap_summary: Migrate command `dot` to a Rust dot-cli crate with clap-rs; bin/dot becomes a thin exec shim

<!-- provenance stamp: doc-provenance@1, written at doc creation by the lane
     (unit-lane). Field set owned by
     packages/agentic-workflow-schema/src/doc-provenance.ts. -->

```text
doc-provenance@1
written_by: agentic-workflow@5.1.0-canary.20261223.1
schema: @gtrabanco/agentic-workflow-schema@5.1.0-canary.20261223.1
format: unit-doc@2
grammars: {"findings-table":1,"log-kind":1,"obligations":1,"unit-doc":1}
created_by: {"tool":"pi-coding-agent 1.11.0","model":{"name":"GLM 5.3 Flash","version":"unlimited:z.ai/glm-5.3-flash"},"reasoning_effort":"xhigh"}
```

## Specs

**S1 — `dot` as a Rust CLI.**
> "Migrar el comando `dot` de Bash a Rust usando clap-rs" — roadmap row 02
> (`docs/ROADMAP.md`), the owner's verbatim ask in
> [#237](https://github.com/gtrabanco/dotSloth/issues/237). Scope: `dot`'s own
> dispatch surface — built-ins, context/script resolution, interactive picker,
> usage match for `dot`'s own path.

**S2 — Robust and fast parsing.**
> "Parsing de argumentos robusto y rápido … Rust con clap-rs proporciona
> parsing de alta performance" — #237 body. The crate's `--help`/error UX is
> clap-rendered; argv handling has no eval, no bash word splitting.

**S3 — Native autocompletion.**
> "Autocompletado nativo para bash/zsh/fish" — #237 body, realized as a
> clap-generated `dot completions --shell <preset>` subcommand (D5 keeps the
> existing shipped fallback completion scripts working).

**S4 — Binary without Bash-dependency for dot's own paths.**
> "Binario estático sin dependencias" — #237 body, D1/B boundary: `dot`'s own
> dispatch (built-ins, resolution, matching, picker, exec-vs-source decision)
> runs from the binary; deep Bash logic (update internals, sourced script
> docopt handling) is delegated, never ported, in this unit.

## Objective

Replace the 193-line Bash `bin/dot` with a Rust `dot-cli` crate (workspace
member at `rust/crates/dot-cli/`) that reproduces every observable behavior of
today's `dot` — version/latest/prefix/self-update/async-update/shellenv
built-ins, `-h` help rendering from `##?` blocks via the docparser library,
fzf-less fallback picker, `<context> <script>` resolution across
DOTFILES_PATH/SLOTH_PATH, auto `-h/-v`, and the legacy-exec vs source decision —
and leave `bin/dot` as a thin portable exec shim that prefers the binary and
falls back to the legacy inline path when the binary is absent. Add the CI
cargo build+test job that reproduces the workspace build (owner decision Q2/D3).

## Branch

`feat/02-rust-dot-cli` (created 2026-12-23 at a08bcb7, origin push recorded E1).

## Size

`M` — phased work (~600 lines Rust + tests + CI job + shim).
Artifact set: unit doc this file + tasks phasing in § Tasks (lane-conducted);
no separate PLAN/TASKS files for this unit lane (tasks are unit-doc-native).

## Dependencies

Hard: unit 01 `rust-tooling` (docparser crate, workspace) — **merged** PR #343
2026-12-22 (satisfied; INV-002, INV-025).
Soft: Rust toolchain >= edition-2024-capable (rustc 1.99.1 present, dev env).

## Context

`bin/dot` is dotSloth's main entry point (#237: "El comando `dot` es el entry
point principal del framework"). Its Bash implementation:
- resolves `SLOTH_PATH` by walking symlinks + env fallbacks,
- sources all core libraries through `_main.sh`,
- implements built-in dispatch + fzf picker + script resolution,
- relies on `docs::parse` → `docopts` (Python) that renders the user's own
  scripts' docopt blocks,
- re-decides exec vs source via content greps to support newer scripts used
  by older dotly installs.

Unit 01 landed the docparser crate (PR #343, merged) as the parsing
foundation both this unit and unit 03 consume. Issue #237 was reopened by the
owner's verdict to proceed with the Rust migration (unit 01's S3 trigger).

## Business goals

- A single, fast, statically-cast CLI binary as the framework's entry point,
  ready for native-distribution later (unit 01's `## Future` #1 owns the
  installer/distribution story).
- No **docopts/docpars** dependency in `dot`'s own dispatch path — the
  abandoned Python tooling stops being a hard requirement for the entry point
  (repo-wide retirement sweep stays a later unit's declared consequence).

## Technical goals

- One Rust crate (`dot-cli`) in the workspace at `rust/crates/dot-cli/`,
  consuming `docparser` as a path dependency, clap pinned to the workspace
  version.
- `bin/dot` reduced to a POSIX-compatible Bash shim with three-level lookup
  (workspace target dir → PATH → legacy inline fallback).
- CI gains a cargo build+test matrix job (ubuntu+macos) reproducing the
  workspace build (D3).
- Library surface for unit 03 (`up-cli`) to reuse: resolution + dispatch+
  matching helpers exposed from `dot-cli`'s lib target or a shared crate
  factor-out (A1's cheap-to-change boundary; decided at implementation).

## Scope

### In scope

- `rust/crates/dot-cli/` — new crate, bin + lib targets:
  - SLOTH_PATH resolution (env precedence + symlink-walk fallback;
    HOMEBREW_SLOTH/data-dir patch compat),
  - clap parsing for `dot`'s own surface (`-h/--help`, `-v/--version`,
    `-l/--latest`, `--prefix`, `self-update`/`update`, `async-update`,
    `shellenv`, `completions`),
  - docparser-library usage match for `dot`'s own `##?` block (help render +
    unknown-arg triage),
  - no-arg/1-arg fzf picker (spawning `fzf` with the same preview pipeline),
  - `<context> <script>` resolution (DOTFILES first, SLOTH second),
  - legacy-exec vs source decision (constant greps, A4),
  - delegation to `${SLOTH_PATH}/bin/dot core …` for update/shellenv
    (documented in rust/README.md),
  - `dot completions --shell bash|zsh|fish|power-shell|elvish` clap-generated
    completion emit (S3),
  - JSON-agnostic CLI: human output only; every command-mapped exit code
    identical to Bash `bin/dot` today.
- `bin/dot` — thin exec shim: binary lookup, `exec` with original argv,
  legacy inline fallback (A3).
- `rust/README.md` — CLI contract + workspace doc update for dot-cli.
- `.github/workflows/ci.yml` — cargo build+test matrix job (D3; tier signal
  `ci` named by the verdict below).
- `docs/ROADMAP.md` — row 02 status transitions (planned → in-progress at
  lane open; done on PR).
- Unit doc set: `docs/features/02-rust-dot-cli/` (this file, decisions.md,
  sources.md) and the pre-spec under docs/pre-spec/.

### Out of scope / non-goals

- Migrating `bin/up` to Rust (unit 03 owns it).
- Removing docopts/docpars recipes and installer legs (repo-wide sweep; later
  unit; only `dot`'s own help path stops using docopts — by construction: the
  Rust binary never shells to docopts).
- Porting deep sloth-update semantics (pinning, migrations, async chain) into
  Rust (D2).
- Release/distribution (Homebrew formula, binary publishing, installer
  changes — D4; unit 01 Future #1).
- Replacing shipped completion scripts in `shell/{bash,zsh}/completions/`
  (D5 keeps them; per-user regeneration documented in README).
- Changes to `scripts/core/src/*.sh` other than what the shim requires
  (`bin/dot` only).
- Any change to the visible CLI of `dot` (criterion AC1: command-for-command
  identical, including exit codes, for all built-ins covered by tests).

## Architecture impact

Per `docs/architecture/ARCHITECTURE.md` (command-dispatch modular monolith):
the `dot` entry point moves from Bash to a workspace-native binary behind the
same `bin/dot` launch surface; the Bash core (`scripts/core/src/*`) stays the
implementation layer for everything below `dot`'s dispatch decision.
Invariants (bound in this unit, holding at test level):
- crate never re-implements library logic it delegates to Bash (`_main.sh`,
  `sloth_update.sh`, loader) — delegation contract is README-documented;
- `bin/dot` shim stays POSIX-bash-compatible (repo hard rule; `shellcheck`
  clean);
- fallback shim path byte-preserves today's inline behavior (A3), keeping the
  change reversible by building/not-building the workspace.
No cross-layer dependency direction introduced: `dot-cli` consumes only
workspace crates (`docparser`) and subprocesses; no Bash→Rust call back except
the shim's exec.

## Design

Resolved in `decisions.md` (D1–D5) and `sources.md` (INV-001…INV-026; closure
notes there). Vector summary:
- **Crate layout**: `rust/crates/dot-cli/{Cargo.toml,src/{main.rs,cli.rs,
  resolve.rs,dispatch.rs,match_usage.rs},tests/}`; lib exposes
  `resolve_sloth_path()`, `resolve_script()`, `decide_exec_mode()`,
  `match_dot_usage()` — unit 03 consumes these (residual promise).
- **Shim contract**: `bin/dot` keeps `set -euo pipefail`; resolves SLOTH_PATH
  present behavior (same env precedence as today's head); binary lookup;
  `exec "<bin>" "$@"` (sets no new env); fallback exec of the legacy path
  (present inline body) when no binary found — behavior-identical diff when
  binary absent.
- **Help rendering**: `dot -h` reads `bin/dot`'s own `##?` block from the
  shipped `bin/dot` file (docparser lib) and renders it the way today's
  `docs::parse_docopt` does (green backtick spans, `$0`→`SCRIPT_NAME`
  substitution) — this preserves byte-level help parity with Bash; when
  rendering needs differ, clap-only help is not emitted (parity AC).
- **Built-ins parity**: `-v` runs `git -C $SLOTH_PATH describe --tags
  --abbrev=0` (or brew list variants per HOMEBREW_SLOTH — INV-013/-024);
  `-l` runs `git::remote_latest_tag_version`-equivalent subprocess; `--prefix`
  echoes SLOTH_PATH; update/shellenv delegated per D2.
- **fzf picker**: no-arg/1-arg argv reuses files-found list (same find
  invocation semantics as `dot::list_scripts_path`), spawns `fzf` only when
  `command -v fzf` succeeds (`bin/dot:95` guard parity), preview re-invokes
  `<bin> <context> <script> --help` (INV-004), + selected script then free-
  form stdin args appended (INV-004).
- **Exec-vs-source**: constant-string greps (FORCE_LEGACY_EXECUTION,
  `^docs::parse`, `_main.sh` paths) over the script file, byte-equal to
  A4's grep set; the pre-existing `IGNORE_DOCOPT` OR-semantics disposal bug
  (`bin/dot:184-185`) is reproduced as-is (bug-for-bug parity in dot's own
  path; fixing it belongs to a dedicated unit — ## Future row).
- **Completions**: clap's `generate` for bash/zsh/fish/powershell/elvish via
  a `completions` subcommand (S3; shipped scripts stay, D5).

## Decisions to confirm

All confirmed. D1 (owner, B-full-port), D2/D4/D5 (decide-for-me, recorded
with reasons), D3 (owner, CI in-unit). See `decisions.md` Q&A history.

## Acceptance criteria

- AC1 — Built-in parity battery: for `SLOTH_PATH=$PWD` setup, the Rust binary
  reproduces today's `bin/dot` outputs and exit codes for `dot -v`,
  `dot -l`, `dot --prefix`, `dot shellenv`, and `dot -h` on the same
  environment (git-present sandbox). Command-verified in the unit Log; any
  divergence is a test failure, not a release note.
- AC2 — `<context> <script>` dispatch parity: given a sandbox dotfiles tree,
  `dot <ctx> <script>` resolves dotfiles-first-then-core (INV-022), prints the
  same `doesn't exist` error + exit 1 on missing script, and executes the
  target script with identical argv forwarding (INV-005/-006: bash script
  contains docs::parse marker → legacy exec; clean modern script → docopt
  match then source, using docparser lib; both verified in the sandbox).
- AC3 — Help parity: `dot -h` renders the `##?` block content equivalently to
  today's `docs::parse_docopt` (same text; backtick-span highlighting
  preserved as plain-text fallback when stdout is not a TTY). Command-verified.
- AC4 — Picker behavior: `dot` with no args in a sandbox tree — with `fzf`
  absent — errors with the same "fzf not found"/empty-selection semantics as
  `bin/dot:94-112` (no fzf → return 1 → falls through to today's exact
  fallback behavior); with a stubbornly empty selection, exits the same way.
  Command-verified in unit Log.
- AC5 — Shim fallback: with no built binary on the lookup paths, `bin/dot`
  still serves every built-in exactly as today (A3 preserved by construction;
  command-verified battery on the same built attribute incl. `-v`, `--prefix`,
  `-h`).
- AC6 — CI: `.github/workflows/ci.yml` gains a cargo build+test job (both
  ubuntu+macos matrix) that installs Rust, builds the workspace, and runs
  `cargo test` green on a docparser+dot-cli workspace (verified by the CI run
  on the PR; local equivalences recorded in the Log).
- AC7 — Workspace health: `cargo test` (workspace) green; `cargo fmt --check`
  green; `cargo clippy --all-targets -- -D warnings` green; `cargo build
  --release` produces `dot-cli` binary (unit Log receipts).
- AC8 — Repo gate: `./scripts/core/lint` and `./scripts/core/static_analysis`
  exit 0 on the branch (shim included in the scanned shell tree).
- AC9 — `dot completions --shell bash` outputs a parseable completion script;
  at minimum exit 0 with non-empty stdout for `--shell bash` and `--shell zsh`
  (S3/D5; fish verify parity optional-local).
- AC10 — Update delegation: `dot self-update` and `dot async-update` produce
  the same subprocess handoff as today (`${SLOTH_PATH}/bin/dot core update
  [--async]`) — verified by command-trace receipt in the Log (subprocess
  argv equality), not by behavioral update run (update state machines
  untouched, D2).

Frozen at design: the section's SHA-256 is recorded in frontmatter as
`ac-hash` (computed at triage; see Log E4).

## Testing requirements

- Unit tests: resolution (`resolve.rs`), exec-mode decides (`dispatch.rs`),
  usage matching (`match_usage.rs`) — rust `cargo test` in-crate.
- Integration tests (AC1/AC2/AC4/AC5/AC9): `assert_cmd` spawn batteries
  against a fixture sandbox tree (copied `bin/dot`, fixture dotfiles tree
  under `tests/fixtures/` inherited alongside dotparser-style patterns from
  unit 01's fixture discipline).
- Parity battery is a Rust integration test (same env both paths, byte-compare
  stdout).
- Repository gate (`./scripts/core/lint && ./scripts/core/static_analysis`)
  must stay green — the shim is the only shell file this unit touches.
- All tests live in-rust except the gate; no bats tests added for dot itself
  (its Bash replacement removes the surface bats tests would target; the
  sandbox replaced battery in-crate is the affected layer).

## Dev scenarios

| Scenario | Reproduces | Mechanism it drives |
|---|---|---|
| dot:builtins | `-v`/`-l`/`--prefix`/`shellenv`/`-h` in a git-present sandbox | assert_cmd battery, SLOTH_PATH=$PWD |
| dot:dispatch-exists | `dot core lint` (a core script with docs::parse marker) from a sandbox | argv forwarding + legacy-exec branch, in-crate exec mode |
| dot:dispatch-modern | a fixture modern script (no docs::parse markers) matched via docparser then sourced in a bash child process | docparser match, sourcing via bash -c bridge |
| dot:script-missing | `dot ghost-context ghost-script` | `doesn't exist` error + exit 1 |
| dot:no-args-no-fzf | empty PATH fzf, no-args invocation | guard parity (no fzf → today's fallback semantics) |
| dot:shim-fallback | binary absent lookup paths | A3, byte-identical legacy behavior |
| dot:shim-binary | binary present lookup paths | exec with original argv |
| dot:completions | `dot completions --shell bash|zsh` | exit 0 non-empty stdout |
| dot:ci-cargo | PR CI run green | cargo build+test matrix (AC6) |

## Phases

- P1 — Workspace + scaffold + CI job: add `dot-cli` crate skeleton (bin+lib
  targets, clap workspace dep wired), fixture sandbox tree, write resolution
  tests FIRST (red), implement `resolve.rs` to green, and land the cargo CI
  job in `.github/workflows/ci.yml` (D3)
  (validator: `cargo test` in `rust/` exits 0 incl. red→green resolve tests; CI
  job present in the workflow file)
  (Implements: S1, S2, S4)
  - Relevant files: rust/Cargo.toml, rust/crates/dot-cli/**, .github/workflows/ci.yml
- P2 — Built-ins + usage match: `-v`/`-l`/`--prefix`/`shellenv`/update-delegation
  clap built-ins with subprocess parity; `dot -h` rendered through the
  docparser library using `bin/dot`'s own `##?` block; tests-first batteries
  (red) then implementation (green); update rust/README.md with the dot-cli CLI
  contract
  (validator: builtins battery + help parity test green; README updated)
  (Implements: S1, S2)
  - Relevant files: rust/crates/dot-cli/**, rust/README.md
- P3 — Dispatch core: `<context> <script>` resolution, picker, exec-vs-source
  decision, argv forwarding, missing-script error; tests-first (red) then
  green (validator: dispatch battery including dot:dispatch-modern sandbox)
  (Implements: S1, S2, S4)
  - Relevant files: rust/crates/dot-cli/**
- P4 — Shim + completion emit: `bin/dot` thin exec shim (3-level lookup, A3),
  `dot completions` subcommand (S3), fmt+clippy hardening, integration
  batteries for AC5/AC9
  (validator: shim batteries + `cargo clippy --all-targets -- -D warnings`
  exit 0; `./scripts/core/lint && ./scripts/core/static_analysis` exit 0)
  (Implements: S1, S3, S4)
  - Relevant files: bin/dot, rust/crates/dot-cli/**
- P5 — PR: open against main with `Closes #237`, green gate + green CI;
  roadmap row 02 → done
  (validator: `./scripts/core/lint && ./scripts/core/static_analysis` exit 0;
  CI run green on PR)
  (Implements: S1, S2, S3, S4)
  - Relevant files: docs/features/02-rust-dot-cli/SPEC.md, docs/ROADMAP.md

## Deploy & rollback

n/a — merging is enough (no installer change; the shim's fallback keeps
non-built workspaces on the old path by construction, A3/D4).

## Open questions / risks

- RESOLVED Q1 (2026-12-23): architecture B-full-port — see decisions.md D1.
- RESOLVED Q2 (2026-12-23): CI cargo job lands in this unit (D3).
- Risk: help-render parity byte nuances (backtick highlighting regex across
  docparser's JSON output) — mitigated by docker-free local byte-compare tests;
  if exact parity is untestable on non-TTY, AC3 degrades to text-equality with
  the strip-ANSI comparison pinned in the Log (recorded, never silent).
- Risk: CI macOS cargo job queue (unit 01's hosted-capacity cancellations) —
  ubuntu matrix is the gate-verifying slice; macos job included, cancellations
  do not block (E22-precedent receipt pattern from unit 01's PR).

## Deliverables

- `rust/crates/dot-cli/` (bin + lib, tests, fixtures)
- `bin/dot` shim + preserved inline legacy body
- `rust/README.md` dot-cli contract section
- `.github/workflows/ci.yml` cargo job
- `docs/ROADMAP.md` row 02 transitions + this unit folder

## Post-merge next feature

Unit 03 `rust-up-cli` (roadmap row 03, depends on 01 — 02 unblocks it
practically since it reuses dot-cli's resolution/dispatch helpers).
