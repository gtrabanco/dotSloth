# Baton — 13-sloth-single-binary

State: Active
Legs: 5 → 6
Phase: done
Location: branch `feat/13-sloth-single-binary` @ a15641f (P5 delivery head
4e259e5 + packet commit) — PR #348 open, delivery head 4e259e5 (pushed to
origin; worktree `../dotSloth-feat/13-sloth-single-binary`)
Progress: P1 + P2 + P3 + P4 + P5 complete; PR #348 open with `Closes #342`;
roadmap rows 13 → `done · [#348]` in both ROADMAP files.
- P1: `sloth-cli` + `sloth-lib` scaffolded, env-config (D3/D4) green,
  bundle/extract/manifest (D2), CI surface extended.
- P2: `sloth dot` side-pass (AC2/AC3), `sloth up` via the sloth interpreter
  (D6) with the D4 binary-side `DOT_UP_EXTENSIONS` filter + `--split`
  pass-through (AC6), `sloth sloth` runner paths (AC4/D7), `bin/sloth` shim.
- P3: native `sloth open`/`pbcopy`/`pbpaste` (`launcher.rs` + `clipboard.rs`,
  INV-011), the three binary-first shims with pre-P3 bodies preserved (D5),
  `SLOTH_BIN_MODE=open` re-entry for self-exclusion.
- P4: native `sloth self-update` (`self_update` crate, A1 template,
  rename-into-place, `SLOTH_UPDATE_PATH`), docs (`rust/README.md` sloth-cli +
  sloth-lib contracts, root `README.md` `## The sloth binary`).
- P5: PR #348 (`Closes #342`), roadmap rows 13 → done, obligations ledger
  closed 8/8, and the CI-discovered defects fixed (see below).
Evidence: SPEC Log E24–E38, G3; obligations O1–O8 all `verified`
(`relay obligations` → 8/8 PASS).
Checks: workspace `cargo test --locked` 209 pass / 0 fail · `cargo fmt --check`
0 · `cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked
--release` 0 · repo gate (charter env) lint + static_analysis 0 ·
`git diff --exit-code -- bin/dot bin/up` clean. CI run 51672305188 at
4e259e5: ubuntu `🦀 Rust (dot-cli + sloth-cli workspace)` + Build/Tests/Lint/
Format/Static-analysis green; macOS arms cancelled on hosted-runner capacity
(environment, no code delta).
Review: none yet — leg 6 is coherence review attempt 1 of 3. Review attempts
used: 0 of 3.
Blockers: none.

CI notes (the runner is stricter than a local tree — three real defects were
fixed this leg at b5f9fd7 / 4e259e5):
- The ubuntu runner ships `/usr/bin/open`; the launcher's PATH scan wins over
  the xdg-open branch. The open-path fixtures now use a tools-only PATH
  (`system_tools_path` — bash/env/dirname/basename/which/grep/sed/tr/cat/uname,
  no `open`).
- A PR checkout has no local `main` ref: the pre-P3/pre-P2 oracles resolve
  `base_ref()` (`main` → `origin/main` → `HEAD^`).
- The bundle mode ledger canonicalizes to 0755/0644 (exec bit or not); the
  checkout's own umask (0775/0664) must not leak into the release contract.
- Shim spawns share `run_shim` (retries `ExecutableFileBusy`).
- CI is `workflow_dispatch`-only on main: dispatch it explicitly on the branch
  (`gh workflow run ci.yml --ref feat/13-sloth-single-binary`) and read the run.

Pointers for leg 6 (the coherence review):
- Review target: the whole relay result against the charter + unit doc
  (`docs/features/13-sloth-single-binary/SPEC.md`, AC1–AC14, frozen ac-hash
  `080fa8ec…`) + CLAUDE.md; findings go in the unit's `## Findings` table and
  the log; verdict recorded in `status.md`.
- AC13's evidence is CI run 51672305188 (ubuntu green, macOS cancelled on
  capacity); AC7's live-Release run and AC14's macOS half are recorded gaps
  (SPEC E29/E31) carried by the release unit — not review blockers unless the
  reviewer can show a missing in-scope obligation.
- Diff-guard exceptions G1/G2/G3 (SPEC Log) are the recorded tests-first
  breach cases — review them, do not re-litigate the phase split.
- PR body/head: https://github.com/gtrabanco/dotSloth/pull/348 at 4e259e5.
  `Closes #342` present.
