# Relay — 13-sloth-single-binary

goal: Build unit 13 `sloth-single-binary` (roadmap row 13, issue #342) through
relay legs — a single self-contained binary (`sloth-cli` crate in the existing
Rust workspace): `sloth dot|up|sloth|pbcopy/pbpaste|open|self-update`
subcommands, `DOT_SCRIPTS_DIR` (first-searched, D3) + `DOT_UP_EXTENSIONS`
(binary-side filter, D4) env config, bundled `scripts/` + `shell/` via
`include_dir` (`sloth-lib`, D2), fallback-preserving shims, docs.

Unit doc (authoritative plan, acceptance criteria, tasks):
`docs/features/13-sloth-single-binary/SPEC.md`

Finish line: all five phases (P1–P5) executed and evidenced; every AC
(AC1–AC14, `## Acceptance criteria`, frozen ac-hash
`080fa8ec82057f2970a2b88497a41af1e65fb3ed478d42bbc424b253c4e20cb1`)
command-verified; coherence review APPROVED (bounded, attempt 1 of 3);
close-out ladder run — push branch, open PR with `Closes #342`, post the
`/review-change` receipt at the PR head, record `Review: receipt current at
<40-hex> · pr <url>`, `relay check` PASS, baton `State: Complete`.

Boundaries: the unit doc's `## Non-goals` (referenced, not restated) — no
native `up` engine (row 03), no TUI, no secrets mechanism, no
`scripts/core/src/*.sh` edits, fallback bodies kept, no release/distribution
infrastructure.

Leg order (triage-cut, `## Triaged steps` + `## Tasks`): P1 → P2 → P3 → P4 →
P5 → coherence review (attempt 1 of 3). One phase per leg; never two. Tiers
(`unit-route --triage` block): implement cheap, tests/evidence/review strong.

Env notes for legs: the runner executable is
`/home/agent/.local/bin/agentic-workflow` (bun runtime; run from the
worktree root). Repo gate env: `SLOTH_PATH=$PWD
DOTFILES_PATH=/tmp/nonexistent-dotfiles`. Tests: `cargo test --locked` from
`rust/`.
