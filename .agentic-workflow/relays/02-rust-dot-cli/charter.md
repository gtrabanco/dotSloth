# Relay — 02-rust-dot-cli

goal: Build unit 02 `rust-dot-cli` (roadmap row 02, issue #237) through relay
legs — migrate the `dot` command from Bash to a Rust `dot-cli` crate with
clap-rs parsing, docparser-based usage match in dot's own dispatch path, and a
behavior-identical `bin/dot` exec shim, plus the CI cargo job (D3).

Unit doc (authoritative plan, acceptance criteria, tasks):
`docs/features/02-rust-dot-cli/SPEC.md`

Finish line: all five phases (P1–P5) executed and evidenced; every AC
(AC1–AC10, `## Acceptance criteria`, frozen ac-hash
`f5d8eef01b79eed2425839cd94527f86bc2f0ceb8fefe0a2b184dd7a1e5e6a82`)
command-verified; coherence review APPROVED (bounded), close-out ladder run —
push branch, open PR with `Closes #237`, post the `/review-change` receipt at
the PR head, record `Review: receipt current at <40-hex> · pr <url>`, `relay
check` PASS, baton `State: Complete`.

Boundaries: the unit doc's `## Non-goals` (referenced, not restated) — no
`bin/up` migration, no docopts/recipe/installer sweep, no release/distribution
work, no `scripts/core/src/*.sh` edits, no visible-CLI changes.

Leg order (triage-cut, `## Triaged steps` + `## Tasks`): P1 → P2 → P3 → P4 →
P5 → coherence review (attempt 1 of 3). One phase per leg; never two. Tiers:
from `runner relay tiers` (catalog: implement cheap, tests/evidence/review
strong).
