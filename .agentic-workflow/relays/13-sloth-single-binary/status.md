# Baton — 13-sloth-single-binary

State: Active
Legs: 2 done (P1, P2) → 3
Phase: P3
Location: branch `feat/13-sloth-single-binary` @ 0dc4f65 (worktree
`../dotSloth-feat/13-sloth-single-binary`; origin has e549907/cfefdfb — this
leg's commits push with the next docs commit)
Progress: P1 + P2 complete.
- P1: `sloth-cli` + `sloth-lib` scaffolded, env-config (D3/D4) green,
  bundle/extract/manifest (D2), CI surface extended.
- P2: `sloth dot` side-pass (AC2 D3 override first-searched via
  `dot_cli::dispatch`; AC3 parity to the `bin/dot` oracle), `sloth up`
  through the sloth interpreter (D6) with the D4 binary-side
  `DOT_UP_EXTENSIONS` filter + `--split` pass-through (AC6), `sloth sloth`
  runner paths (AC4/D7), `bin/sloth` unit-02-pattern shim (binary-first →
  legacy fallback, `DOT_SLOTH_LEGACY=true` escape hatch, pre-P2 byte parity).
Evidence: SPEC Log E14–E19, G1 (diff-guard exception recorded); obligations
O1, O2, O3, O7 verified.
Remaining AC surfaces (P3–P5): native `sloth open`/`pbcopy`/`pbpaste`
(INV-011) + `bin/{open,pbcopy,pbpaste}` binary-first fallbacks with bodies
byte-preserved (P3); self-update (AC7/AC14) + docs (rust/README.md sloth-cli
+ sloth-lib contracts, root README usage/env/fallback) + fmt/clippy climate
(AC10–AC12) (P4); PR + roadmap rows (P5); coherence review (leg 6).
Checks: workspace `cargo test --locked` 172 pass / 0 fail (133 at P1 + 39
new: passthrough 19, runner 12, shim 8) · `cargo fmt --check` 0 ·
`cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked
--release` 0 · repo gate (charter env) lint + static_analysis 0 ·
`shellcheck -S warning bin/sloth` 0 · `git diff --exit-code -- bin/dot
bin/up bin/open bin/pbcopy bin/pbpaste` clean (only `bin/sloth` edited).
Review: none yet — first review leg is leg 6 (coherence review attempt 1
of 3).
Blockers: none.

Pointers for leg 3:
- The dots: `sloth-cli` now depends on `docparser` (runner help render),
  `dot-cli` (resolve_sloth_path / dispatch reuse — the canonical owner of the
  `<context> <script>` rules) and `sloth-lib` (extract). Cargo.lock updated.
- `DOT_SCRIPTS_DIR` is a *root* owning `scripts/<context>/<script>` (matches
  P1's env_config and SLOTH_PATH/DOTFILES_PATH). In `sloth dot`, an override
  hit runs through `dot_cli::dispatch::run` with the override as the sloth
  root (dotfiles dropped) — so the override always wins; a miss delegates to
  the install's `bin/dot` untouched.
- `bin/sloth` shim: level 1 = `$SLOTH_PATH/rust/target/release/sloth-cli`
  invoked as `sloth-cli sloth <argv…>`; level 2 = `sloth-cli` on PATH; level
  3 = legacy body. The shim battery compares against `git show main:bin/sloth`
  for `--prefix`/missing/`-h` with the binary present+ascendant and absent.
- P2 diff-guard breach recorded as exception (SPEC G1): 1765 lines / 11
  files, tests-first counted; no shrink.
- INV-011 exists in `docs/features/13-sloth-single-binary/sources.md` for the
  pbcopy/pbpaste/open selection rules; the current `bin/{open,pbcopy,pbpaste}`
  bodies are the oracles for P3 parity receipts.
