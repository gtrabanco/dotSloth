#!/usr/bin/env bats
# bats file=true

# Test for the P3 documentation receipts — unit 15-ci-binaries
# (SPEC AC8, obligation O8). The runbook, the root README download pointer,
# the units 01/02 Future reconcile notes and both roadmap rows are shipped
# prose, so their contract is asserted on the files themselves.

load "../helpers/setup"

setup() {
  REPO_ROOT="${BATS_TEST_DIRNAME}/../.."
  DEVELOPERS="${REPO_ROOT}/docs/developers.md"
  README="${REPO_ROOT}/README.md"
  ROADMAP="${REPO_ROOT}/docs/ROADMAP.md"
  FEATURES_ROADMAP="${REPO_ROOT}/docs/features/ROADMAP.md"
}

# ── AC8 — the runbook section ─────────────────────────────────────────────

@test "docs/developers.md exists" {
  [ -f "$DEVELOPERS" ]
}

@test "developers.md carries the Release pipeline runbook section" {
  run doc_search '^## Release pipeline$' "$DEVELOPERS"
  [ "$status" -eq 0 ]
}

@test "runbook documents the version-bump to tag convention" {
  run doc_search 'Version bump' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'VERSION' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'git tag v' "$DEVELOPERS"
  [ "$status" -eq 0 ]
}

@test "runbook documents the fail-closed tag == VERSION gate" {
  run doc_search 'fails closed|fail-closed' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'gate' "$DEVELOPERS"
  [ "$status" -eq 0 ]
}

@test "runbook documents the A1 asset names and checksums.txt" {
  run doc_search 'dot-v<version>-darwin-aarch64\.tar\.gz' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'sloth-v<version>-darwin-aarch64\.tar\.gz' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'checksums\.txt' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'sha256' "$DEVELOPERS"
  [ "$status" -eq 0 ]
}

@test "runbook documents forge Latest and the movable stable marker" {
  run doc_search 'Latest' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'stable' "$DEVELOPERS"
  [ "$status" -eq 0 ]
}

@test "runbook documents the curl one-liner ergonomics" {
  run doc_search 'curl -fsSL' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'releases/latest/download' "$DEVELOPERS"
  [ "$status" -eq 0 ]
}

@test "runbook states the macos-arm-only support scope" {
  # The single-combo release matrix (owner decision): the runbook names the
  # supported platform and does not promise the other combos.
  run doc_search 'macOS ARM' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'darwin/aarch64' "$DEVELOPERS"
  [ "$status" -eq 0 ]
}

@test "runbook points at the release workflow and its helpers" {
  run doc_search 'release\.yml' "$DEVELOPERS"
  [ "$status" -eq 0 ]
  run doc_search 'scripts/core/release\.sh' "$DEVELOPERS"
  [ "$status" -eq 0 ]
}

# ── root README download pointer ──────────────────────────────────────────

@test "README has the releases/downloads section" {
  run doc_search '^### Releases and downloads$' "$README"
  [ "$status" -eq 0 ]
}

@test "README points at the A1 asset names and checksums.txt" {
  run doc_search 'dot-v<version>-darwin-aarch64\.tar\.gz' "$README"
  [ "$status" -eq 0 ]
  run doc_search 'sloth-v<version>-darwin-aarch64\.tar\.gz' "$README"
  [ "$status" -eq 0 ]
  run doc_search 'checksums\.txt' "$README"
  [ "$status" -eq 0 ]
  run doc_search 'macos arm' "$README"
  [ "$status" -eq 0 ]
}

@test "README carries the curl one-liner" {
  run doc_search 'curl -fsSL' "$README"
  [ "$status" -eq 0 ]
  run doc_search 'releases/latest/download' "$README"
  [ "$status" -eq 0 ]
}

@test "README no longer claims no release is published" {
  run doc_search 'no published Release' "$README"
  [ "$status" -ne 0 ]
}

# ── roadmap rows ──────────────────────────────────────────────────────────

@test "docs/ROADMAP.md row 15 is done" {
  run doc_search '^\| 15 \| `ci-binaries` \| done ' "$ROADMAP"
  [ "$status" -eq 0 ]
  run doc_search '^\| 15 \| `ci-binaries` \| in-progress ' "$ROADMAP"
  [ "$status" -ne 0 ]
}

@test "docs/features/ROADMAP.md row 15 is done" {
  run doc_search '^\| 15 \| `ci-binaries` \| done ' "$FEATURES_ROADMAP"
  [ "$status" -eq 0 ]
  run doc_search '^\| 15 \| `ci-binaries` \| in-progress ' "$FEATURES_ROADMAP"
  [ "$status" -ne 0 ]
}

# ── units 01/02 Future reconcile notes ────────────────────────────────────

@test "unit 01 Future row reconciles the 15-ci-binaries release leg" {
  run doc_search '15-ci-binaries' "${REPO_ROOT}/docs/features/01-rust-tooling/SPEC.md"
  [ "$status" -eq 0 ]
}

@test "unit 02 Future row reconciles the 15-ci-binaries release leg" {
  run doc_search '15-ci-binaries' "${REPO_ROOT}/docs/features/02-rust-dot-cli/SPEC.md"
  [ "$status" -eq 0 ]
}
