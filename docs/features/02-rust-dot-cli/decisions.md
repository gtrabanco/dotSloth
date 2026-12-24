# Decisions — 02-rust-dot-cli

open-questions@1
id | date | type | question | blocks | search-receipt | options | route
Q1 | 2026-12-23 | open-question | Dispatch architecture for the Rust dot port | dot-cli crate shape, bin/dot shim contract | owner ask 8d5d82d3; pre-spec Q1 docs/pre-spec/2026-12-23-rust-dot-cli.md | Option A: Rust front + Bash core | Option B: full Rust port with bin/dot exec shim | Option C: thin clap wrapper | design
D1 | 2026-12-23 | decision | Q1 | human-owner | ask 8d5d82d3-8aef-4af7-ad81-2f2e24a2f04f answered B-full-port | Option B: full Rust port of bin/dot dispatch into dot-cli | Option A: Rust front + Bash core | Option C: thin clap wrapper | cross-unit
Q2 | 2026-12-23 | open-question | CI cargo runner for the rust workspace (absent today) | AC6/D3 verification on the PR | INV-020 read 2026-12-23: unit-01 non-goal defers CI wiring to first consumer unit | Option a: owner provides CI infra | Option b: promote missing feature as dependency | Option c: build cargo job inside this unit | Option d: change scope AC | design
D2 | 2026-12-23 | decision | Q2 | human-owner | owner answer within the batched design ask, 2026-12-23 session | Option c: build the CI cargo job inside this unit as a prerequisite task (P1) | Option a: owner provides CI infra | Option b: promote as dependency | Option d: change scope AC | cross-unit

## Open-question count

`questions: none — no questions: every claim was settled by provenance or research`
Both design questions (Q1 architecture, Q2 CI) were asked and answered; the ledger
carries zero open rows. The heading above closes the ledger's span so prose stays
out of its grammar.

## Q&A history

- **Q1** (2026-12-23, ask 8d5d82d3-8aef-4af7-ad81-2f2e24a2f04f) — Dispatch
  architecture for the Rust `dot`. **Owner answered: Option B — full Rust port**
  (`B-full-port`). Recorded as D1 below. Q1 was also carried in the pre-spec
  (`docs/pre-spec/2026-12-23-rust-dot-cli.md`) per the elicitation layer.
- **Q2** (2026-12-23, design close) — CI cargo runner absent for `rust/`
  (INV-020, upstream unit 01 deferred CI wiring to the first consumer unit).
  Owner answered within the batched design ask: **option (c) build it inside
  this unit as a prerequisite task**. Recorded as D3 below.

## Decisions

- **D1** (2026-12-23, human-owner via ask 8d5d82d3, scope: cross-unit) —
  Dispatch architecture = **Option B — full Rust port**. The `dot-cli` crate owns
  everything `bin/dot` does today: SLOTH_PATH resolution (symlink walk,
  HOMEBREW_SLOTH/DOTLY_PATH compat), clap-based built-ins, fzf/no-arg picker,
  `<context> <script>` resolution, auto `-h/-v`, docparser-based usage match in
  `dot`'s own dispatch path, exec-vs-source decision. `bin/dot` becomes a thin
  Bash exec wrapper locating and launching the Rust binary. Discarded: Option A
  (Rust front + Bash core — keeps docopts in dot's help path and splits logic
  across languages) and Option C (thin clap wrapper — same resolution logic
  split across two languages, issue goals unreached). Docopts retirement sweep
  (recipes, install legs, scripts' sourced `docs::parse`) stays a declared
  consequence for a later unit; deep update logic (`sloth_update.sh`,
  migrations, async chain) stays Bash-owned, delegated verbatim.
  Cross-unit promotion: the integration contract any consumer (unit 03 `up`)
  follows is the workspace layout + docparser library API + `bin/dot` shim
  pattern; the binding owner doc is `rust/README.md` (workspace doc) — promoted
  there in this unit's docs phase; the ledger links, never copies.
- **D2** (2026-12-23, decide-for-me, scope: unit-only) — Subprocess boundaries:
  `git`/`brew` are invoked as subprocesses for `-v`/`-l` (aligned with INV-024);
  `core update`, `core loader shellenv`, fzf preview re-invocation and target
  script execution are delegated to the existing Bash entry points / scripts
  rather than ported into Rust. Reason: `sloth_update`'s deep semantics
  (pinning, migrations, async) are Bash-owned and unit 03+ territory; porting
  them now would grow the diff without owner ask. Deviation risk accepted:
  Rust-side `git describe` vs Bash `git::git` wrapper — same subprocess args.
- **D3** (2026-12-23, human-owner Q2, scope: cross-unit) — CI: a cargo
  build+test job (ubuntu+macos matrix, mirroring existing job structure) is
  built inside this unit as a prerequisite task (P1); promoted binding owner
  doc: `.github/workflows/ci.yml` itself (the carrier). Reason: docparser's
  non-goal deferral (INV-020) named exactly this unit as the landing point, and
  a static binary promise without CI reproducing the build would be unverified.
- **D4** (2026-12-23, decide-for-me, scope: unit-only) — Release/distribution
  (Homebrew formula, binary publishing, installer wiring) remains out of scope
  (## Future) — the shim's exec fallback keeps the old path working when the
  binary is absent, so rollout needs no installer change in this unit.
- **D5** (2026-12-23, decide-for-me, scope: unit-only) — Completions: native
  completion *generation* (`dot completions --shell bash|zsh|fish` emitting a
  clap-generated script) is delivered as a clap subcommand, but the shipped
  `shell/{bash,zsh}/completions/_dot` fallback scripts stay functional for
  context/script listing as today (they already work against the Bash core for
  anything past `dot`'s own args); swapping them for generated output is a
  documented, follow-up-neutral manual step per user, recorded in README.
  Reason: completions regeneration depends on installed binary presence, which
  the installer does not manage in this unit (D4); keeping both paths honors
  issue #237's ask without breaking existing users.

## Ask history

- Asked: Q1 (owner), Q2 (owner). Both answered; ledger scope fully closed. No
  "Decide for me" beyond D2/D4/D5 (cheap, reversible defaults, recorded).

## Assumptions

- **A1** (assumed 2026-12-23) — `dot-cli` crate name and workspace member
  placement `rust/crates/dot-cli/` (mirrors unit 01's A1 for docparser);
  correctable by the owner before consumers exist.
- **A2** (assumed 2026-12-23) — clap version stays the workspace pin (4.6.x,
  same feature set as unit 01); a bump is a normal dependency PR with receipt.
- **A3** (assumed 2026-12-23) — `bin/dot` shim resolves the binary at
  `$SLOTH_PATH/rust/target/release/dot-cli` first, then `dot-cli` on PATH, then
  falls back to the legacy inline Bash path if neither exists. Users who never
  build the workspace keep today's behavior exactly (D4's rollback path).
- **A4** (assumed 2026-12-23) — Execution-mode grep-set stays byte-equal to
  the Bash conditions in `bin/dot:162-190` (fork only for reproducible
  constant-string greps matched via Rust string ops, no regex engine added).
- **A5** (assumed 2026-12-23) — Tests use `assert_cmd` + `predicates`
  (workspace dev-deps pinned by unit 01) for CLI spawn ergonomics; unit-level
  tests cover resolution/matching modules directly.

## Residual promises

```text
residual-promise@1
surface | consumer | date | owner
dot-cli-crate | unit:03-rust-up-cli | 2026-12-23 | unit-lane
dot-cli-bin-shim | unit:04-infra | 2026-12-23 | unit-lane
ci-cargo-job | unit:03-rust-up-cli | 2026-12-23 | unit-lane
```

## Residual promise note

`dot-cli-bin-shim`'s consumer is the installer/distribution
story recorded as Future #1 in unit 01's SPEC; `unit:04-infra` is the nearest
resolvable slot — corrected whenever the owner registers that unit. All three
surfaces have named planned consumers today; none orphan.)

