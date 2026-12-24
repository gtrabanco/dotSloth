# Baton — 13-sloth-single-binary

State: Active
Legs: 4 → 5
Phase: P5
Location: branch `feat/13-sloth-single-binary` @ d3edb96 (P4) + relay docs commits (pushed to origin; worktree
`../dotSloth-feat/13-sloth-single-binary`)
Progress: P1 + P2 + P3 + P4 complete.
- P1: `sloth-cli` + `sloth-lib` scaffolded, env-config (D3/D4) green,
  bundle/extract/manifest (D2), CI surface extended.
- P2: `sloth dot` side-pass (AC2 D3 override first-searched via
  `dot_cli::dispatch`; AC3 parity to the `bin/dot` oracle), `sloth up`
  through the sloth interpreter (D6) with the D4 binary-side
  `DOT_UP_EXTENSIONS` filter + `--split` pass-through (AC6), `sloth sloth`
  runner paths (AC4/D7), `bin/sloth` unit-02-pattern shim (binary-first →
  legacy fallback, `DOT_SLOTH_LEGACY=true` escape hatch, pre-P2 byte parity).
- P3: native `sloth open`/`pbcopy`/`pbpaste` (`launcher.rs` + `clipboard.rs`,
  INV-011 selection rules), the three `bin/{open,pbcopy,pbpaste}` binary-first
  shims with their pre-P3 bodies preserved as the fallback (D5) and
  `DOT_{OPEN,PBCOPY,PBPASTE}_LEGACY` escape hatches; `open`'s self-exclusion
  honored by re-entering the shim with `SLOTH_BIN_MODE=open`.
- P4: native `sloth self-update` (`self_update.rs`: `self_update` crate
  GitHub backend via the custom ReleaseSource seam, A1 template
  `sloth-{tag}-{os}-{arch}.tar.gz`, rename-into-place replace; failed check
  or download exits 1 and leaves the binary untouched; `SLOTH_UPDATE_PATH`
  override). Docs: `rust/README.md` sloth-cli + sloth-lib contracts (CLI
  table, D3/D4 env contract, A1 updater contract, shim/fallback contract,
  library use), root `README.md` `## The sloth binary` (usage, env table,
  self-update, fallback contract). fmt/clippy climate clean.
Evidence: SPEC Log E24–E31, G3 (diff-guard exception recorded); obligations
O6, O7, O8 verified.
Remaining work: P5 only — PR `Closes #342` + green gate + green CI, roadmap
rows 13 → `done · [#<PR>]` in both ROADMAP files (AC13). Then the coherence
review (leg 6, attempt 1 of 3).
Checks: workspace `cargo test --locked` 209 pass / 0 fail (198 at P3 + 11
P4: self_update battery 9 + 2 listing-parser unit) · `cargo fmt --check` 0 ·
`cargo clippy --all-targets -- -D warnings` 0 · `cargo build --locked
--release` 0 · repo gate (charter env) lint + static_analysis 0 ·
`git diff --exit-code -- bin/dot bin/up` clean · `sloth --help` 0,
`sloth <sub> --help` 0, `sloth bogus` 2 · live `sloth self-update` against
api.github.com exit 1 `no release found with an asset for target
linux-x86_64` (no published Release yet — AC7 live run stays manual).
Review: none yet — first review leg is leg 6 (coherence review attempt 1
of 3).
Blockers: none.

Pointers for leg 5:
- `rust/Cargo.lock` carries the `self_update` crate graph (+2018/-191 lines;
  `sloth-cli` deps: clap, docparser, dot-cli, sloth-lib, self_update 1.4.0
  with `default-features=false`, features github/archive-tar/
  compression-tar-gz/rustls/reqwest; dev: tar + flate2 for the battery).
  Committed at d3edb96.
- The updater's listing fetch needs a product user agent (`sloth-cli/<ver>`):
  GitHub's API answers 403 to the crate default `self-update/<ver>`. That is
  why the fetch is a `custom::Update` ReleaseSource injecting
  `ReqwestClient` (TLS included) rather than a std TcpStream.
- A1 template is documented in `rust/README.md` and asserted by the battery
  test `repo_asset_naming_matches_the_release_unit_contract` (also asserts
  `DOT_SCRIPTS_DIR` is documented) — keep both strings when editing docs.
- The battery's loopback release server serves `.tar.gz` payloads verbatim
  (a lossy UTF-8 rewrite over gzip bytes corrupts the stream — that was a
  real bug found during P4; only text routes get `{BASE}` substitution).
- P4 diff-guard exception is SPEC G3 (2998 lines / 8 files incl. the lockfile
  churn, tests-first).
- PR body must say `Closes #342`; roadmap rows 13 in `docs/ROADMAP.md` and
  `docs/features/ROADMAP.md` read `13 | sloth-single-binary | done |
  [#<PR>]`-shaped after P5. CI: `.github/workflows/ci.yml` cargo job carries
  sloth-cli (P1). `gh pr checks <PR-url>` must be green on ubuntu.
