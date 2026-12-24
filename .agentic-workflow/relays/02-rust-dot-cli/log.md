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
