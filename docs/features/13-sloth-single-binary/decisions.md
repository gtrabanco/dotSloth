# Decisions — 13-sloth-single-binary

Ledger: `open-questions@1` rows (the ask stage's block) and `decision` rows
(newest last). The marker row opens the file's first block — no prose above
the entries.

```text
open-questions@1
id | date | type | question | blocks | search-receipt | options | route
Q1 | 2026-12-24 | open-question | Stack for the single binary — issue #342 says "Rust or Go"; this tree's workspace is already Rust (dot-cli merged, clap+docparser pinned) — confirm Rust in the existing workspace? | nothing proceeds without the stack (crate scaffold) | issue #342 § Goal; rust/Cargo.toml members; gh pr view 343 → MERGED (a08bcb7); docs/features/ROADMAP.md rows 01-03 | Rust in the existing workspace (recommended — reuses dot-cli/docparser/clap, no new toolchain) \| Go (clean-slate, loses the merged workspace) \| Decide for me \| Explain the options | design
Q2 | 2026-12-24 | open-question | Core-library bundling (D3, issue "preferred approach: bundle them with the binary") — is bundling `scripts/` + `shell/` into the binary at compile time the chosen target for day 1? | the P1/P3 crate layout depends on it | issue #342 § Day-1 requirements; scripts/ + shell/ directory listing; docs/features/ROADMAP.md rows 04-12 (no prior bundling unit) | bundle scripts/+shell/ into the binary via include_dir, extract to SLOTH_PATH on install/update (recommended — matches "100% distributable as a single binary") \| ship scripts alongside the binary + native update job (rejected by the issue: "no separate libraries folder") \| Decide for me \| Explain the options | design
Q3 | 2026-12-24 | open-question | `DOT_SCRIPTS_DIR` binding: does it replace the multi-dir list entirely (single-dir override) or take precedence as the first directory searched, with the dotSloth default following? | the resolution algorithm's contract (AC2) | issue #342 § Configuration ("scripts directory override"; "currently hardcoded to ${DOTFILES_PATH}/scripts + ${SLOTH_PATH}/scripts"); INV-013 (precedence today); unit 02's resolve.rs | replace-all (single directory, no fallback — strictest reading of "override") \| first-searched with dotSloth fallback (recommended — keeps "100% compatibility with the current multi-dir resolution" while adding the override) \| Decide for me \| Explain the options | design
Q4 | 2026-12-24 | open-question | `DOT_UP_EXTENSIONS` binding: the issue names it as env for "extensions/targets for up", but the tree's `up` gets its manager list from the `package::` registration system (capabilities); is day-1 binding "documented env passed through to the script layer" (the script reads it anywhere it wants) or "binary filters the manager list itself"? | AC6's up contract and P3's up battery shape | issue #342 § Configuration; bin/up:41-52 (get_all_package_managers); scripts/core/src/package.sh (registration helpers); roadmap row 06 (pm-timeouts, done) | documented passthrough (binary exports/forwards it to bin/up; the script layer's registration keeps owning semantics — recommended: parity-safe, zero Bash changes) \| binary-side filter (up battery would pin filtering logic that row 03 must then keep stable) \| Decide for me \| Explain the options | design
Q5 | 2026-12-24 | open-question | Execution transport for this unit: the owner's standing instruction covered rows 01-03 ("proceed with roadmap units 01-03 in Rust when picked up", docs/LOGS.md fm0 2026-12-22, and unit 02's "use relay legs" addendum); this unit is row 13 from issue #342 — relay legs or inline execute-phase? | the relay bootstrap decision (packet seeded or not) | docs/LOGS.md fm0 (standing instruction for rows 01-03); relay baton 02 State: Complete; relay.seam=relays | relay legs (same transport as the sibling units; fresh-context checks per phase — recommended for consistency) \| inline execute-phase (one session, no relay) \| Decide for me \| Explain the options | unit-lane
Q6 | 2026-12-24 | open-question | `bin/up`'s delegation surface: `sloth up` runs `bin/up` via `bash` or via the `sloth` interpreter (`bin/sloth`)? Today `bin/up`'s shebang is `#!/usr/bin/env sloth`, so the parity-faithful delegate is the sloth interpreter — confirm? | AC6's delegation receipt and P2's up battery | bin/up:1-2 (shebang); bin/sloth:36-47 (non-executable script delegation); issue #342 § Subcommands (up incl. --split) | invoke via the sloth interpreter path (parity-faithful — recommended) \| invoke via bash directly (faster, loses the shebang layer) \| Decide for me \| Explain the options | design
Q7 | 2026-12-24 | open-question | `sloth sloth <script> [args…]` runner subcommand: the issue defines `sloth dot`/`up`/`pbcopy`/`pbpaste`/`open`; today's `bin/sloth` also runs arbitrary scripts (`#!/usr/bin/env sloth` consumers incl. bin/up and generator scripts). Include the runner as a day-1 subcommand or keep `bin/sloth` Bash-only for it? | the subcommand surface and AC4 | issue #342 § Subcommands (runner absent from the day-1 list); bin/sloth:36-47 (script-runner body); INV-010 (shebang consumers) | keep `bin/sloth` as the Bash runner this unit (day-1 subcommands only — recommended: the issue's subcommand list is closed; the runner stays for `#!/usr/bin/env sloth` consumers) \| add `sloth sloth <script>` also to the binary (wider surface, more parity battery) \| Decide for me \| Explain the options | design
```
## Decision rows (newest last)

```text
D1 | 2026-12-24 | decision | Q1 | human-owner | ask fed8f901 (ask_user follow-up 2026-12-24) | Rust in the existing workspace (rust/Cargo.toml members; new sibling crate sloth-cli, not a fork) | Go (rejected: loses the merged dot-cli/docparser workspace and adds a second language to maintain) | cross-unit
D2 | 2026-12-24 | decision | Q2 | human-owner | ask fed8f901 | Bundle `scripts/` + `shell/` into the binary at compile time (include_dir crate in a `sloth-lib` crate); extraction to the install root at install/update time; the bundle manifest recorded as the contract a release unit consumes | Shipping scripts alongside the binary (rejected: contradicts the owner's own "no separate libraries folder" wording) | cross-unit
D3 | 2026-12-24 | decision | Q3 | human-owner | ask fed8f901 | `DOT_SCRIPTS_DIR` binding = first-searched with fallback: when set, that directory is tried first for `<context>/<script>` and for context listing; unset or no match falls through to today's multi-dir resolution (SLOTH_PATH → DOTFILES_PATH → DOTLY_PATH) | Replace-all (rejected: would break the issue's own "100% compatibility with the current script-discovery model" whenever the var is set) | cross-unit
D4 | 2026-12-24 | decision | Q4 | human-owner | ask fed8f901 | `DOT_UP_EXTENSIONS` day-1 binding = binary-side filter: when set, entries split on commas/spaces, kept = entries matching an existing `scripts/package/<name>` in the resolved scripts dirs (bundled tree included), dropped entries warned on stderr, kept list passed to `bin/up` as its `<package_managers>...` argv and the env exported as given; unset = today's behavior (no args, script auto-detects) | Documented passthrough (rejected by owner: the binary must own the filtering; the DOT_UP_EXTENSIONS→argv-list contract is the pin roadmap row 03 keeps stable) | cross-unit
D5 | 2026-12-24 | decision | Q5 | human-owner | ask fed8f901 | Relay legs (seed packet + one phase per fresh-context leg + coherence review at close), same transport as units 01/02 | Inline execute-phase turns (rejected: forgoes fresh-context checking) | unit-only
D6 | 2026-12-24 | decision | Q6 | human-owner | ask fed8f901 | `sloth up` delegates through the sloth interpreter: `exec $SLOTH_PATH/bin/sloth $SLOTH_PATH/bin/up <args…>` (parity-faithful to bin/up's `#!/usr/bin/env sloth` shebang; the interpreter's legacy body runs the docs::parse gating + source) | bash directly (rejected: drops the shebang/interpreter layer the install relies on) | cross-unit
D7 | 2026-12-24 | decision | Q7 | human-owner | ask fed8f901 | The script runner ALSO ships in the binary as `sloth sloth <script> [args…]` (wider surface accepted by owner): native paths = no-args exit 0, `-h`/`-v` render via docparser (parity with docs::parse_docopt, the unit-02 pattern), non-executable script → exec `bin/dot` argv-equal; the executable-script path (docs::parse gating + variable-export + source) delegates to `bin/sloth` with `DOT_SLOTH_LEGACY=true` so its legacy body runs byte-identically; install boundary documented: the binary's runner requires bin/sloth for the executable-source path (the runner is the owner's day-1 extension, not in the issue's closed subcommand list whose acceptance text binds) | Keeping the runner Bash-only (rejected by owner) | cross-unit
```

| D8 | 2026-12-24 | decision | R3 (review attempt 1, AC9-adjacent `help` exit code) | leg-7 runner (deciding leg per the attempt-1 verdict route) | fold E41/E42 | `sloth help [sub]` renders help and exits 0 — clap's own convention, symmetric with `--help`; keeping exit 2 (rejected: the exit-2 arm guards genuinely unknown subcommands, and a help request is not one — `bin/dot help`-style surfaces also succeed) | unit-only

```text
residual-promise@1
surface | consumer | date | owner
rust/crates/sloth-cli (library: env-config, runner passthrough, self-update) | unit:03-rust-up-cli (row 03 consumes env-config + delegation helpers for native up) | 2026-12-24 | 13-sloth-single-binary
rust/crates/sloth-lib (bundle + extraction) | row:release/distribution Future (units 01/02 `## Future` release rows consume the bundle manifest for publishing) | 2026-12-24 | 13-sloth-single-binary
DOT_UP_EXTENSIONS→argv filter contract | unit:03-rust-up-cli (keeps the contract stable in the native rewrite) | 2026-12-24 | 13-sloth-single-binary
self-update updater API | row:release/distribution Future (asset naming + channel consumed by the publishing workflow) | 2026-12-24 | 13-sloth-single-binary
```

## Assumptions

```text
assumption@1
id | date | value | correctable-by
A1 | 2026-12-24 | Release-asset name template: `{repo}/releases/download/{tag}/sloth-{tag}-{os}-{arch}.tar.gz` (os ∈ darwin|linux, arch ∈ x86_64|aarch64) — the updater documents this template in rust/README.md and the release unit may re-cut it | owner / release unit
A2 | 2026-12-24 | include_dir pinned at the workspace's edition-compatible latest stable minor (0.7.x ship at P1, exact version recorded in Cargo.lock) | owner
A3 | 2026-12-24 | `sloth dot`'s side-pass target: the resolved `bin/dot` (shim → dot-cli binary); when bin/dot points at the legacy bash body (binary absent), the shim's own fallback logic serves — passthrough parity holds either way | owner
```

## Promotions (cross-unit rows)

| decision | owner doc promoted to | when |
|---|---|---|
| D3 (env-config contract), D4 (up-extensions filter), D6 (up delegation), D7 (runner contract) | `rust/README.md` sloth-cli section (written in this unit's P4/P5 docs task) | P4/P5 |
| D2 (bundling + extraction contract, bundle manifest) | `rust/README.md` sloth-lib section (same docs task) | P4/P5 |
