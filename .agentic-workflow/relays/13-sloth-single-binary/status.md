# Baton — 13-sloth-single-binary

State: Active
Legs: 1 done (P1) → 2
Phase: P2
Location: branch `feat/13-sloth-single-binary` @ e549907 (worktree
`../dotSloth-feat/13-sloth-single-binary`; pushed to origin)
Progress: P1 complete — `sloth-cli` scaffolded (lib + honest clap stub bin)
with `env_config.rs` green (D3 first-searched `resolve_scripts_dir` +
D4 `up_extensions` parser; battery red→green proven by mutation probe) and
`sloth-lib` scaffolded (build.rs muted bundle 140 files + modes ledger,
`Bundle` recursive manifest/get, `bundled_path`, byte-exact idempotent
`extract`); workspace members + Cargo.lock updated (+11 crates: include_dir
0.7.4, sha2 0.10.9); CI cargo job surface extended (O2).
Evidence: SPEC Log E7–E11; O1 O2 O7 verified (O3–O6, O8 remain).
Gaps: P2–P5 (side-pass dot/up + shim; native passthroughs + runner docs+
self-update; PR + roadmap rows). Soonest AC surface still unimplemented:
binary subcommands (`sloth dot`), `bin/sloth` shim.
Checks: env_config_tests 7/7 · bundle_tests 7/7 · workspace
`cargo test --locked` 133 pass / 0 fail (119 prior + 14 new) ·
`cargo fmt --check` 0 · `cargo clippy --all-targets -- -D warnings` 0 ·
repo gate (charter env) lint+static_analysis 0 · scoped tier
`ceremony tier classify` standard / signals [] (E4 promise closed) ·
sloth-cli bin smoke: --help exit 0, unknown-arg exit 2.
Review: none yet — first review leg is leg 6 (coherence review attempt 1
of 3).
Blockers: none.

Pointers for leg 2:
- Env footgun: fresh worktree needs `cargo build --locked --release` from
  `rust/` before the full battery (dot-cli shim test wants the release
  binary); normal incremental runs are fine afterwards.
- include_dir embeds contents only — sloth-lib's modes ledger pattern is
  the reference if P2+ ever embeds anything new.
- D6 delegation shape and the shim battery's byte-identity requirement are
  in SPEC § Design contract (runner.rs/passthrough.rs paragraphs).
