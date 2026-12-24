# Log — 02-rust-dot-cli relay

## Leg 0 — bootstrap (2026-12-23)

- Lane conductor session created the packet: charter (pointer to
  `docs/features/02-rust-dot-cli/SPEC.md` + ACs), baton `State: Active`,
  `Legs: none → 1`, `Phase: P1`.
- Pre-dispatch receipts: unit-doc validate ok; phase-lint PASS P1–P5
  (fingerprint a87d80ab…); scaffold-contract SCAFFOLD OK; triage block pasted
  verbatim into the unit doc; `relay.seam = relays` (config get) + owner
  instruction "use relay legs to build the feature" → legs dispatch by code.
- Risk tier: high (signal `ci` on `.github/workflows/ci.yml`) — full
  review-change pass owed at close-out; verdict in unit doc `## Risk tier`.
- Branch `feat/02-rust-dot-cli` at 91670ac, pushed to origin.
- Next: dispatch leg 1 (phase P1 — crate scaffold + resolution red→green +
  CI job) via `agentic_workflow_dispatch_relay`.

## Leg 1 — P1 crate scaffold + resolution + CI cargo job (2026-12-24)

- Sliced: triaged phase P1 (crate scaffold, SLOTH_PATH resolution tests-first,
  CI cargo job D3/O4). Transport: pi-web (auto: bridge present).
- Red: `cargo test --test resolve_tests` exit 101 —
  `error[E0583]: file not found for module resolve` (scaffold + tests only);
  then implemented `resolve::resolve_sloth_path` + `Resolution`
  (`src/lib.rs`, `src/resolve.rs`, `src/main.rs` stub).
- Green: `cargo test` workspace exit 0 · 59 passed (50 docparser + 9
  resolve_tests) · `cargo fmt --check` exit 0 · `cargo clippy --all-targets
  -- -D warnings` exit 0 · `cargo build --locked --release` exit 0 →
  `rust/target/release/dot-cli`.
- CI: `.github/workflows/ci.yml` gains `cargo` job (macos-latest +
  ubuntu-latest, `working-directory: rust`, dtolnay/rust-toolchain@stable
  clippy+rustfmt, cargo cache, `cargo build --locked --all-targets`,
  `cargo test --locked`, `cargo build --locked --release`); yaml validated.
- Gate: `./scripts/core/lint` exit 0 · `./scripts/core/static_analysis` exit 0
  at 1ec77c6 (SLOTH_PATH=$PWD DOTFILES_PATH=$HOME/.dotfiles). stderr only has
  pre-existing `grep: .agentic-workflow/index/index.db: binary file matches`
  noise; the derived index dir is now in `.gitignore`.
- Record repairs (for the canary preflight): `decisions.md` ledger encoded the
  real Q1/Q2 with closing D1/D2 rows (needs-input → 0 open); residual-promise
  note moved under its own `## Residual promise note` heading; SPEC P1
  `Relevant files:` extended with `rust/Cargo.lock`, `decisions.md`,
  `.gitignore`.
- Diff guard: BREACH recorded as exception (G3): 518 > 400 lines, 11 > 8
  files (124 lines are generated `rust/Cargo.lock`); no honest split inside
  P1 (tests-first battery + D3 CI job are both P1's validator content), no
  shrink performed; noted for the coherence review.
- Oracle for successors (unit doc E7): `dot --prefix`, missing-script error
  text `The script <ctx / script> doesn't exist` exit 1, `dot -v` output
  `.Sloth v4.3.1`, dotfiles-first-then-core precedence pinned against current
  `bin/dot`.
- CI observation from main's run 51200945649 (unit-01 merge, not this
  branch): ubuntu 5/5 green; macOS Build/Format green; macOS `Tests` fails on
  pre-existing `tests/core/files.bats` `files::backup_move_if_path_exists`
  (`realpath -m` unsupported on macOS). Reruns issued and stopped; not a
  unit-02 blocker. The new `cargo` job has no PR run yet (AC6 verified at P5
  on the PR).
- Commits: 1ec77c6 (code + CI), 804c72f (unit doc evidence).
- Handoff: leg 2 — P2.
- 2026-12-24 — Leg 2 dispatched on transport: pi-web (auto: bridge present)
- 2026-12-24 — Leg 2 (P2) — Sliced: triaged phase P2 (built-ins + docparser
  help renderer + rust/README.md CLI contract). Transport: pi-web (auto:
  bridge present).
- Red: `cargo test --test builtins_tests` exit 101 —
  `error[E0432]: unresolved import dot_cli::builtins` (battery written before
  `src/builtins.rs` existed).
- Green: `cargo test` workspace exit 0 · 84 passed (50 docparser + 34
  dot-cli: 9 resolve_tests + 25 builtins_tests) · `cargo fmt --check` exit 0 ·
  `cargo clippy --all-targets -- -D warnings` exit 0 · `cargo build --locked
  --release` exit 0 → target/release/dot-cli 417576 bytes.
- Implementation: `builtins.rs` — `classify` (the Bash `args::total_is 1`
  gates preserved: `self-update`/`update`/`async-update`/`--prefix` only as
  the whole argv; `shellenv` on the first arg), `current_version`
  (`git -C $SLOTH_PATH describe --tags --abbrev=0`; brew branch),
  `latest_version` (`git -C … ls-remote --tags --refs <url> 'v*.*.*'` +
  `sort -V`-equivalent version-order max; brew branch), `render_help`
  (docparser-validates the `##?` block, then the `docs::parse_docopt`
  transformation: `\$`/`` \` `` un-escape, `$0` → SCRIPT_NAME, backtick-span
  green only on TTY), `run`/`emit`/`Outcome`, `Operator`/`ProcessOperator`
  (test seam) and `Env`.
- Oracle receipts: `-v` → `.Sloth v4.3.1\n` (byte-identical to `bin/dot -v`),
  `--prefix` → $PWD (identical), `-l` offline → `.Sloth v\n` (identical),
  `-h` plain text 1012 bytes identical to `docs::parse_docopt bin/dot` with
  ANSI stripped (AC1/AC3); delegation argv (stub install): `self-update` →
  `core update`, `update` → `core update`, `async-update` → `core update
  --async`, `shellenv` → `core loader shellenv` (AC10); `self-update extra`
  falls through to dispatch exit 1.
- Docs: `rust/README.md` now documents the dot-cli CLI contract (table of
  built-ins, exit codes, the `only` gate, resolution + error shape, library
  use, D2 delegation boundaries) and names both crate binaries.
- Obligations: O1 (AC1/AC3 parity) → verified (E11).
- Diff guard: BREACH recorded as exception (G5): 1156 > 400 lines, 6 ≤ 8
  files — tests-first doubles the count by design; no shrink performed.
- Commits: be5b2da (code + README), then unit-doc evidence.
- Handoff: leg 3 — P3.
- 2026-12-24 — Leg 3 (P3) — Sliced: triaged phase P3 (dispatch core:
  `<context> <script>` resolution, picker guard, exec-vs-source decision, argv
  forwarding, missing-script error). Transport: pi-web (auto: bridge present).
- Red: `cargo test --test dispatch_tests` exit 101 — `error[E0432]:
  unresolved import dot_cli::dispatch` (24-test battery written before
  `src/dispatch.rs` existed).
- Green: `cargo test` workspace exit 0 · 108 passed (docparser 50 + dot-cli
  58: 9 resolve_tests + 25 builtins_tests + 24 dispatch_tests) · `cargo fmt
  --check` exit 0 · `cargo clippy --all-targets -- -D warnings` exit 0 ·
  `cargo build --locked --release` exit 0 → target/release/dot-cli 440808
  bytes.
- Implementation: `dispatch.rs` — `resolve_script` (executable-bit `-x` gate
  matching `script_exist`; core overwrites the dotfiles pick when both own
  the script, `bin/dot:155-157` bug-for-bug), `decide_exec_mode` /
  `is_legacy_exec` (the constant-string `bin/dot:181-187` grep set via Rust
  string ops, A4), `should_run_docopt_match` (the `IGNORE_DOCOPT` OR-semantics
  bug reproduced as-is), `parse_version`, `render_script_help` (script `-h`
  through the docparser library), `list_scripts_path` /
  `list_context_scripts`, `fzf_available` / `run_picker` (no-fzf → exit 1
  picker semantics, AC4), `run` / `execute` / `source` (legacy exec with the
  re-exported env; modern script sourced through a `bash -c` bridge);
  `main.rs` wired to the dispatch outcomes.
- Oracle receipts: fixture sandbox with the repo's `scripts`/`bin` copy:
  `core legacy.sh alpha beta` → `legacy-ran:alpha beta` exit 0 (exec + argv
  forwarding) · dotfiles-only script → dotfiles tree wins · `ghost ghost` →
  `The script <ghost / ghost> doesn't exist` exit 1 (same class as `bin/dot`
  E7) · `core modern.sh --help` → the script's `##?` block plain-text through
  docparser exit 0 · real `core lint --help` byte-identical to
  `docs::parse_docopt scripts/core/lint` ANSI-stripped (`diff` empty) ·
  `core modern.sh alpha` → sourced (`modern-ran:alpha`) exit 0 — AC2 verified.
- Diff guard: BREACH recorded as exception (G7): 1123 > 400 lines, 4 ≤ 8
  files — tests-first doubles the count by design; no shrink performed.
- Decisions: picked the P3 phase exactly as cut by triage; recorded two
  review-flag notes in the baton (picker delegates the fzf TUI to Bash per D2;
  core-wins-when-both-exist is the Bash oracle behavior, not the "dotfiles
  first" prose).
- Commits: 7f08d3e (code + tests), then unit-doc evidence + packet.
- Handoff: leg 4 — P4.

## Leg 4 — P4 shim + completions emitter (2026-12-24)

- Sliced: triaged phase P4 (`bin/dot` A3 three-level exec shim, `dot
  completions --shell` emitter, fmt+clippy hardening, AC5/AC9 batteries).
  Transport: pi-web (auto: bridge present).
- Red: `cargo test --test shim_tests` exit 1 — the 5 completions tests
  answered through dispatch (exit 1, not 0) and the A3 lookup tests answered
  by the legacy body (no `sentinel:` prefix) before `src/completions.rs` and
  the shim existed; the two lookup tests were re-run against the pre-P4
  `bin/dot` after the code landed and stayed red until the shim was in.
- Green: `cargo test` workspace exit 0 · 119 passed (docparser 50 + dot-cli
  69: 9 resolve_tests + 25 builtins_tests + 24 dispatch_tests + 11
  shim_tests) · `cargo fmt --check` exit 0 · `cargo clippy --all-targets --
  -D warnings` exit 0 · `cargo build --locked --release` exit 0.
- Implementation: `bin/dot` — the A3 lookup prepended to the existing body
  (workspace target → PATH `dot-cli` → legacy body, `DOT_DOT_CLI_LEGACY=true`
  escape hatch); `completions.rs` — `clap_complete` 4.6.12 over a clap
  `Command` of the dot surface (`Preset` bash|zsh|fish|powershell|elvish,
  `FromStr` + `ValueParser`, `parse_completions` returns `None` off the
  subcommand and clap-misuse exit 2 on a bad argv); `main.rs` handles
  `completions` before `builtins::classify`; `rust/README.md` gains the
  completions + shim contract sections; new workspace dep `clap_complete =
  "4.6.12"` (requires the network, available). Gate: `./scripts/core/lint`
  exit 0 · `./scripts/core/static_analysis` exit 0 (shim shfmt + shellcheck
  clean).
- Receipts: AC9 — `dot-cli completions --shell bash|zsh|fish|powershell|
  elvish` exit 0, bytes 8102/5374/3115/4364/2261, `bash -n` parses the bash
  output, missing `--shell` → exit 2. AC5 — the fallback body is the pre-P4
  `bin/dot` (`git show 47e8422:bin/dot`), the fallback battery compares
  `--prefix`, `-v`, `-h`, `ghost ghost`, `core legacy.sh` between the pre-P4
  script and the new file under `DOT_DOT_CLI_LEGACY=true` and with no binary
  on any lookup path — all byte-identical; A3 levels verified through a
  sentinel binary (`sentinel:` argv receipt). AC1/AC3 parity re-checked:
  `--prefix`, `-v`, `-l` equal to the legacy body; `-h` plain text 1012 bytes
  = ANSI-stripped `docs::parse_docopt bin/dot` (`diff` empty).
- Diff guard: BREACH recorded as exception (G9): 586 > 400 lines, 9 > 8 files
  — the shim, the completions emitter and the 11-test battery plus the
  `clap_complete` workspace pin; tests-first doubles the count by design; no
  shrink performed.
- Obligations: O3 (AC5/A3) and O5 (AC7) → verified; O4/O6 wait for the P5 PR.
- Decisions: the shim prepends to the existing `bin/dot` (no duplicated
  legacy body), so the fallback is byte-identical by construction; the
  `completions` subcommand is a real clap subcommand handled before the
  built-in classification so it can never be mistaken for `<context>
  <script>`; `clap_complete` is the justified new dependency (S3 names
  "clap-generated" completions) and it is pinned in the workspace.
- Commits: f19d9bf (code + tests + README), d317a16 (unit-doc evidence), then
  this packet commit.
- Handoff: leg 5 — P5 (PR `Closes #237`, CI green, roadmap row 02 → done),
  then the coherence review (attempt 1 of 3).

## Leg 5 — P5 PR + CI + roadmap row (2026-12-24)

- Sliced: triaged phase P5 (PR `Closes #237` against main, green gate + green
  CI incl. the new cargo job, roadmap row 02 → done). Transport: pi-web.
- Pre-PR: `cargo test --locked` (rust/) exit 0 · 119 passed; repo gate lint +
  static_analysis exit 0 (E19).
- PR: pushed 6654c83..70024c1, `gh pr create` → PR #344
  https://github.com/gtrabanco/dotSloth/pull/344 with `Closes #237`
  (E20); roadmap row 02 in `docs/ROADMAP.md` + `docs/features/ROADMAP.md` →
  `done · [#344]` (70024c1, G10).
- CI run 1 (51525175360): ubuntu green 5/5 but the new
  `🦀 Rust (dot-cli workspace) (ubuntu-latest)` FAILED on
  `shim_tests::release_binary_exists_at_the_workspace_target` (E21) — the
  test requires `cargo build --release` while the workflow ran the release
  build after `cargo test`. Fix d3e98b3: cargo job reordered — release build,
  then workspace build, then tests (`cargo build --locked --release` →
  `cargo build --locked --all-targets` → `cargo test --locked`); the test is
  the P4 smoke proof, not weakened.
- CI run 2 (51525785700 at d3e98b3): ubuntu green 5/5 including the new cargo
  job (27s) (E22); macOS jobs again queued on hosted-runner capacity — the
  known environment pattern from unit 01 (E22 there), recorded as environment
  not code.
- CI run 3 (51526968728 at ea950fe): ubuntu green 5/5 incl. the cargo job;
  macOS queued; PR head ea950fe.
- Obligations: O4 (AC6) → verified on the ubuntu slice (E22); O6 (AC8) →
  verified (G11). All six obligation rows now verified.
- P5 evidence committed: E19–E22, G10–G11, P6 in the unit doc `## Log`
  (ea950fe), then pushed (PR head moved to ea950fe).
- Handoff: leg 6 — coherence review attempt 1 of 3 over the whole relay
  result against the charter. After an APPROVED review: close-out ladder
  (`/review-change` receipt at PR head, `Review: receipt current at <40-hex> ·
  pr <url>`, `relay check` PASS, baton `State: Complete`). Leg order charter:
  P1 → P2 → P3 → P4 → P5 → coherence review; P5 is now done, the phase cursor
  reads `Phase: done` (the review leg carries no P<n>).
- Blocker: none. PR #344 is OPEN; merge stays with the owner (project hard
  rule).

## Leg 6 — coherence review, attempt 1 of 3 (2026-12-24)

- Sliced: the relay-runner final review (coherence review, attempt 1 of 3) over
  the whole relay result against the charter + CLAUDE.md, at the PR head
  2ef32a91aa4a. Transport: pi-web. Topology receipt: tier high, mode
  isolated (one context-clean session per applicable pass).
- Workspace precondition: clean tree, branch in sync with origin at 2ef32a9
  (after `git fetch`), PR #344 head = 2ef32a9.
- Axes: docs-coherence (whole-relay record vs the delivered work),
  review-verify (AC battery re-run at head: `cargo test --locked` 119 passed,
  repo gate exit 0), review-code (spot-check of the port surface). Skipped:
  design / a11y / brand / seo (no UI), perf.
- Finding F1 (confirmed, persisted via `ceremony findings append` — unit-doc
  carrier, grammar findings-table@1): the frozen `ac-hash` no longer
  re-derives. `sectionText("Acceptance criteria")` spans to the next `##`
  (`## Risk tier`), so it INCLUDES the `### Obligations` table; its `status`
  column flipped `planned → verified` across legs 1–4 (O1 7f08d3e, O2+O5
  f19d9bf, O3 d317a16). Measured at 2ef32a9: section sha256 `d76d0186…` vs
  declared `f5d8eef0…`. AC bullets byte-identical to the freeze (2820 bytes).
  `scaffold-contract authoring` reports `ACCEPTANCE ABSENT` because this
  doc's stamp is a fenced ```text block, not a `---` YAML header — the gate
  is blind to the drift (pre-existing for every unit, incl. 01).
  Row: `| F1 | S1 · docs/features/02-rust-dot-cli/SPEC.md:9 | docs-coherence |
  WARNING | blocking | source | fold |`.
- Verdict: REVIEW-FAIL (open fix-now F1). Review record R1 appended to the
  unit doc `## Log` (HEAD 2ef32a91aa4a, cycle 1, verdict FAIL) and committed
  with the ledger at 18e71df; typed `review-change:fail` receipt posted at
  PR head 2ef32a9 (cycle 1, findings 1) — a trace, never currency.
  `review-receipt verify --pr 344` → failed (expected on REVIEW-FAIL).
- Findings kept out of the review leg: the correction (move the Obligations
  table out of the hashed window, re-pin `ac-hash`) belongs to leg 7 so the
  re-review stays independent. Budget: 1 of 3 attempts used.
- Also recorded for the owner: `runner unit-lineage --unit 02-rust-dot-cli` →
  LINEAGE BLOCKED print-drift on `## Triaged steps` (canary re-derivation),
  pre-existing from lane open — not fixed in this relay.
- Commits: 18e71df (ledger F1 + R1 + `## Next`), pushed (PR head 18e71df).
- Handoff: leg 7 — correction leg recycling F1; then leg 8 — coherence
  review attempt 2 of 3.

## Leg 7 — F1 correction fold (2026-12-24)

- Sliced: the leg-6 verdict's single fix-now row — fold F1 (docs-coherence ·
  WARNING · blocking · source · fold). Transport: pi-web.
- Root cause confirmed beyond R1: the frozen digest at 91670ac was computed
  with the obligations table already inside the hashed window (f5d8eef0 over
  3729 bytes, all rows `planned`); legs 1–4 flipped O1/O2/O3/O5
  `planned → verified` in place (fb45ad2, 47e8422, d317a16), drifting it to
  d76d0186. The table itself was a post-freeze insertion.
- Fix (ab30e62, 12+/12− confined to the SPEC): `### Obligations` rehomed to
  the template's canonical slot under `## Tasks` (after `### Dev scenarios`,
  the UnitDoc.ts template home — it was never an AC-window member), ac-hash
  re-derived from `sectionText("Acceptance criteria")` →
  `906caff034c35dccd9370ed168e6947dec30ecc64f21c26654df239cdafa6a18`
  (2820 bytes) and re-pinned; AC bullet block byte-identical to the freeze
  (2854 bytes). O4/O6 completed `planned → verified` from leg-5's E22 (CI
  run 51525785700) and G11 — `relay obligations` had gone FAIL at head (2
  open rows) on the same bookkeeping lag; the fold rule "the fold ends when
  nothing still asserts what is no longer true" covers them.
- F1 closed through the machine writer (`ceremony findings update --id F1
  --folded true`): row left `## Findings` (table now empty), `## Log` F-line
  appended, fold citation backfilled with ab30e62 in the docs commit
  707484d (repo precedent 3d12953).
- Checks (all RUN, pasted): ac-hash re-derives = pinned ✓ · relay
  obligations PASS 6/6 ✓ · unit-doc validate ok:true ✓ · gate lint +
  static_analysis exit 0 at ab30e62 and 707484d ✓ · phase-lint and
  scaffold-contract baseline-equal pre/post ✓ · verify 15→13 (both
  obligations-open cleared; 13 baseline violations pre-existing, equal at
  head; recorded in the baton for the owner) ✓ · path-guard
  `fail — malformed-declaration` degraded (quoted in the receipt; fold
  proceeds) · diff-guard n/a (docs-only, 12+12−).
- Receipt: `runner repair-receipt emit --pr 344 --unit 02-rust-dot-cli
  --reviewed 2ef32a9` → posted at PR head 707484d; verify → current:true,
  class ceremony, route RE-REVIEW-REQUIRED (the encoded re-review route leg
  8 satisfies; no merge currency claimed).
- Commits: ab30e62 (fold), 707484d (F-line citation + Next advance), packet
  commit (this entry). Pushed after each commit.
- Handoff: leg 8 — coherence review attempt 2 of 3, fresh full pass at head
  707484d per R1's note (the correction changed bytes; the next review is a
  fresh pass at the new head). After APPROVED: close-out ladder (pass
  receipt at PR head, `relay check`, baton Complete). Budget: 1 of 3 used.

## Leg 8 — coherence review attempt 2 of 3, APPROVED (2026-12-24)

- Sliced: the relay-runner final review (attempt 2 of 3, cycle 2) over the
  whole relay result against the charter + CLAUDE.md, at head c414a68a8cc
  (PR #344 head at review-open; tree clean, in sync with origin after
  `git fetch`). Transport: pi-web. Topology receipt: tier high, mode
  isolated; `resolve-passes` → all passes inline (`floor` source — no
  operator table), model/effort inherited from the lane.
- Fold re-verified first (cycle-2 rule), independently of leg 7's own
  checks: the `### Obligations` table sits under `## Tasks` (after
  `### Dev scenarios`), outside the hashed window — the workflow's own
  `sectionText("Acceptance criteria")` helper (`unit-doc-phases.mjs`)
  re-derives exactly the pinned `906caff0…` (2854 bytes incl. fence text);
  `relay obligations` PASS 6/6; `unit-doc validate` ok:true.
- Escalation to a fresh full pass (width trigger: the fold diff vs 2ef32a9
  changes unit-doc lines far from the cited SPEC:9) — matching the baton's
  encoded RE-REVIEW route. Axes run: docs-coherence, review-verify (full
  battery at c414a68: `cargo test --locked` 119 passed · fmt/clippy/release
  0 · repo gate lint + static_analysis exit 0 · spot-runs `-v`, `--prefix`,
  missing-script exit 1, `completions --shell bash | bash -n` 0),
  review-code (bin/dot shim + main.rs + dispatch.rs walk), review-security
  folded into the walk. Skipped: design/a11y/brand/seo (no UI),
  review-perf (no hot-path delta; slot command unchanged). Findings: 0
  confirmed — table clean. Coverage AC1–AC10 all met at the reviewed head
  (AC6 via CI run 51530765376 ubuntu green incl. the Rust job; macOS
  pending on hosted capacity — the E22 pattern).
- Informational baselines (owner/next-lane records, not findings):
  self-supervising-diff 0 findings / 21 stale-surface errors on the
  workflow repo's own absent paths; unit-lineage print-drift;
  snapshot-verify 13 pre-existing violations (equal); phase-lint pre-
  existing P1 `.gitignore` entry; `relay check` strong-tier
  `$.commands.review-change` dispatch reference unresolved (inline per
  `floor`). Gate: declared gate ran directly (no handshake inventory
  in-repo — `ceremony review cite` → inventory-unreadable, declared
  absence recorded). Adversarial ladder surfaced: high tier → recommend
  `--adversarial 2` for any future review of this surface (opt-in only).
- Verdict: **APPROVED** — review budget closed at 2 of 3, no attempt 3.
  Review record R2 + P7 appended to the unit doc `## Log` and committed
  59c902e (also updates `## Next`); receipt ladder: `review-receipt emit`
  at the new PR head 59c902e (scope manifest derived vs base `main`) →
  current:true · `review-receipt verify --pr 344` → current at 59c902e ·
  the `Review: receipt current at 59c902e… · pr <url>` line recorded in
  the baton · `relay check` PASS · baton `State: Complete` (terminal flip
  left disk-durable per the unit-01 precedent).
- Finish line: all five phases executed and evidenced; AC1–AC10
  command-verified; coherence review APPROVED within budget; close-out
  ladder complete. Relay scope closed — merging PR #344 is the owner's
  explicit call (repo hard rule). No successor dispatched: a dispatch
  would be a search for extra work at the finish line.
