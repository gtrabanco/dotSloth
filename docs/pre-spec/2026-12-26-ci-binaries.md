# pre-spec — 2026-12-26-ci-binaries

```text
pre-spec@1
field | value
id | 2026-12-26-ci-binaries
request | "--from-issue #346"
shape | feature
elicitor | glm
implementer | glm
same-family | single-family pi-web session (GLM, qdiv0 provider) — one family had to run both; declared, research receipts and the owner's issue text mitigate
questions | none — the issue body answers the scope (release pipeline, versioning decision named as an owner decision point), the non-goals, and the acceptance; the versioning gap is closed unit-side with a researched default, unit-only, recorded as D1/A1 — correctable by the owner before the first release
```

## Checklist (elicitation-checklist@1, feature family + any)

| field | applies-when | value | provenance | receipt |
|---|---|---|---|---|
| user-scenario | always | A maintainer merges a PR into `main` touching binary-affecting paths; GitHub Actions builds `dot`/`sloth` per platform/arch, publishes a tagged release with checksums + a movable stable marker; CI also runs green automatically on pushes/PRs again | request (issue #346 § Goal, § Acceptance) | issue #346 body (forge-read 2026-12-26) |
| non-goals | always | Do not change what `dot` installs or how the installer works (#347); `dot core update` behavior untouched (only that releases must be consumable); shell-script releases/version line untouched | request | issue #346 § Out of scope |
| observation | always | `gh workflow run`-free pushes: a `main` push touching `rust/` produces a GitHub Release whose assets list `dot-*`/`sloth-*` per {os,arch}; docs-only push → no build (path filter); `gh run list` shows CI green without dispatch | request | issue #346 § Acceptance; `.github/workflows/ci.yml:9-28` (commented push/PR triggers) |
| lane-collision | always | No other unit occupies `.github/workflows/` on an open branch; unit 02/13 own merged CI cargo-job changes (PRs #344/#348 merged) | repository | docs/features/ROADMAP.md (statuses); `git worktree list` (single worktree) |
| reversibility | always | Reverting the workflow diffs restores today's dispatch-only state; a published release is removable in the forge UI | repository | workflow files are plain YAML; no data migration |

## External research receipts

- **FreeBSD hosting**: GitHub-hosted runners support Linux/macOS/Windows only; no FreeBSD image and no plans (Qiita 2024 verification; figma/actions-freebsd-VM exists only as a self-hosted VM action). Cross-compilation from Linux is the route: `cross` (cross-rs) ships Docker images for `x86_64-unknown-freebsd` and (recent) `aarch64-unknown-freebsd`.
- **Question**: FreeBSD arm64 (`aarch64-unknown-freebsd`) cross-image maturity varies by cross-rs release — treated as a task-level uncertainty: P2 attempts the 6-combo matrix with `cross`; if the arm64/freebsd leg is unavailable at the pinned cross version, the S4/F1 fallback (recorded FreeBSD gap, x86_64 shipped) executes. This is a *deferred-build* risk, not a design question: the AC acceptance path (AC6) covers both outcomes.
- **QEMU slip to explore if native arm64 macos-14 exists**: macOS arm64 runners (macos-14+) could produce `aarch64` natively — simplifies macOS leg. Same task-level check at P2, against the currently documented runner images.
