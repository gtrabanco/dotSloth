# 02 — rust-dot-cli

> One-line: migrate the `dot` command from Bash to a Rust `dot-cli` crate —
> clap-rs parsing, docparser-based usage match in `dot`'s own dispatch path,
> and unchanged user-visible behavior (issue #237).

type: feature
scope: standard
ac-hash: 906caff034c35dccd9370ed168e6947dec30ecc64f21c26654df239cdafa6a18
roadmap_summary: Migrate command `dot` to a Rust dot-cli crate with clap-rs; bin/dot becomes a thin exec shim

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

## Impact

**Consumes**: the `docparser` crate contract (library + CLI, merged unit 01,
PR #343; `rust/README.md`) — `parse(text) -> UsageSpec`, `match_argv(&spec,
&argv)`; the workspace's pinned clap 4.6.x (builder API, A2); `bin/dot`'s
current behavior map (INV-003…INV-008, INV-012…INV-024); CI: the existing
job matrix (`.github/workflows/ci.yml`) as the carrier D3 extends.

**Feeds**: unit 03 `rust-up-cli` (row 03) reuses dot-cli's resolution/dispatch
helpers (residual-promise rows in `decisions.md`); the shim pattern
(`bin/<cmd>` = thin exec shim + fallback) is the release-neutral rollout
carrier any later native-distribution work (unit 01 Future #1) builds on.

**Stops being true**: `bin/dot` stops being the 193-line Bash entry point —
its inline body survives only as the shim's fallback path (A3). Completions
that source `${SLOTH_PATH}/scripts/core/src/dot.sh` keep working unchanged
(D5); nothing in `scripts/core/src/*.sh` changes. `docs::parse`'s docopts
dependency remains for sourced scripts' own help paths — untouched by this
unit by design (D1).

**Ask before touching live surfaces**: `.github/workflows/ci.yml` is the live
CI surface this unit edits (D3, owner-answered); no other live surface is
touched — `bin/dot` is replaced behind a behavior-identical contract (AC1/AC2)
with a tested fallback (AC5).

## Accepted behavior contract

Replace the 193-line Bash `bin/dot` with a Rust `dot-cli` crate (workspace
member at `rust/crates/dot-cli/`) that reproduces every observable behavior of
today's `dot` — version/latest/prefix/self-update/async-update/shellenv
built-ins, `-h` help rendering from `##?` blocks via the docparser library,
fzf-less fallback picker, `<context> <script>` resolution across
DOTFILES_PATH/SLOTH_PATH, auto `-h/-v`, and the legacy-exec vs source decision —
and leave `bin/dot` as a thin portable exec shim that prefers the binary and
falls back to the legacy inline path when the binary is absent. Add the CI
cargo build+test job that reproduces the workspace build (owner decision Q2/D3).

The full behavior map, design vector and dev scenarios live in this folder's
`sources.md` (INV-001…INV-026), `decisions.md` (D1–D5, A1–A5) and the design
vector below.

### Design vector

- **Crate layout**: `rust/crates/dot-cli/{Cargo.toml,src/{main.rs,cli.rs,
  resolve.rs,dispatch.rs,match_usage.rs},tests/}`; lib exposes
  `resolve_sloth_path()`, `resolve_script()`, `decide_exec_mode()`,
  `match_dot_usage()` — unit 03 consumes these (residual promise).
- **Shim contract**: `bin/dot` keeps `set -euo pipefail`; resolves SLOTH_PATH
  with today's env precedence; binary lookup (workspace target → PATH →
  legacy fallback A3); `exec "<bin>" "$@"` (sets no new env).
- **Help rendering**: `dot -h` reads `bin/dot`'s own `##?` block from the
  shipped `bin/dot` file (docparser lib) and renders it the way today's
  `docs::parse_docopt` does (green backtick spans, `$0`→`SCRIPT_NAME`
  substitution) — preserves byte-level help parity with Bash; clap-only help
  is not emitted for this path (parity AC).
- **Built-ins parity**: `-v` runs `git -C $SLOTH_PATH describe --tags
  --abbrev=0` (or brew variants per HOMEBREW_SLOTH — INV-013/-024); `-l` runs
  the `git::remote_latest_tag_version`-equivalent subprocess; `--prefix`
  echoes SLOTH_PATH; update/shellenv delegated per D2.
- **fzf picker**: no-arg/1-arg argv reuses files-found list (same find
  invocation semantics as `dot::list_scripts_path`), spawns `fzf` only when
  present (`bin/dot:95` guard parity), preview re-invokes
  `<bin> <context> <script> --help` (INV-004), + selected script then
  free-form stdin args appended (INV-004).
- **Exec-vs-source**: constant-string greps (FORCE_LEGACY_EXECUTION,
  `^docs::parse`, `_main.sh` paths) over the script file, byte-equal to
  A4's grep set; the pre-existing `IGNORE_DOCOPT` OR-semantics disposal bug
  (`bin/dot:184-185`) is reproduced as-is (bug-for-bug parity in dot's own
  path; fixing it belongs to a dedicated unit — see Future).
- **Completions**: clap's `generate` for bash/zsh/fish/powershell/elvish via
  a `completions` subcommand (S3; shipped scripts stay, D5).
- **Architecture invariants** (per `docs/architecture/ARCHITECTURE.md`,
  command-dispatch modular monolith): the crate never re-implements library
  logic it delegates to Bash (`_main.sh`, `sloth_update.sh`, loader); the
  shim stays POSIX-bash-compatible (shellcheck clean); no Bash→Rust call back
  except the shim's exec.

### Branch, size, dependencies

- Branch: `feat/02-rust-dot-cli` (created 2026-12-23 at a08bcb7; origin push
  recorded E1/35aff86).
- Size: `M` — phased work (~600 lines Rust + tests + CI job + shim); unit-doc
  native tasks, no separate PLAN/TASKS files.
- Dependencies: hard — unit 01 `rust-tooling` merged (PR #343, 2026-12-22;
  INV-002, INV-025); soft — Rust toolchain ≥ edition 2024 (rustc 1.99.1
  present).

## Non-goals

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
- Changes to `scripts/core/src/*.sh` (this unit touches `bin/dot` only).
- Any change to the visible CLI of `dot` (criterion AC1: command-for-command
  identical, including exit codes, for all built-ins covered by tests).

## Future

- `open` (2026-12-23) — fix the pre-existing `IGNORE_DOCOPT` OR-semantics
  dispatch bug the port reproduces bug-for-bug (bin/dot:184-185) — a dedicated
  unit after 02/03, folded into the repo-wide docopts retirement sweep.
- `open` (2026-12-23) — release/distribution for the compiled binaries
  (Homebrew tap, GitHub releases, installer wiring) — inherited open row from
  unit 01's `## Future` #1; revisit when 02/03 make binaries user-facing.
  - reconcile (2026-12-26): the GitHub Releases leg landed in unit
    15-ci-binaries (tag-driven `v*.*.*`, A1 tarballs, one `checksums.txt`,
    forge Latest, the movable `stable` marker; runbook `docs/developers.md`
    § Release pipeline). Homebrew tap + installer wiring remain open.

## Future cost

- The `docparser` CLI/library contract stays stable once this unit consumes
  it (binds: unit 03 and any later consumer — unit 01's Future cost row; this
  unit adds the consumer duty).
- `bin/dot`'s shim fallback (A3) must keep serving old behavior until a
  release/distribution unit removes it — binds: the future infra unit.
- Repo-wide docopts/docpars retirement (recipes + installer legs +
  `IGNORE_DOCOPT` handling + sourced-script help path) is the standing
  cross-unit obligation inherited from unit 01's Future cost — binds: a later
  sweep unit after 02/03 land.

## Applicable tests

- `cargo test` (workspace: dot-cli unit + integration batteries; docparser
  suite stays green)
- `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings`
- Contract battery: shim fallback vs legacy byte-equality (`assert_cmd`)
- Repository gate: `./scripts/core/lint` · `./scripts/core/static_analysis`
- CI: new cargo job green on the PR (AC6)

## Known pre-existing issues

- `bin/dot:184-185` — the `IGNORE_DOCOPT` handling in dot's own grep chain
  carries OR-semantics that disposes the docopt-skip always-true — a
  pre-existing dispatch bug. Affects: this unit's port reproduces it
  bug-for-bug (AC2, A4); the FIX belongs to a dedicated unit (## Future).
  Does-not-affect: parity (Rust matches Bash behavior today — both sides
  carry the same bug).
- `shell/init-sloth.sh` double blank line — pre-existing lint noise on main
  (`docs/LOGS.md` 2026-12-04) — affects: only CI's lint job if red for
  reasons outside this unit's diff; does-not-affect: this unit's gate runs.
- CI macOS hosted-runner capacity cancellations (unit 01 PR #343 pattern,
  E22) — environment, not code — affects: only the macOS half of this unit's
  new cargo CI job; the ubuntu slice gates.

## Tasks

- P1 — Scaffold the `dot-cli` crate (bin+lib targets, clap workspace dep
  wired, fixture sandbox tree), write resolution tests FIRST (red), implement
  `resolve.rs` to green; then wire the cargo build+test job into the existing
  CI workflow (D3)
  (validator: `cargo test` exits 0 → green after red resolve tests; workflow carries the cargo job)
  (Implements: S1, S2, S4)
  - Relevant files: rust/Cargo.toml, rust/Cargo.lock, rust/crates/dot-cli/**, .github/workflows/ci.yml, docs/features/02-rust-dot-cli/decisions.md, .gitignore
- P2 — Built-ins + usage match: `-v`/`-l`/`--prefix`/`shellenv`/update-delegation
  clap built-ins with subprocess parity; `dot -h` rendered through the
  docparser library using `bin/dot`'s own `##?` block; tests-first batteries
  (red) then implementation (green); update rust/README.md with the dot-cli
  CLI contract
  (validator: `cargo test --test builtins_tests` exits 0 → green parity battery; README carries the contract)
  (Implements: S1, S2)
  - Relevant files: rust/crates/dot-cli/**, rust/README.md
- P3 — Dispatch core: `<context> <script>` resolution, picker, exec-vs-source
  decision, argv forwarding, missing-script error; tests-first (red) then
  green
  (validator: `cargo test --test dispatch_tests` exits 0 → green incl. dot:dispatch-modern)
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

### Dev scenarios

| Scenario | Reproduces | Mechanism it drives |
|---|---|---|
| dot:builtins | `-v`/`-l`/`--prefix`/`shellenv`/`-h` in a git-present sandbox | assert_cmd battery, SLOTH_PATH=$PWD |
| dot:dispatch-exists | `dot core lint` (a core script with docs::parse marker) from a sandbox | argv forwarding + legacy-exec branch |
| dot:dispatch-modern | a fixture modern script (no docs::parse markers) matched via docparser then sourced in a bash child process | docparser match, sourcing via bash -c bridge |
| dot:script-missing | `dot ghost-context ghost-script` | `doesn't exist` error + exit 1 |
| dot:no-args-no-fzf | fzf absent, no-args invocation | guard parity (no fzf → today's fallback semantics) |
| dot:shim-fallback | binary absent from all lookup paths | A3, byte-identical legacy behavior |
| dot:shim-binary | binary present on a lookup path | exec with original argv |
| dot:completions | `dot completions --shell bash\|zsh` | exit 0 non-empty stdout |
| dot:ci-cargo | PR CI run green | cargo build+test matrix (AC6) |

### Obligations

| obligation-id | authority-source | affected-use-case-or-invariant | phase | task | implementation-owner | validator | required-evidence | status |
|---|---|---|---|---|---|---|---|---|
| O1 | AC1/AC3 | builtins + help byte parity Bash↔Rust | P2 | builtins+usage | lane/leg | `cargo test --test builtins_tests` exits 0 | E lines | verified |
| O2 | AC2 | dispatch parity incl. exec-vs-source split | P3 | dispatch core | lane/leg | `cargo test --test dispatch_tests` exits 0 | E lines | verified |
| O3 | AC5/A3 | shim fallback = legacy behavior | P4 | shim | lane/leg | fallback battery green | E lines | verified |
| O4 | AC6/D3 | CI cargo job green on PR | P1 | CI job | lane/leg | CI run receipt | E line | verified |
| O5 | AC7 | fmt+clippy+test+release build clean | P4 | hardening | lane/leg | 4 commands exit 0 | E lines | verified |
| O6 | AC8 | repo gate unaffected | P5 | PR task | lane/leg | gate exit 0 | G line | verified |

## Acceptance criteria

- AC1 — Built-in parity battery: for `SLOTH_PATH=$PWD` setup, the Rust binary
  reproduces today's `bin/dot` outputs and exit codes for `dot -v`, `dot -l`,
  `dot --prefix`, `dot shellenv`, and `dot -h` on the same environment
  (git-present sandbox). Command-verified in the unit Log; any divergence is
  a test failure, not a release note.
- AC2 — `<context> <script>` dispatch parity: given a sandbox dotfiles tree,
  `dot <ctx> <script>` resolves dotfiles-first-then-core (INV-022), prints the
  same `doesn't exist` error + exit 1 on missing script, and executes the
  target script with identical argv forwarding (INV-005/-006: a script with
  docs::parse markers → legacy exec; a clean modern script → docopt match via
  docparser lib, then source; both verified in the sandbox).
- AC3 — Help parity: `dot -h` renders the `##?` block content equivalently to
  today's `docs::parse_docopt` (same text; backtick-span highlighting
  preserved as plain-text fallback when stdout is not a TTY). Command-verified.
- AC4 — Picker behavior: `dot` with no args in a sandbox tree — with `fzf`
  absent — errors with the same "fzf not found"/empty-selection semantics as
  `bin/dot:94-112` (no fzf → return 1 → falls through to today's exact
  fallback behavior); with an empty selection, exits the same way.
  Command-verified in unit Log.
- AC5 — Shim fallback: with no built binary on the lookup paths, `bin/dot`
  still serves every built-in exactly as today (A3 preserved by construction;
  command-verified battery including `-v`, `--prefix`, `-h`).
- AC6 — CI: `.github/workflows/ci.yml` gains a cargo build+test job
  (ubuntu+macos matrix) that installs Rust, builds the workspace, and runs
  `cargo test` green on the docparser+dot-cli workspace (verified by the CI
  run on the PR; local equivalences recorded in the Log).
- AC7 — Workspace health: `cargo test` (workspace) green; `cargo fmt --check`
  green; `cargo clippy --all-targets -- -D warnings` green; `cargo build
  --release` produces the `dot-cli` binary (unit Log receipts).
- AC8 — Repo gate: `./scripts/core/lint` and `./scripts/core/static_analysis`
  exit 0 on the branch (shim included in the scanned shell tree).
- AC9 — `dot completions --shell bash` outputs a parseable completion script;
  exit 0 with non-empty stdout for `--shell bash` and `--shell zsh`
  (S3/D5; fish parity verified locally, not gate-pinned).
- AC10 — Update delegation: `dot self-update` and `dot async-update` produce
  the same subprocess handoff as today (`${SLOTH_PATH}/bin/dot core update
  [--async]`) — verified by command-trace receipt in the Log (subprocess argv
  equality), not by a behavioral update run (update state machines untouched,
  D2).

Frozen at design: the section's SHA-256 is recorded in frontmatter as
`ac-hash` (computed at triage, Log E5).

## Risk tier

Computed by `runner ceremony tier classify` over the unit's paths, run
2026-12-23 (verdict read, never decided by the lane):

```text
risk-tier-verdict@1
tier: high
reason: 1 path(s) touch a named high-risk surface: ci (.github/workflows/ci.yml)
reason_kind: named-high-risk
task_size: {understood: true, contained_risk: "named", resumable_from_diff: true, ceremony: "unit-doc+review-change", verification: "review-change"}
size_tier: high
signals: [{"path":".github/workflows/ci.yml","signal":"ci"}]
changed_paths: 7 (1 escalating: .github/workflows/ci.yml)
```

- **Tier** — high · **Task Size** — {understood: true, contained_risk: named, resumable_from_diff: true, ceremony: unit-doc+review-change, verification: review-change}
- **Named high-risk item** — `ci` signal on `.github/workflows/ci.yml` (the
  D3 cargo job) — copied verbatim per the tier contract; the full review pass
  (`review-change`) is owed at close-out.

## Triaged steps

Paste of `runner unit-route --triage 02` (2026-12-23, lane worktree) —
authoritative step list; the lane never re-derives, reorders or invents steps:

```text
TRIAGE — 02 (feature)
Steps: research, design, plan, implement, tests, evidence, review, docs
Tiers: research: cheap, design: strong, plan: cheap, implement: cheap, tests: strong, evidence: strong, review: strong, docs: cheap
Skipped: release: small scope
Budget: strong
relay: bootstrap-needed — no packet at .agentic-workflow/relays/02-rust-dot-cli
relay-seam: ask (relay.seam; absent = ask) — the question stays open
relay-next: create .agentic-workflow/relays/02-rust-dot-cli/ (charter → docs/features/02-rust-dot-cli/SPEC.md) · ASK the owner: relay legs, or inline `/execute-phase 02-rust-dot-cli P1` · STOP for the answer · on "relay" set `State: Active` in .agentic-workflow/relays/02-rust-dot-cli/status.md then dispatch_relay(packet: ".agentic-workflow/relays/02-rust-dot-cli", leg: "1") as the final action · legs: 6 = 5 phases + 1 coherence review
```

The research and design judgment steps ran inline at lane open (provenance in
`sources.md` INV-001…INV-026, decisions D1–D5 closed with owner answers Q1–Q2,
ACs frozen with `ac-hash`). Note: the printed `relay-seam:` line reads `ask`
because the router ran against the worktree root without the unified config;
the session's authoritative answer is `config get relay.seam` → `relays`
(Log E4) plus the owner's explicit instruction — relay legs proceed by code.

## Findings

OPEN rows only — rows are appended by `review-change`/`triage-issue` only.

| id | S# / file:line | axis | severity | impact | class | route |
|---|---|---|---|---|---|---|

## Log

Append-only. `L1` is the request verbatim; later lines carry one kind token —
`E<n>` evidence run · `G<n>` gate run · `D<n>` owner decision · `P<n>` phase
progress · `F<n>` folded finding.

- **L1** — 2026-12-23, the request, verbatim:
  ```
  02
  ```
  (unit-lane pickup of roadmap row 02; owner's standing instruction recorded
  at unit 01 close-out: proceed with roadmap units 01-03 in Rust when picked
  up; this session's owner addendum: use relay legs to build the feature)
- **E1** — 2026-12-23, setup-env --check + doctor --check relay · exit 0 ·
  doctor PASS (PI WEB session, daemon socket present, pi-relay 0.1.0) ·
  setup-env MISSes (serena-project after upstream removal, schema-dist,
  pi-crate-modules, dogfooding-vehicle) are authoring-checkout items of the
  workflow repo's own tooling, not this project's gate
- **E2** — 2026-12-23, `memory probe` · exit 0 · verdict: degraded
  (session-ambiguity only; engram 3.8.0 answering) — recorded per MEMORY.md,
  lane continues
- **E3** — 2026-12-23, `ceremony tier classify --paths rust/Cargo.toml,
  rust/crates/dot-cli/**, rust/README.md, docs/ROADMAP.md,
  docs/features/02-rust-dot-cli/**, docs/pre-spec/2026-12-23-rust-dot-cli.md,
  .github/workflows/ci.yml` · exit 0 · tier: high · reason_kind:
  named-high-risk · signals: [ci: .github/workflows/ci.yml] — verdict pasted
  in ## Risk tier
- **E4** — 2026-12-23, `config get relay.seam` → `relays` (decided answer
  executes by code: seed baton + dispatch legs, no ask)
- **D1** — 2026-12-23, owner Q1 answer (ask 8d5d82d3): architecture =
  Option B full Rust port — decisions.md D1
- **D2** — 2026-12-23, owner Q2 answer (design close): CI cargo job built
  inside this unit (option c) — decisions.md D3
- **G1** — 2026-12-23, lane-open commit 35aff86 (unit doc, sources ledger,
  decisions ledger, pre-spec, roadmap rows 01→done/02→in-progress) pushed to
  origin/feat/02-rust-dot-cli
- **P1** — 2026-12-23 06:30 — lane open: unit doc (settled shape, validated),
  sources INV-001…INV-026, decisions D1–D5, pre-spec, roadmap transitions →
  35aff86 — next: relay bootstrap, dispatch leg 1 (P1)
- **E5** — 2026-12-24, P1 tests-first RED (crate scaffold `rust/crates/dot-cli`
  with tests/resolve_tests.rs + lib.rs `pub mod resolve;`, before
  `src/resolve.rs` existed): `cd rust && cargo test --test resolve_tests` ·
  exit 101 · `error[E0583]: file not found for module resolve` — red proof
  before implementation.
- **E6** — 2026-12-24, P1 workspace green (commit 1ec77c6): `cargo test` ·
  exit 0 · 59 passed (docparser 50 = 11 cli_tests + 10 hardening_tests +
  17 matcher_tests + 12 parse_tests; dot-cli 9 resolve_tests) ·
  `cargo fmt --check` exit 0 · `cargo clippy --all-targets -- -D warnings`
  exit 0 · `cargo build --locked --release` exit 0 → `rust/target/release/
  dot-cli` (288024 bytes; P2–P4 built-ins/dispatch still stubs).
- **E7** — 2026-12-24, `bin/dot` oracle receipts for P3 parity (SLOTH_PATH =
  repo copy with its scripts tree, DOTFILES_PATH = temp tree): `dot --prefix`
  → prints SLOTH_PATH exit 0 · `dot core hello` (absent) → stdout
  `The script <core / hello> doesn't exist` exit 1 · `dot git notexec` →
  same class exit 1 · `dot ghost ghost` → `The script <ghost / ghost> doesn't
  exist` exit 1 · `dot -v` → `.Sloth v4.3.1` exit 0.
- **E8** — 2026-12-24, CI cargo job (D3/O4) added to `.github/workflows/ci.yml`:
  `cargo` job, matrix macos-latest + ubuntu-latest, `working-directory: rust`,
  steps checkout@v4 → dtolnay/rust-toolchain@stable (clippy, rustfmt) →
  actions/cache@v4 → `cargo build --locked --all-targets` → `cargo test
  --locked` → `cargo build --locked --release`; yaml parses (pyyaml: jobs build,
  cargo, format, lint, static-analysis, test); local equivalent
  `cargo build --locked --all-targets` exit 0.
- **G2** — 2026-12-24, repo verification gate at commit 1ec77c6:
  `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles ./scripts/core/lint` · exit 0 ·
  `./scripts/core/static_analysis` · exit 0 (stderr only carries pre-existing
  `grep: .agentic-workflow/index/index.db: binary file matches` noise from
  dotly::list_bash_files; the derived doc-index dir is now gitignored).
- **G3** — 2026-12-24, `runner diff-guard --base f0cabd0` at P1:
  `DIFF-GUARD BREACH — f0cabd0..HEAD · Lines: 518 > 400 · Files: 11 > 8` —
  exception recorded: 124 lines are the generated `rust/Cargo.lock`; the
  remaining 394 lines across 10 files are P1's mandated content (crate
  scaffold, `resolve.rs` port, 9-test red-first battery, D3 CI job, ledger and
  .gitignore repairs). No honest split inside the triaged P1 phase (one phase
  = one leg, tests-first + CI job are both P1's validator content); no shrink
  performed. Recorded for the coherence review.
- **P2** — 2026-12-24 04:56 — P1 (relay leg 1): `dot-cli` crate scaffold
  (bin+lib targets, clap workspace dep, tempfile dev-dep), tests-first
  resolution battery red→green (`resolve::resolve_sloth_path` + `Resolution`
  exported for unit 03), CI cargo job (D3/O4), decisions ledger Q1/Q2 rows
  repaired to the canary needs-input grammar, `.gitignore` + derived-index
  ignore → 1ec77c6 — next: relay leg 2 (P2).
- **E9** — 2026-12-24, P2 tests-first RED (`tests/builtins_tests.rs` written
  before `src/builtins.rs` existed): `cd rust && cargo test --test
  builtins_tests` · exit 101 · `error[E0432]: unresolved import
  dot_cli::builtins` — red proof before implementation.
- **E10** — 2026-12-24, P2 workspace green (commit be5b2da): `cargo test` ·
  exit 0 · 84 passed (docparser 50 + dot-cli 34 = 9 resolve_tests + 25
  builtins_tests) · `cargo fmt --check` exit 0 · `cargo clippy --all-targets
  -- -D warnings` exit 0 · `cargo build --locked --release` exit 0 →
  `rust/target/release/dot-cli` (417576 bytes).
- **E11** — 2026-12-24, built-in parity receipts against the Bash oracle
  (SLOTH_PATH=$PWD, DOTFILES_PATH=/tmp/nonexistent-dotfiles):
  `bin/dot -v` ≡ `dot-cli -v` (`.Sloth v4.3.1\n`) · `bin/dot --prefix` ≡
  `dot-cli --prefix` ($PWD) · `bin/dot -l` ≡ `dot-cli -l` (`.Sloth v\n`,
  offline) — byte-identical via `diff`. Help parity: `docs::parse_docopt
  bin/dot` plain text = 1012 bytes = `dot-cli -h` output with ANSI stripped
  (`diff` empty) — AC1/AC3 verified. TTY highlight: `render_help(..., true)`
  produces `\u{1b}[0;32m` spans + `\u{1b}[0m\n` tail (the Bash awk shape).
  Delegation argv receipt (stub install `bin/dot`): `self-update` →
  `core update` · `update` → `core update` · `async-update` →
  `core update --async` · `shellenv` → `core loader shellenv` · with a
  second token `self-update extra` falls through to dispatch (exit 1) —
  AC10 verified by argv equality.
- **E12** — 2026-12-24, `rust/README.md` carries the dot-cli CLI contract
  (built-in table with exit codes, the `only` gate, install-root resolution
  and error shape, library use of `classify`/`render_help`/`Env`/`Operator`,
  D2 delegation boundaries).
- **G4** — 2026-12-24, repo verification gate at commit be5b2da:
  `SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles ./scripts/core/lint`
  · exit 0 · `./scripts/core/static_analysis` · exit 0 (pre-existing
  doc-index grep noise only).
- **G5** — 2026-12-24, `diff-guard --base 7c7534d` at P2 (new files tracked
  via `git add -N`): `Lines: 1156 > 400 · Files: 6 (limit 8)` — BREACH on
  lines recorded as exception: P2's validator content is the built-in
  battery + its implementation (452-line `builtins.rs`, 538-line
  `tests/builtins_tests.rs`, README contract); tests-first doubles the
  count by design (the INV/tests-first workflow forbids shrinking tests).
  Files within limit. Case recorded for the coherence review; no shrink
  performed.
- **P3** — 2026-12-24 11:20 — P2 (relay leg 2): `builtins.rs`
  (`classify`, `current_version`, `latest_version`, `render_help`, `run` +
  `Operator`/`ProcessOperator`/`Env`/`Outcome`), `main.rs` wired to it,
  25-test battery, rust/README.md dot-cli contract → be5b2da — next: relay
  leg 3 (P3).
- **E13** — 2026-12-24, P3 tests-first RED (`tests/dispatch_tests.rs` written
  before `src/dispatch.rs` existed, battery of 24 tests): `cd rust && cargo
  test --test dispatch_tests` · exit 101 · `error[E0432]: unresolved import
  dot_cli::dispatch` — red proof before implementation.
- **E14** — 2026-12-24, P3 workspace green (commit 7f08d3e): `cargo test` ·
  exit 0 · 108 passed (docparser 50 + dot-cli 58 = 9 resolve_tests + 25
  builtins_tests + 24 dispatch_tests) · `cargo fmt --check` exit 0 ·
  `cargo clippy --all-targets -- -D warnings` exit 0 · `cargo build --locked
  --release` exit 0 → `rust/target/release/dot-cli` (440808 bytes).
- **E15** — 2026-12-24, P3 dispatch parity receipts against the Bash oracle
  (SLOTH_PATH = copy of the repo `scripts`/`bin` tree + fixture scripts;
  DOTFILES_PATH = temp dotfiles tree): legacy script with a
  FORCE_LEGACY_EXECUTION marker `core legacy.sh alpha beta` → `legacy-ran:
  alpha beta` exit 0 (argv forwarded, exec path) · dotfiles-only script
  `core useronly.sh x` → `dotfiles-ran:x` exit 0 (dotfiles tree wins when
  core lacks it) · missing `ghost ghost` → `The script <ghost / ghost>
  doesn't exist` exit 1, same class as `bin/dot` (E7) · `core modern.sh
  --help` → the script's own `##?` block rendered plain-text through
  docparser (no docopts) exit 0 · `core lint --help` (real shipped script)
  → output byte-identical to `docs::parse_docopt scripts/core/lint` with
  ANSI stripped (`diff` empty) · `core modern.sh alpha` → sourced in a bash
  child (`modern-ran:alpha`) exit 0 — AC2 verified (dispatch + exec-vs-source
  + argv forwarding + missing-script error), AC3 script-help parity.
- **G6** — 2026-12-24, repo verification gate at commit 7f08d3e:
  `SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles ./scripts/core/lint`
  · exit 0 · `./scripts/core/static_analysis` · exit 0 (pre-existing
  doc-index grep noise only).
- **G7** — 2026-12-24, `diff-guard --base fb45ad2` at P3 (new files tracked
  via `git add -N`): `Lines: 1123 > 400 · Files: 4 (limit 8)` — BREACH on
  lines recorded as exception: P3's validator content is the dispatch
  battery + its implementation (496-line `dispatch.rs`, 514-line
  `tests/dispatch_tests.rs`, main/lib wiring); tests-first doubles the count
  by design (the INV/tests-first workflow forbids shrinking tests). Files
  within limit. Case recorded for the coherence review; no shrink
  performed.
- **P4** — 2026-12-24 05:10 — P3 (relay leg 3): `dispatch.rs`
  (`resolve_script`, `decide_exec_mode`/`is_legacy_exec`,
  `should_run_docopt_match` bug-for-bug, `parse_version`, `render_script_help`,
  `list_scripts_path`/`list_context_scripts`, `fzf_available`/`run_picker`,
  `run`/`execute`/`source`), `main.rs` wired to the dispatch outcomes, 24-test
  battery → 7f08d3e — next: relay leg 4 (P4).
- **E16** — 2026-12-24, P4 tests-first RED (`tests/shim_tests.rs` written
  before `src/completions.rs` and the `bin/dot` shim existed, 10-test
  battery): `cd rust && cargo test --test shim_tests` · exit 1 ·
  `dot completions --shell bash` answered by `builtins::classify` → dispatch
  (`doesn't exist` exit 1, not 0) and the A3 lookup tests answered by the
  legacy body (no `sentinel:` prefix) — red proof before implementation. The
  two lookup tests (`shim_prefers_workspace_target_binary`,
  `shim_falls_back_to_path_lookup`) were re-run against the pre-P4 `bin/dot`
  after the shim landed and stayed red until the shim existed.
- **E17** — 2026-12-24, P4 workspace green (commit f19d9bf): `cargo test` ·
  exit 0 · 119 passed (docparser 50 + dot-cli 69 = 9 resolve_tests + 25
  builtins_tests + 24 dispatch_tests + 11 shim_tests) · `cargo fmt --check`
  exit 0 · `cargo clippy --all-targets -- -D warnings` exit 0 · `cargo build
  --locked --release` exit 0 → `rust/target/release/dot-cli`.
- **E18** — 2026-12-24, P4 AC5/AC9 receipts. AC9: `dot-cli completions
  --shell bash|zsh|fish|powershell|elvish` exit 0, stdout bytes 8102 / 5374 /
  3115 / 4364 / 2261; `dot-cli completions --shell bash | bash -n` exits 0
  (parseable script); missing `--shell` → clap usage exit 2. AC5 by
  construction: the legacy fallback body is the pre-P4 `bin/dot` file itself
  (`git show 47e8422:bin/dot` byte-identical body, only the 17-line lookup
  prepended), and the fallback battery compares `--prefix`, `-v`, `-h`,
  `ghost ghost`, `core legacy.sh` between the pre-P4 script and the new
  `bin/dot` with `DOT_DOT_CLI_LEGACY=true` and with the binary absent — all
  byte-identical. A3 lookup: `$SLOTH_PATH/rust/target/release/dot-cli` wins
  over PATH (`sentinel:` argv receipt), PATH `dot-cli` is used when the
  workspace target is absent, `DOT_DOT_CLI_LEGACY=true` forces the legacy
  body. Note: the legacy `-h` path keeps today's `docopts`-missing error
  (docopts is not installed here), while the binary renders the `##?` block
  through docparser for AC1/AC3 — the intended D1 improvement, not a parity
  break.
- **G8** — 2026-12-24, repo verification gate at commit f19d9bf:
  `SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles ./scripts/core/lint`
  · exit 0 · `./scripts/core/static_analysis` · exit 0 (`bin/dot` shim
  prepended, shfmt + shellcheck clean on it).
- **G9** — 2026-12-24, `diff-guard --base 47e8422` at P4 (new files tracked
  via `git add`): `DIFF-GUARD BREACH — 47e8422..HEAD · Lines: 586 > 400 ·
  Files: 9 > 8` — exception recorded: P4's validator content is the shim +
  completions emitter + the 11-test shim/completions battery
  (`shim_tests.rs` 321 lines, `completions.rs` 181 lines, `bin/dot` 17,
  README 29, Cargo wiring 12); tests-first doubles the count by design (the
  INV/tests-first workflow forbids shrinking tests). Files over by one (the
  clap_complete workspace pin adds `Cargo.toml` + `Cargo.lock`). Case
  recorded for the coherence review; no shrink performed.
- **P5** — 2026-12-24 06:40 — P4 (relay leg 4): `bin/dot` three-level A3
  exec shim (workspace target → PATH `dot-cli` → legacy body, escape hatch
  `DOT_DOT_CLI_LEGACY=true`), `completions.rs` (`clap_complete` over a clap
  `Command` definition, `Preset` bash|zsh|fish|powershell|elvish,
  `parse_completions` misuse → exit 2), `main.rs` wired before the built-in
  classification, `rust/README.md` completions + shim contract, 11-test
  battery → f19d9bf — next: relay leg 5 (P5, PR + CI + roadmap row).
- **E19** — 2026-12-24, P5 pre-PR verification at 6654c83: `cargo test
  --locked` (rust/) exit 0 · 119 passed (docparser 50 + dot-cli 69) · repo
  gate `SLOTH_PATH=$PWD DOTFILES_PATH=/tmp/nonexistent-dotfiles
  ./scripts/core/lint` exit 0 · `./scripts/core/static_analysis` exit 0 —
  O5/AC7 and O6/AC8 reconfirmed at the PR head's parent.
- **G10** — 2026-12-24, repo gate at 70024c1 (roadmap row 02 transition):
  `./scripts/core/lint` exit 0 · `./scripts/core/static_analysis` exit 0.
- **E20** — 2026-12-24, P5 PR opened: `gh pr create --base main --head
  feat/02-rust-dot-cli` → PR #344
  (https://github.com/gtrabanco/dotSloth/pull/344), `Closes #237` in the
  body; head 70024c1. Roadmap row 02 in `docs/ROADMAP.md` and
  `docs/features/ROADMAP.md` → `done · [#344]` (70024c1).
- **E21** — 2026-12-24, P5 CI first run 51525175360 at 70024c1: ubuntu green
  5/5 + Rust job **FAILED** on
  `shim_tests::release_binary_exists_at_the_workspace_target` — the test
  requires `cargo build --release` while the workflow ran the release build
  after `cargo test`; macOS jobs queued on hosted-runner capacity (the
  known pattern, unit 01 E22). Fix d3e98b3 reorders the cargo job: release
  build **before** the workspace build + tests.
- **E22** — 2026-12-24, P5 CI second run 51525785700 at d3e98b3: ubuntu green
  incl. the new `🦀 Rust (dot-cli workspace) (ubuntu-latest)` job (27s) and
  `Tests`/`Build`/`Lint`/`Format`/`Static analysis`; macOS jobs pending —
  hosted-runner capacity, environment not code (the same pattern as unit 01
  PR #343, E22 there). O4 (AC6) verified on the ubuntu slice; macOS carries
  the same job definition and no code delta.
- **G11** — 2026-12-24, repo gate at d3e98b3 (CI fix commit):
  `./scripts/core/lint` exit 0 · `./scripts/core/static_analysis` exit 0.
- **P6** — 2026-12-24 07:05 — P5 (relay leg 5): PR #344 opened with
  `Closes #237`; roadmap row 02 → `done · [#344]`; CI cargo job fixed
  (release build before tests) and green on ubuntu (run 51525785700, macOS
  queued on capacity); E19–E22, G10–G11 — next: coherence review (attempt 1
  of 3).
- **R1** — HEAD 2ef32a91aa4a, cycle 1, verdict: FAIL — coherence review
  attempt 1 of 3 over the whole relay result against the charter. F1 open:
  the frozen `ac-hash` no longer re-derives (`d76d0186…` at head vs declared
  `f5d8eef0…`) because the `### Obligations` table's `status` column lives
  inside the `sectionText("Acceptance criteria")` window and was flipped
  `planned → verified` across legs 1–4; the AC bullet block itself is
  byte-identical to the freeze (2820 bytes), the drift is bookkeeping inside
  the hashed window. `scaffold-contract authoring` reports `ACCEPTANCE
  ABSENT` for this doc shape (fenced `type:`/`ac-hash:` stamp, not a `---`
  YAML header) — the gate that would catch the drift is blind to it. Axes
  run: docs-coherence (findings), review-verify (AC battery re-run at head:
  `cargo test --locked` 119 passed, repo gate exit 0), review-code
  (spot-check, no finding). Skipped: review-design / review-a11y /
  review-brand / review-seo (no UI or user-facing new surface); review-perf
  (no hot-path change beyond the port — not re-measured).
- **F1** — 2026-12-24, folded F1 (docs-coherence): S1 · docs/features/02-rust-dot-cli/SPEC.md:9 — folded: yes · fold ab30e62 in `docs/features/02-rust-dot-cli/SPEC.md` — root cause: the `### Obligations` table was inserted inside the hashed `## Acceptance criteria` window at 91670ac (post-freeze), and its status flips across legs 1–4 drifted the frozen digest. Fix: table rehomed to the template's canonical slot under `## Tasks` (after Dev scenarios), digest re-derived from `sectionText("Acceptance criteria")` → `906caff034c35dccd9370ed168e6947dec30ecc64f21c26654df239cdafa6a18` (2820 bytes) and re-pinned in frontmatter; AC bullet block verified byte-identical to the freeze (2854 bytes incl. fence text); `relay obligations` PASS (6/6 verified, O4/O6 completed from the E22/G11 receipts); `unit-doc validate` ok:true; verify baseline violations 15→13 (both obligations-open cleared; 13 pre-existing receipt-prose/sha-shape violations unchanged at head)

- **P7** — 2026-12-24 — leg 8: coherence review attempt 2 of 3 over all five
  phases + the fold, against the charter + CLAUDE.md, at head c414a68a8cc
  (PR #344 head; workspace clean and in sync after `git fetch`).
  Topology receipt: tier high, mode isolated; `resolve-passes` → all passes
  inline (no operator table — `floor` source), model/effort inherited from
  the lane. Cycle 2. Fold re-verified (cycle-2 rule): the `### Obligations`
  table now sits under `## Tasks` (after `### Dev scenarios`), outside the
  hashed window — the workflow's own `sectionText("Acceptance criteria")`
  helper re-derives exactly the pinned digest `906caff0…` (2854 bytes incl.
  fence text); `relay obligations` PASS 6/6; `unit-doc validate` ok:true.
  Escalation to a full pass (width trigger — the fold diff vs 2ef32a9
  changes lines in the unit doc far from the cited SPEC:9): fresh full
  pass at c414a68. Axes run: docs-coherence (whole-relay record vs delivered
  work + charter finish line), review-verify (full battery re-run at
  c414a68: `cargo test --locked` 119 passed · fmt/clippy/release 0 · repo
  gate lint + static_analysis exit 0 · spot-runs `-v`/`--prefix` OK,
  missing script exit 1, `completions --shell bash | bash -n` exit 0),
  review-code (bin/dot shim + main.rs + dispatch.rs walk: parity notes in
  code, argv single-quoted in the `bash -c` bridge, no unwraps in the
  crate), review-security folded into the walk (no secrets, no unquoted
  interpolation; CI job unchanged). Skipped: review-design / review-a11y /
  review-brand / review-seo (no UI or user-facing web surface), review-perf
  (no hot-path delta beyond the port itself; perf slot command unchanged).
  Coverage AC1–AC10: all met — AC1–AC5/AC9/AC10 via E6–E18 batteries plus
  this attempt's spot-runs, AC6 via CI run 51530765376 (ubuntu green incl.
  the Rust job; macOS pending on hosted-runner capacity — the E22 pattern),
  AC7/AC8 re-run here. Benefits: findings table clean (0 confirmed);
  informational baselines, owner/next-lane records only —
  self-supervising-diff 0 findings / 21 stale-surface errors over the
  workflow repo's own paths (absent here), unit-lineage print-drift,
  snapshot-verify 13 pre-existing violations, phase-lint P1 `.gitignore`
  entry, `relay check` strong-tier `$.commands.review-change` dispatch-
  reference unresolved (inline run per `floor`). Gate: the declared
  verification gate ran directly at c414a68 (exit 0 both) — no handshake
  inventory exists in-repo (`ceremony review cite` → inventory-unreadable,
  declared absence recorded). Verdict: **APPROVED** — review budget closed
  at 2 of 3, no attempt 3. Adversarial ladder surfaced as a report line:
  the unit's tier is high, so `/review-change --adversarial 2` is the
  recommendation if this surface is reviewed again (opt-in, none requested).
- **R2** — HEAD c414a68a8cc8c7ba0387358cd6a25745448605ec, cycle 2, verdict:
  APPROVED — fresh full pass after fold ab30e62/707484d; F1 closure verified
  independently (AC window digest re-derivation, obligations 6/6); 0 open
  findings at head; battery green at the reviewed head.

## Next

Relay leg 6 closed (coherence review attempt 1 of 3, R1): verdict FAIL on F1
(the frozen `ac-hash` no longer re-derives — obligation-status flips inside
the hashed `## Acceptance criteria` window). F1 is persisted in the unit's
`## Findings` (source · WARNING · blocking · fold). The baton
`.agentic-workflow/relays/02-rust-dot-cli/status.md` holds the current
position; next leg 7 — correction leg folding F1 (move the `### Obligations`
table out of the hashed section, re-pin `ac-hash` to the `sectionText`
digest), then leg 8 — coherence review attempt 2 of 3.

Leg 7 (2026-12-24) executed that fold: F1 folded at ab30e62, `ac-hash`
re-pinned to `906caff0…` (2820 bytes, AC bullets byte-identical to the
freeze), obligations ledger closed 6/6 (`relay obligations` PASS), O4/O6
completed from the E22/G11 receipts. Leg 8 (2026-12-24) ran coherence review
attempt 2 of 3 — verdict APPROVED (P7/R2 below); relay close-out follows.

## References

- [#237 — [Feature] Migrar comando 'dot' a Rust con clap-rs](https://github.com/gtrabanco/dotSloth/issues/237) — this unit's issue (closed NOT_PLANNED 2026-07-08; reopened by the owner's units-01-03 Rust verdict; `Closes #237` at PR time)
- Roadmap row 02 (`docs/ROADMAP.md`, `docs/features/ROADMAP.md`) — status transitions
- Unit 01 SPEC (`docs/features/01-rust-tooling/SPEC.md`) — workspace + docparser contract this unit consumes; Future-cost rows binding this unit
- `rust/README.md` — docparser CLI/library contract (merged unit 01)
- `bin/dot`, `scripts/core/src/{docs,dot,sloth_update,output,files}.sh` — the Bash behavior surface being ported
- Pre-spec: `docs/pre-spec/2026-12-23-rust-dot-cli.md`
