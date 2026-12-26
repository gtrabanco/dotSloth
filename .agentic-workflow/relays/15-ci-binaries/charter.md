# Charter — 15-ci-binaries

Rebuild CI automation around the Rust workspace and auto-generate binaries per
unit doc `docs/features/15-ci-binaries/SPEC.md`: re-enable CI's `push`
(path-filtered to `rust/**`, `bin/**`, `installer`, `VERSION`) and
`pull_request` triggers; a tag-driven release workflow publishing
A1-named `dot`/`sloth` tarballs with one `checksums.txt`, forge Latest and the
movable `stable` marker for {linux, darwin, freebsd} × {x86_64, aarch64};
retire the legacy jobs so the pipeline is green with the `cargo` workspace job
as its core; runbook docs + roadmap reconciliation.

The finish line is that unit doc's **Acceptance criteria** section (AC1–AC8,
frozen at triage in the doc's `ac-hash:` frontmatter line). Scope boundaries are
the doc's **Non-goals** — referenced there, not restated here.
