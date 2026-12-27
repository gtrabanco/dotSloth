# 01 — rust-tooling

> One-line: Rust CLI tooling workspace — `docparser`, the maintained replacement
> for the abandoned docpars/docopts parsing that every dotSloth entry point runs
> through `docs::parse`.

type: feature
scope: standard
ac-hash: cfbbfa97073fc18116e20a0ced93625370120b56028eaaaf3a3c313648042843
roadmap_summary: Rust tooling workspace — docparser replaces docpars/docopts; foundation for units 02/03

<!-- The fenced block below is the document provenance stamp. Its optional line
     after `grammars:` is the thinking-provenance placeholder: the lane replaces
     it with the host's own stamp when the unit doc is drafted (omit any key the
     host did not report — an absent key degrades like an unset frontmatter
     key). The field set and its shape are owned by
     `packages/agentic-workflow-schema/src/doc-provenance.ts` (`doc-provenance@1`);
     cite that owner, never restate the shape here. -->

```text
doc-provenance@1
written_by: agentic-workflow@5.1.0-canary.20261216.1
schema: @gtrabanco/agentic-workflow-schema@5.1.0-canary.20261216.1
format: unit-doc@2
grammars: {"findings-table":1,"log-kind":1,"obligations":1,"unit-doc":1}
created_by: {"tool":"pi-coding-agent 1.11.0","model":{"name":"GLM 5.3 Flash","version":"unlimited:z.ai/glm-5.3-flash"},"reasoning_effort":"max"}
```

```text
retention-declaration@1
path | disposition
SPEC.md | kept
decisions.md | kept
sources.md | kept
```

## Specs

**S1 — Rust tooling to replace docpars/docopts.**
> "Migrar docpars/docopts a tooling propio en Rust" — roadmap row 01,
> `docs/ROADMAP.md` § Features. Owner's concrete ask
> ([#236](https://github.com/gtrabanco/dotSloth/issues/236)): a workspace with a
> parser crate so the abandoned `docopt.rs` dependency dies.

**S2 — Foundation for the `dot`/`up` migration.**
> "Los comandos `dot` y `up` son candidatos ideales para migración" — the split
> the owner proposed in #236 (`dot-cli`, `up-cli`, `docparser`) maps to roadmap
> rows 02/03; this unit delivers the parsing foundation both consume.

**S3 — Reopen trigger satisfied.**
> "This issue will be addressed when the Rust migration features are planned."
> (owner, triage verdict in #236, 2026-07-06) — triggers now: the deferral was
> re-evaluated 2026-12-22 (`docs/LOGS.md`, Bun-vs-Rust measured comparison,
> verdict "units 01-03 stay Rust").

## Objective

Create `rust/` — a Cargo workspace with its first crate, `docparser`
(library + binary) — that parses the docopt-style `##?` usage blocks dotSloth
scripts already carry and matches argv against them, replacing the two
abandoned externals (`docpars` → archived `docopt.rs`; `docopts` → unmaintained
Python) that `docs::parse` shells out to today (`scripts/core/src/docs.sh:83-107`).
Additive unit: consumers (`dot`, `up`) migrate in units 02/03.

## Impact

- **Consumes**: the usage grammar of the 32 scripts calling `docs::parse`
  (fixtures taken verbatim); the owner's stack verdict (Rust+clap-rs, dated
  2026-12-22 in `docs/LOGS.md`).
- **Feeds**: units 02 (`rust-dot-cli`, #237) and 03 (`rust-up-cli`, #238) —
  both depend on row 01 in `docs/ROADMAP.md`; the binary/JSON contract designed
  here is theirs to consume.
- **Stops being true**: nothing in the shell surface changes — `docs::parse`
  still routes to `docopts` until 02/03 replace it. Retirements of the docopts
  recipe and its install leg are recorded as cross-unit consequences, executed
  by the consumer units.
- **Documentation**: roadmap rows 01-03 corrected to their real tracked issues
  (#236/#237/#238) in `docs/ROADMAP.md` (the old links pointed at unrelated
  bugfixes #203-#208).
- **Ask before touching live surfaces**: none — no live surface is touched;
  the unit is strictly additive.

## Surfaces

- `rust-workspace` (new top-level tree `rust/` + Cargo workspace)
- `docparser-cli` (subcommand surface of the new binary)
- `docs-index` (docs/ROADMAP.md rows)

## Integration surfaces

| Surface or consumer | Wiring this unit delivers | Status |
|---------------------|--------------------------|--------|
| `docparser parse` CLI (consumed by units 02/03) | defined + implemented + documented in `rust/README.md` (JSON match shape, exit codes 0/1/2) | P2 |
| `docs::parse` (bash, current parser consumer) | n/a — not wired to the Rust binary in this unit; replacement belongs to 02/03 | n/a (recorded; owner: units 02/03) |
| Cargo toolchain (dev/CI builds) | builds green locally in CI-relevant scope; no CI workflow edit this unit | P1 |

## Non-functional requirements

The project guide's standing rules apply to every unit (`CLAUDE.md` — this
project carries no charter section; the degradation below records it).

| Requirement | Applies to | Status |
|-------------|-----------|--------|
| Performance | `docparser parse` on fixture inputs | startup work bounded: parse+match is pure computation over a small grammar; ≤50 ms end-to-end per invocation on the fixture set (P2-checked, not gate-pinned) |
| Script compatibility (POSIX bash) | n/a — no shell code changes | n/a — additive Rust unit; shell untouched |
| Docs language (English for committed artifacts) | `rust/README.md`, this doc | covered — English |
| Cross-platform guards | `rust/` build code | covered — workspace builds portable Rust; no platform-specific commands without guard (Rust code is std-only + clap/serde) |
| Test-first workflow | P1 parser/matcher tests precede implementation | covered — red test before parser lands (see Tasks P1) |

Charter: the project guide carries no `## Project charter` section — this
section is answered from `CLAUDE.md`'s hard rules alone (recorded degradation,
manual: review obligation).

## Retirements

Strictly additive unit — nothing in the tree is removed. Inventory answer:
the two external tools this unit *targets* for eventual retirement
(`docopts`, `docpars`) keep live consumers (`docs::parse`, install recipes)
until units 02/03 migrate them; both retirements are declared cross-unit
obligations, not this unit's tasks (evidence: `rg -l docopts scripts/` = 8
files, all consumer-side). No `orphan` surface is created: every new surface
(`docparser parse`, the workspace tree) records its named planned consumer
(`residual-promise@1` in `decisions.md`).

## Non-goals

- Migrating `bin/dot` or `bin/up` to Rust (units 02/03 own those).
- Removing `docopts`/`docpars` recipes and install references (done by 02/03
  when consumers migrate off them).
- Full docopt-language coverage beyond the fixture grammar (ellipsis
  `[<arg>...]` tables, `--opt=<arg>` value binding beyond fixtures) — matcher
  rejects unhandled constructs with a clear error instead of a wrong match.
- CI workflow changes (`.github/`): the Rust build is exercised locally this
  unit; CI wiring lands with the first consumer unit that needs it in CI.
- Release/distribution pipeline (Homebrew formula, binary publishing).
- Any change to `scripts/`, `shell/`, `bin/`.

## Acceptance criteria

- AC1 — `cargo build --release` inside `rust/` succeeds from a clean checkout
  and produces a working `docparser` binary for the usage subset dotSloth
  scripts use. Command-verified: `cargo build --release` exit 0.
- AC2 — `docparser parse --help` prints usage and exits 0; unknown top-level
  flags exit 2. Command-verified.
- AC3 — Given the usage block of `scripts/shell/bash` as fixture: argv
  `[test_performance]` matches — `docparser parse --usage-file <fixture>
  test_performance` exits 0, JSON reports the matched pattern; argv
  `[--bogusflag]` exits 1 with a `no_match` JSON error. Command-verified.
- AC4 — `cargo test` exits 0: parser (usage-block → UsageSpec) and matcher
  (argv → Match) unit tests cover happy path and failure modes for the fixture
  grammar. Command-verified.
- AC5 — Repository gate unaffected: `./scripts/core/lint` and
  `./scripts/core/static_analysis` both exit 0 on the branch. Command-verified.
- AC6 — `cargo fmt --check` and `cargo clippy -- -D warnings` exit 0 in the
  workspace. Command-verified.

Frozen at design: the section's SHA-256 is recorded in the frontmatter as
`ac-hash`; an AC change after the freeze is a plan repair that recomputes it.

## Risk tier

Computed by `runner ceremony tier classify` over the unit's paths
(`--paths rust/Cargo.toml,rust/crates/docparser/src/lib.rs,rust/crates/docparser/src/main.rs,rust/crates/docparser/Cargo.toml,docs/ROADMAP.md,docs/features/01-rust-tooling/SPEC.md,docs/features/01-rust-tooling/decisions.md,docs/features/01-rust-tooling/sources.md,rust/README.md`),
run 2026-12-22 in the lane worktree:

```text
risk-tier-verdict@1
tier: standard
reason: 4 path(s) carry executable content: rust/Cargo.toml, rust/crates/docparser/Cargo.toml, rust/crates/docparser/src/lib.rs, …
reason_kind: executable-content
task_size: {understood: true, contained_risk: "contained", resumable_from_diff: true, ceremony: "unit-doc", verification: "gates"}
size_tier: standard
signals: []
changed_paths: 9 (4 escalating: rust/Cargo.toml, rust/crates/docparser/Cargo.toml, rust/crates/docparser/src/lib.rs, rust/crates/docparser/src/main.rs)
```

- **Tier** — standard · **Task Size** — {understood: true, contained_risk: contained, resumable_from_diff: true, ceremony: unit-doc, verification: gates}
- **Named high-risk item** — none — not a high-tier unit (verdict `signals: []`)

## Future

- `open` (2026-12-22) — release/distribution story for the binaries (Homebrew
  tap, GitHub releases, installer wiring) — deferred until a consumer unit
  (02/03) makes binaries user-facing; the original deferral rationale
  (`SHIP_DECISIONS.md`) names exactly this infrastructure question.
  - reconcile (2026-12-26): unit 15-ci-binaries delivered the tag-driven
    GitHub Releases leg (A1 tarballs, one `checksums.txt`, forge Latest, the
    movable `stable` marker; runbook `docs/developers.md` § Release pipeline).
    The remaining row is Homebrew tap + installer wiring, still deferred.
- `open` (2026-12-22) — optional interactive TUI on the compiled-Bun route —
  owner evaluated and shelved 2026-12-22 (`docs/LOGS.md` fm0); revisit only if
  such a surface is wanted.

## Future cost

- Units 02/03 must keep the `docparser parse` contract stable once it ships
  (JSON shape, exit codes 0/1/2) — binds: units 02, 03 and any later unit
  consuming the CLI.
- When the last consumer of `docopts`/`docpars` is gone (02/03), the recipes
  (`scripts/package/src/recipes/docopt*.sh`), the install legs
  (`scripts/core/src/install.sh:57,73,112,131`) and the `IGNORE_DOCOPT`
  handling must be swept in the same change that retires them — binds: units
  02/03.
- `rust/` adds a Rust toolchain requirement to dev environments and
  (eventually) CI — binds: `docs/` setup notes; CI workflow owners.

## Applicable tests

- `cargo test` (unit + integration, crate tests/parser + tests/cli)
- `cargofmt --check` + `cargo clippy -- -D warnings`
- Repository gate: `./scripts/core/lint` · `./scripts/core/static_analysis`

## Known pre-existing issues

- `shell/init-sloth.sh` double blank line — pre-existing lint noise on `main`
  (`docs/LOGS.md` 2026-12-04 entry) — affects: only if this branch's CI lint
  job is red for reasons outside `rust/`; does-not-affect: the Rust workspace.
- `.serena/project.yml` drift on the session workspace — toolstate, not unit
  content; does-not-affect.

## Tasks

- P1 — Scaffold the `rust/` Cargo workspace with the `docparser` crate
  skeleton, copy fixture usage blocks verbatim, write parser+matcher tests
  FIRST then implement to green, and correct roadmap rows 01-03 links to
  #236/#237/#238
  (validator: `cargo test` in `rust/` exits 0)
  (Implements: S1, S3)
  - Relevant files: rust/Cargo.toml, rust/crates/docparser/**, docs/ROADMAP.md
- P2 — Build the CLI surface: clap subcommand `parse` with JSON output and
  exit codes 0/1/2, integration tests for AC2/AC3 (validator:
  `docparser parse --usage-file <fixture> test_performance` exits 0 with JSON
  match)
  (Implements: S1, S2)
  - Relevant files: rust/crates/docparser/src/main.rs, rust/crates/docparser/tests/**
- P3 — Harden and document: degenerate usage blocks, repeated flags,
  fmt+clippy clean, `rust/README.md` with build/test steps and the CLI
  contract for units 02/03
  (validator: `cargo clippy -- -D warnings` and `cargo fmt --check` exit 0)
  (Implements: S1, S2)
  - Relevant files: rust/README.md
- P4 — Open the pull request against main with `Closes #236` and a green
  verification gate
  (validator: `./scripts/core/lint && ./scripts/core/static_analysis` exit 0)
  (Implements: S1, S2, S3)
  - Relevant files: docs/features/01-rust-tooling/SPEC.md

Every acceptance criterion is served by at least one task above; no skip
markers. A file absent from a list is never out of scope for the executor.
(Repair 2026-12-22, leg 1: the cut was renumbered from P1/P1/P2/P2/P2 to
P1-P4 — one bullet per phase number is the unit-doc grammar's box-3 rule —
with the two original P1 activities folded into P1 and the (validator:)
spans preserved verbatim. NO acceptance changed: same commands, same
outcomes, same S-link coverage; `## Triaged steps` keeps the original
triage paste as the historical record.)

### Planning evidence

| claim | authority | validator | status |
|---|---|---|---|
| fixture grammar = the usage blocks scripts actually carry | `scripts/shell/bash:10-17`, `scripts/shell/zsh` | fixtures copied verbatim in `rust/crates/docparser/tests/fixtures/` | planned |
| parser+matcher tests exist before implementation | project workflow rule (tests before implementation) | test commit precedes impl commit in P1 history | planned |
| repo gate unaffected by `rust/` | `scripts/core/lint` + `static_analysis` scope is shell/`scripts/` | both exit 0 on branch at P4 | planned |

### Obligations

| obligation-id | authority-source | affected-use-case-or-invariant | phase | task | implementation-owner | validator | required-evidence | status |
|---|---|---|---|---|---|---|---|---|
| O1 | SPEC AC1 | clean-checkout build produces working binary | P1 | scaffold task | lane | `cargo build --release` exit 0 | E line + digest | verified |
| O2 | SPEC AC3 | matched argv yields JSON match; bogus argv yields exit-1 no_match | P2 | CLI surface | lane | fixture commands in AC3 | E line + digest | verified |
| O3 | SPEC AC5 | repository verification gate stays green | P4 | PR task | lane | gate exit 0 | G line | verified |
| O4 | SPEC AC6 | fmt+clippy clean | P3 | hardening | lane | `cargo fmt --check` · `cargo clippy -- -D warnings` exit 0 | G lines | verified |

## Triaged steps

Paste of `runner unit-route --triage 01` (2026-12-22, lane worktree) —
authoritative step list; the lane never re-derives or reorders it:

```text
TRIAGE — 01 (feature)
Steps: research, design, plan, implement, tests, evidence, review, docs
Tiers: research: cheap, design: strong, plan: cheap, implement: cheap, tests: strong, evidence: strong, review: strong, docs: cheap
Skipped: release: small scope
Budget: strong
relay: active (leg 1) — no packet at .agentic-workflow/relays/01-rust-tooling
relay-seam: ask (relay.seam; absent = ask) — the question stays open
relay-next: create .agentic-workflow/relays/01-rust-tooling/ (charter → docs/features/01-rust-tooling/SPEC.md) · ASK the owner: relay legs, or inline `/execute-phase 01-rust-tooling P1` · STOP for the answer · on "relay" set `State: Active` in .agentic-workflow/relays/01-rust-tooling/status.md then dispatch_relay(packet: ".agentic-workflow/relays/01-rust-tooling", leg: "1") as the final action · legs: 6 = 5 phases + 1 coherence review
```

The research and design judgment steps ran inline at lane open (this session:
provenance in `sources.md`, decisions in `decisions.md`, ACs frozen with
`ac-hash`); `plan` folds into the P1/P2 task cut above. Execution hands off
one phase per turn via `/execute-phase`.

## Findings

OPEN rows only — rows are appended by `review-change`/`triage-issue` only.

| id | S# / file:line | axis | severity | impact | class | route |
|---|---|---|---|---|---|---|

## Log

- **L1** — 2026-12-22, the request, verbatim:
  ```
  01
  ```
  (unit-lane pickup of roadmap row 01; owner's standing pick-up instruction
  recorded in `docs/LOGS.md` fm0 2026-12-22: "proceed with roadmap units 01-03
  in Rust when picked up")
- **E1** — 2026-12-22, `runner memory probe` (setup-env verified bun 1.5.1/uv/serena/engram/pi ok) · exit 0 · verdict: degraded (session-ambiguity only; engram 3.8.0 answering) — degradation recorded per MEMORY.md, lane continues.
- **E2** — 2026-12-22, `runner unit-route --triage 01` · exit 0 · block pasted verbatim in ## Triaged steps.
- **E3** — 2026-12-22, `runner ceremony tier classify --paths …` · exit 0 · tier=standard, signals=[] (pasted in ## Risk tier).
- **E4** — 2026-12-22, `bun -e sectionText(…,'Acceptance criteria')` sha256 · exit 0 · ac-hash cfbbfa97073fc18116e20a0ced93625370120b56028eaaaf3a3c313648042843 (frontmatter).
- **G1** — 2026-12-22, `runner scaffold-contract authoring docs/features/01-rust-tooling/SPEC.md --workspace .` · exit 0 · verdict SCAFFOLD OK (ACCEPTANCE ABSENT = legacy-carrier note, informational).
- **G2** — 2026-12-22, `runner needs-input docs/features/01-rust-tooling` · exit 0 · open-questions@1 Pending: none.
- **G3** — 2026-12-22, `runner unit-route 01` · exit 0 · route=execute, status=in-progress, read-set SPEC.md.
- **P1** — 2026-12-22 06:20-06:40, lane open: worktree+branch, index consolidation (docs/ROADMAP.md with corrected issue links #236/#237/#238), unit doc + ledgers · 3766b12, 4e58b49, 78671db, cd5422e, 102e48f.
- **P2** — 2026-12-22 15:30-16:04 (UTC), relay leg 1 / phase P1 (renumbered
  P1-P3 by the L2 repair; single-bullet per phase): `rust/` workspace +
  `docparser` crate, 7 verbatim fixtures, parser+matcher tests-first
  (red b7ed249) then green (61e930f); roadmap rows 01-03 verified against
  #236/#237/#238 (E10). Tests-first disclosure: 6 render-expectation strings in
  `parse_tests.rs` were corrected after red runs — each contradicted the
  verbatim fixture's docopt semantics ([x | y] groups are either-or, not two
  flags) or the test's own `pattern_texts` render map (repeat positionals
  render `<name>...`, literals render `prog:<name>`); no assertion was
  weakened; authority: fixtures copied verbatim from `scripts/`, `bin/`.
- **L2** — 2026-12-22, leg-1 repair: `## Tasks` renumbered from P1/P1/P2/P2/P2 to
  P1-P4 (unit-doc grammar box-3: one bullet per phase number); Activities folded:
  roadmap-row fix merged into P1, PR task kept as P4 with its gate validator,
  hardening as P3; validators and S-links preserved verbatim per row.
  Authority: `runner phase-lint` PASS (4/4 phases, 6/6 boxes) + `runner
  scaffold-contract` SCAFFOLD OK after repair; before: BLOCKED (duplicate
  unit-doc phases, box-4 two-files) — pre-existing cut defect, found when the
  leg's `unit-route` flipped to "all phases recorded". No AC text changed:
  ac-hash untouched.
- **E5** — 2026-12-22, `cargo test` (workspace, scaffold commit b7ed249) · exit 101 — red: 14 compile errors (API absent), tests-first proof · discriminated-at: b7ed249, restored green at 61e930f.
- **E6** — 2026-12-22, `cargo test` · exit 0 · 29 passed (17 matcher_tests, 12 parse_tests); mutated red run recorded at 61e930f (`unknown_top_level_flag_gives_unknown_flag_error` FAILED — 16 passed / 1 failed, exit 101) then restored green, same commit.
- **E7** — 2026-12-22, `cargo build --release` · exit 0 (11.65 s) · `target/release/docparser` present; `--help` run exits 0 (full CLI surface is P2 per AC2/AC3).
- **E8** — 2026-12-22, `cargo clippy -- -D warnings` · exit 0 · `cargo fmt --check` · exit 0 (workspace).
- **E9** — 2026-12-22, repo gate `./scripts/core/lint` · exit 0 · `./scripts/core/static_analysis` · exit 0 (env `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles`; shfmt 3.12.0 + shellcheck 0.10.0 provisioned in `~/.local/bin` for the run — toolstate, not tree).
- **E10** — 2026-12-22, `runner unit-route 01` · exit 0 · route=execute, status=in-progress, next P2 (fingerprint a6f877e0…).
- **E11** — 2026-12-22, dependency pin receipt (assumption A2): clap 4.6.10 (std/help/error-context/usage), serde 1.0.230 (derive), serde_json 1.0.157, edition 2024, resolver 3 — workspace `rust/Cargo.toml`.
- **P3** — 2026-12-22 16:15-17:10 (UTC), relay leg 2 / phase P2 (renumbered cut,
  task P2 row = CLI surface): `docparser parse` subcommand, tests-first
  (red 3845b10: 11 CLI tests, exit 101) then green (2572bcd). clap builder
  API per pinned feature set (A2 correction below); `--usage-file`/`-f`
  required, `[ARGS]...` trailing+allow-hyphen so argv flags reach the matcher
  (unknown-flag triage keeps exit 1; `--` still passes literal `-h`). JSON
  contract on one stdout (match) / one stderr (error) document; exit 0/1/2 =
  match/no_match (triage in `error`:`no_match`, `message`) / clap+input
  (`io_error`, `parse_error`). A2 correction recorded (derive → builder).
- **E12** — 2026-12-22, `cargo test --test cli_tests` (commit 3845b10) · exit
  101 — red: 11/11 CLI tests fail against the `fn main() {}` stub; tests-first
  proof · restored green at 2572bcd.
- **E13** — 2026-12-22, `cargo test` · exit 0 · 40 passed (11 cli_tests, 17
  matcher_tests, 12 parse_tests) at 2572bcd.
- **E14** — 2026-12-22, AC receipt commands on `target/release/docparser` ·
  `parse --help` prints usage, exit 0 (AC2); `parse --usage-file
  tests/fixtures/scripts_shell_bash.sh test_performance` → `{"bindings":{},
  "matched":"pattern 2","ok":true,"pattern_index":2}`, exit 0 (AC3); `--
  bogusflag` → `{"error":"no_match","message":"unknown flag: --bogusflag…"}`
  on stderr, exit 1 (AC3). NFR perf: end-to-end `parse` 0.002 s ≤ 50 ms.
- **E15** — 2026-12-22, `cargo clippy --all-targets -- -D warnings` · exit 0 ·
  `cargo fmt --check` · exit 0 · `cargo build --release` · exit 0 (2.54 s);
  repo gate `./scripts/core/lint` · exit 0 · `./scripts/core/static_analysis`
  · exit 0 (E9 env). Runner: `phase-lint` PASS (4/4, fingerprint 0c38152d…) ·
  `unit-route 01` → next P3 · `scaffold-contract` SCAFFOLD OK.
- **P4** — 2026-12-22 18:05-18:55 (UTC), relay leg 3 / phase P3 (renumbered cut,
  task P3 row = hardening + docs): hardening tests FIRST (red e2ae5a4:
  `ParseError::ProgramMismatch` absent, compile error) then green (185f4b1):
  program-mismatch rejection between usage patterns, bare `...` and
  multi-element group repeats rejected as `UnhandledConstruct`, and `[-v]...` /
  `(-v | -q)...` ellipsis-after-group now parses as a repeating flag group via
  `take_group_repeat` — the previous encoding smuggled a dangling `...` into a
  fake `Program("...")` element; no assertion weakened, the semantic was
  corrected to the model's `Group.repeat` field. `rust/README.md` (9a84e7e):
  build/test steps + `docparser parse` contract documented 1:1 from
  `src/main.rs` (JSON shapes, exit 0/1/2, `--` pass-through, binding policy)
  for consumer units 02/03.
- **E16** — 2026-12-22, `cargo test --test hardening_tests` (red commit
  e2ae5a4) · exit 101 — compile error E0599: no variant `ProgramMismatch` in
  `ParseError` (API absent; 10 hardening tests written before
  implementation) · tests-first proof, restored green at 185f4b1.
- **E17** — 2026-12-22, `cargo test` · exit 0 · 50 passed (11 cli_tests,
  10 hardening_tests, 17 matcher_tests, 12 parse_tests) at 185f4b1.
- **E18** — 2026-12-22, `cargo fmt --check` · exit 0 · `cargo clippy
  --all-targets -- -D warnings` · exit 0 · `cargo build --release` · exit 0
  (5.69 s) at 185f4b1.
- **E19** — 2026-12-22, AC receipt commands on `target/release/docparser`
  (185f4b1): `parse --help` prints usage, exit 0 (AC2); `parse --usage-file
  tests/fixtures/scripts_shell_bash.sh test_performance` → `{"bindings":{},
  "matched":"pattern 2","ok":true,"pattern_index":2}`, exit 0 (AC3);
  `--bogusflag` → `{"error":"no_match","message":"unknown flag:
  --bogusflag…"}` on stderr, exit 1 (AC3); `-f` short spelling + repeated-flag
  receipts: `-v -v` → `{"--version":2,"-v":2}` exit 0. NFR perf: end-to-end
  `parse` 0.004 s ≤ 50 ms.
- **E20** — 2026-12-22, repo gate `./scripts/core/lint` · exit 0 ·
  `./scripts/core/static_analysis` · exit 0 (E9 env). Runner: `phase-lint`
  PASS (4/4, fingerprint 0c38152d…, unchanged) · `unit-route 01` → next P4
  (fingerprint 4cc05ea1…) · `scaffold-contract` SCAFFOLD OK · `ceremony tier
  classify --paths rust/README.md` → passive (readback).
- **P5** — 2026-12-22 19:35-20:30 (UTC), relay leg 4 / phase P4 (PR task):
  branch `feat/01-rust-tooling` pushed to origin (HEAD 1934097) and PR #343
  opened against `main` with `Closes #236` —
  https://github.com/gtrabanco/dotSloth/pull/343 (base `main`, mergeable,
  24 commits, 10 files / +1135 −26 at open). PR body written via
  `--body-file`, rendered body verified after creation (signature line,
  `Closes #236`, AC receipt table). Body notes: #236 was closed by the owner
  2026-07-08 (referencing commits 29f8d77, 6aeaceb), so the auto-close keyword
  is inert — kept verbatim per the P4 task and repo convention. No merge:
  repo hard rule — merging requires explicit human permission.
- **E21** — 2026-12-22, pre-PR acceptance re-run at 1934097: `cargo test` ·
  exit 0 · 50/50 (11 cli, 10 hardening, 17 matcher, 12 parse) · `cargo fmt
  --check` · exit 0 · `cargo clippy --all-targets -- -D warnings` · exit 0 ·
  `cargo build --release` · exit 0.
- **E22** — 2026-12-22, PR #343 checks, run 51131987520 first attempt: ubuntu
  matrix 5/5 pass (Format, Build, Lint, Static analysis, Tests); macOS 3 jobs
  completed/**cancelled** (not failed) after failed runner acquisition —
  annotation "The job was not acquired by Runner of type hosted even after
  multiple attempts" + notice "Due to capacity constraints, jobs targeting
  macOS arm64 runners may experience longer queue times" → environment, not
  code. `gh run rerun --failed` issued same hour; macOS jobs re-queued.
  `mergeable=MERGEABLE`; mergeState BLOCKED pending re-queued checks only.
- **G4** — 2026-12-22, repo verification gate at 1934097 (P4 validator, O3
  receipt): `SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles
  ./scripts/core/lint` · exit 0 · `./scripts/core/static_analysis` · exit 0
  (E9 toolstate: shfmt 3.12.0, shellcheck 0.10.0).
- **P6** — 2026-12-22, relay leg 5 / coherence review (attempt 1 of 3):
  whole-relay final review vs charter + CLAUDE.md at 762e314 — approval
  withheld on F1+F2 (docs-coherence, fix-now, route fix-now), both persisted
  in `review-findings.md`; D2 governance finding recorded as D3
  (decision-required, owner, non-blocking). Corrections land in a separate
  correction leg; post-correction review = attempt 2. Full evidence: E23, E24.
- **E23** — 2026-12-22, ac-hash integrity re-check leg 5: sha256 over the
  `## Acceptance criteria` section (content-after-header → next-header−2 +
  "\n\n", the E4 recipe) · computed cfbbfa97073fc18116e20a0ced93625370120b56028eaaaf3a3c313648042843
  == declared frontmatter hash · AC text byte-identical to the E4 commit
  (cd5422e). Reviewer's first naive section slice mismatched — recipe
  reproduced before any evidence claim, no AC change ever occurred.
- **E24** — 2026-12-22, coherence battery at 762e314 (review receipts):
  `cargo build --release` exit 0 · `docparser parse --help` exit 0 · unknown
  top-level flag exit 2 · fixture `test_performance` → pattern 2 exit 0 ·
  `--bogusflag` → no_match exit 1 · `cargo test` 50/50 · repo gate lint +
  static_analysis exit 0 (E9 env) · `cargo fmt --check` + `cargo clippy
  --all-targets -- -D warnings` exit 0 · README examples reproduce verbatim
  (`-v -v` → `{"--version":2,"-v":2}`, `-- -h` passthrough, empty-argv
  optional-only) · non-goals diff-scan: 0 files under `.github/`, `scripts/`,
  `shell/`, `bin/` · no AI stamps in branch commits · runner: `phase-lint`
  PASS 4/4 (fingerprint 0c38152d…, unchanged) · `unit-doc 01-rust-tooling
  validate` ok, no violations · `scaffold-contract` SCAFFOLD OK · `unit-route
  01` exit 1: all phases recorded, status in-progress — correct refusal
  pre-merge. CI receipts: PR #343 runs 51131987520 + 51139615706 — ubuntu
  matrix 5/5 pass; macOS hosted-runner capacity (cancelled run 1 / queued run
  2), environment not code; PR MERGEABLE.
- **F1-fold** — 2026-12-22, relay leg 6 (correction leg): F1 FOLDED · fold
  191bbc554d9267f7b89603e368b1cdc72516e172 in `docs/features/ROADMAP.md` —
  legacy rows 01-03 synced to the corrected consolidated rows (01
  `in-progress` + [#236]; rows 02/03 Spanish descriptions + [#237]/[#238];
  PR links #204/#205/#207 and issues #203/#206/#208 removed). F2 REFUTED
  at step 0 (wrong citation: `docs/ROADMAP.md:45` = Conventions header;
  row 268 at line 28 already carries the PR link in the Status cell — the
  prescribed end-state; single row variant across all history; source of
  the misread = `REPOSITORY_STATE.md:131-135` Routes snapshot). Consumer:
  review attempt 2 = fresh leg 7. Full receipt: `review-findings.md` Fold
  record + relay log leg 6.
- **E25** — 2026-12-22, relay leg 6 battery (all run, receipts in relay log
  leg 6 + `review-findings.md` claim table): repo gate lint +
  static_analysis exit 0 (E9 env) at the fold batch · phase-lint PASS
  4/4 fp 0c38152d… unchanged · path-guard P4/base 762e314 → degraded pass
  (missing-config quoted) · claim-evidence C1-C5 all ✓ (verbatim rows, 0
  stale-form survivors, rows 04-12 untouched, uniform 6-cell structure,
  word-diff deltas confined to rows 01-03).
- **P7** — 2026-12-22, relay leg 7 / coherence review attempt 2 of 3
  (post-correction re-review, fresh context per the leg-6 REPAIR-RECEIPT
  `RE-REVIEW-REQUIRED`): fold 191bbc5 verified independently — word-diff
  deltas confined to rows 01-03, corrected cells byte-match `docs/ROADMAP.md`
  rows 11-13, 0 stale-link survivors; F2 refutation upheld at HEAD (row 268
  Status cell, `:45` Conventions bullet, single-variant history); D4 items
  classified informational/non-blocking (owner scope); evidence correction
  recorded (leg-6 numstat `2 2` actually reads `3 3` — same confinement
  conclusion). Verdict **APPROVED** — review budget closed at 2 of 3. Full
  record: `review-findings.md` attempt-2 section.
- **E26** — 2026-12-22, attempt-2 whole-relay battery at HEAD 4c29eca:
  AC1-AC6 all green (release build; `--help` 0/unknown flag 2; fixture match
  pattern 2 exit 0; `--bogusflag` no_match exit 1; `cargo test` 50/50; repo
  gate lint + static_analysis exit 0 (E9 env); fmt + clippy -D warnings
  exit 0) · ac-hash reproduces at HEAD and freeze commit, AC rows byte-
  identical cd5422e→HEAD · code surface unchanged since 1934097 · non-goals
  diff-scan clean · phase-lint PASS 4/4 fp 0c38152d… · scaffold-contract
  SCAFFOLD OK · CI ubuntu 5/5 across completed runs, macOS hosted-capacity
  cancellations (E22 pattern); PR #343 MERGEABLE (BLOCKED by queued runs
  only).

## Next

Review closed: coherence review APPROVED at attempt 2 of 3 (P7/E26,
`review-findings.md` attempt-2 record) — F1 folded/verified 191bbc5, F2
refuted with evidence upheld, D4 items informational (owner scope). Nothing
remains in relay scope: PR #343 awaits the owner's explicit merge decision
(repo hard rule); roadmap row 01 settles to `done` at merge, not before
(unit-route confirms). This file's `## Next` stays a vestige pointer —
superseded by the relay baton
(`.agentic-workflow/relays/01-rust-tooling/status.md`).

## References

- [#236 — [Feature] Migrar docpars/docopts a tooling propio en Rust](https://github.com/gtrabanco/dotSloth/issues/236) · Closes #236 at PR time
- PR [#343](https://github.com/gtrabanco/dotSloth/pull/343) — this unit's PR
  against `main` (`Closes #236`, inert keyword — issue closed 2026-07-08)
- [#237](https://github.com/gtrabanco/dotSloth/issues/237), [#238](https://github.com/gtrabanco/dotSloth/issues/238) — consumer units
- `docs/ROADMAP.md` § Features rows 01-03 · `docs/features/SHIP_DECISIONS.md` (deferral rationale) · `docs/LOGS.md` fm0 2026-12-22 (stack verdict)
- `scripts/core/src/docs.sh:83-107` — the parsing surface this unit targets
