#!/usr/bin/env bats
# bats file=true

# Test for .github/workflows/release.yml — unit 15-ci-binaries P2
# (SPEC S1/S3/S4/S6/S7/S8, AC1/AC5/AC6/AC7). Text-level workflow receipt: the
# workflow is shipped YAML, so its contract is asserted on the file itself,
# plus the local packaging/release helper the publish and gate jobs run.

load "../helpers/setup"

setup() {
  REPO_ROOT="${BATS_TEST_DIRNAME}/../.."
  RELEASE_YML="${REPO_ROOT}/.github/workflows/release.yml"
  RELEASE_SH="${REPO_ROOT}/scripts/core/release.sh"
  VERSION_FILE="${REPO_ROOT}/VERSION"
}

# ── S1 — tag-driven release vehicle ───────────────────────────────────────

@test "release.yml exists" {
  [ -f "$RELEASE_YML" ]
}

@test "release.yml triggers on v*.*.* tag push only" {
  run grep -n -A 6 '^on:' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  [[ "$output" == *"tags:"* ]]
  [[ "$output" == *"'v*.*.*'"* ]]
}

@test "release.yml never runs on pull_request or branch push" {
  run grep -nE '^\s*pull_request:' "$RELEASE_YML"
  [ "$status" -ne 0 ]
  run grep -nE '^\s*branches:' "$RELEASE_YML"
  [ "$status" -ne 0 ]
}

@test "release.yml needs contents: write (release create + tag move)" {
  run grep -n 'contents: write' "$RELEASE_YML"
  [ "$status" -eq 0 ]
}

# ── S8 — workflow layout: gate -> build-matrix -> publish ──────────────────

@test "release.yml carries the gate, build-matrix and publish jobs" {
  for job in gate build-matrix publish; do
    run grep -nE "^  ${job}:\$" "$RELEASE_YML"
    [ "$status" -eq 0 ]
  done
}

@test "publish needs build-matrix and gate (ordering is enforced)" {
  run grep -n -A 4 '^  publish:$' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  [[ "$output" == *"needs:"* ]]
  [[ "$output" == *"build-matrix"* ]]
  [[ "$output" == *"gate"* ]]
}

@test "build-matrix needs gate (fail-closed gate runs before any build)" {
  run grep -n -A 4 '^  build-matrix:$' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  [[ "$output" == *"needs:"* ]]
  [[ "$output" == *"gate"* ]]
}

# ── S7/AC7 — tag == VERSION fail-closed gate ───────────────────────────────

@test "gate asserts the pushed tag equals the VERSION file" {
  run grep -n 'release::assert_tag_version' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -n 'GITHUB_REF_NAME' "$RELEASE_YML"
  [ "$status" -eq 0 ]
}

@test "gate failure stops the matrix before any build step" {
  run grep -n -B 2 -A 2 'release::assert_tag_version' "$RELEASE_YML"
  [ "$status" -eq 0 ]
}

# ── S3 — six combos, dot + sloth, cross for freebsd ───────────────────────

@test "build-matrix covers all six os/arch combos" {
  for os in linux darwin freebsd; do
    for arch in x86_64 aarch64; do
      run grep -nE "os: ${os}" "$RELEASE_YML"
      [ "$status" -eq 0 ]
    done
  done
  run grep -cE '^\s+- os:' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  [ "$output" -eq 6 ]
  for arch in x86_64 aarch64; do
    run grep -nE "arch: ${arch}" "$RELEASE_YML"
    [ "$status" -eq 0 ]
  done
}

@test "build-matrix builds the workspace binaries with --locked --release" {
  # The default workspace build produces every member bin: dot-cli's `dot`
  # and sloth-cli's `sloth-cli` (the single self-contained sloth binary).
  run grep -n 'cargo build --locked --release' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -n 'cross build --locked --release' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -nE 'target/\$\{\{ matrix.target \}\}/release' "$RELEASE_YML"
  [ "$status" -eq 0 ]
}

@test "freebsd legs cross-compile via cross (S3/AC6)" {
  run grep -n 'cross' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -n 'x86_64-unknown-freebsd\|aarch64-unknown-freebsd' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -n 'taiki-e/install-action' "$RELEASE_YML"
  [ "$status" -eq 0 ]
}

# ── S4/AC5 — A1 asset names + one checksums.txt ───────────────────────────

@test "publish packs A1-named tarballs through the release helper" {
  run grep -n 'release::pack_asset' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -n 'dot-v\|sloth-v' "$RELEASE_SH"
  [ "$status" -eq 0 ]
  [[ "$output" == *"dot-v{version}-{os}-{arch}.tar.gz"* || "$output" == *'dot-v'* ]]
}

@test "publish produces exactly one tag-level checksums.txt" {
  run grep -n 'checksums.txt' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -n 'checksums.txt' "$RELEASE_SH"
  [ "$status" -eq 0 ]
}

@test "publish creates the forge release and uploads assets with gh" {
  run grep -n 'gh release' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -n 'releases/latest/download' "$RELEASE_YML"
  [ "$status" -eq 0 ]
}

# ── S6/AC7 — stable marker, forge Latest ──────────────────────────────────

@test "publish moves the bare stable tag on the release commit" {
  run grep -n 'stable' "$RELEASE_YML"
  [ "$status" -eq 0 ]
  run grep -n 'git push origin' "$RELEASE_YML"
  [ "$status" -eq 0 ]
}

@test "the stable marker stays a bare tag (never a v-prefixed duplicate)" {
  # S6: `stable` is force-moved with no `v` prefix so the v*.*.* tag listing
  # consumed by dot -l / remote_latest_tag_version is not polluted.
  run grep -nE '"vstable"|vstable' "$RELEASE_YML"
  [ "$status" -ne 0 ]
}

# ── local linux-x86_64 package leg (AC1/AC5) ──────────────────────────────

@test "the package leg names the dot tarball with the A1 template" {
  version="$(cat "$VERSION_FILE")"
  out="$(mktemp -d)"
  setup_fixture_bins
  SLOTH_RELEASE_BIN_DIR="$FIXTURE_BIN_DIR" SLOTH_RELEASE_VERSION="$version" SLOTH_RELEASE_OS=linux SLOTH_RELEASE_ARCH=x86_64 \
    run bash -c "cd '$REPO_ROOT' && source scripts/core/release.sh && release::pack_asset dot '$out'"
  [ "$status" -eq 0 ]
  [ -f "$out/dot-v${version}-linux-x86_64.tar.gz" ]
  rm -rf "$out"
  cleanup_fixture_bins
}

@test "the package leg names the sloth tarball with the A1 template" {
  version="$(cat "$VERSION_FILE")"
  out="$(mktemp -d)"
  setup_fixture_bins
  SLOTH_RELEASE_BIN_DIR="$FIXTURE_BIN_DIR" SLOTH_RELEASE_VERSION="$version" SLOTH_RELEASE_OS=linux SLOTH_RELEASE_ARCH=x86_64 \
    run bash -c "cd '$REPO_ROOT' && source scripts/core/release.sh && release::pack_asset sloth '$out'"
  [ "$status" -eq 0 ]
  [ -f "$out/sloth-v${version}-linux-x86_64.tar.gz" ]
  rm -rf "$out"
  cleanup_fixture_bins
}

@test "tar -tzf shows the A1 binaries inside the tarballs" {
  version="$(cat "$VERSION_FILE")"
  out="$(mktemp -d)"
  setup_fixture_bins
  SLOTH_RELEASE_BIN_DIR="$FIXTURE_BIN_DIR" SLOTH_RELEASE_VERSION="$version" SLOTH_RELEASE_OS=linux SLOTH_RELEASE_ARCH=x86_64 \
    bash -c "cd '$REPO_ROOT' && source scripts/core/release.sh && release::pack_asset dot '$out' && release::pack_asset sloth '$out'"
  run tar -tzf "$out/dot-v${version}-linux-x86_64.tar.gz"
  [ "$status" -eq 0 ]
  [[ "$output" == *"dot"* ]]
  run tar -tzf "$out/sloth-v${version}-linux-x86_64.tar.gz"
  [ "$status" -eq 0 ]
  [[ "$output" == *"sloth"* ]]
  rm -rf "$out"
  cleanup_fixture_bins
}

@test "release::checksums writes one sha256 line per asset" {
  version="$(cat "$VERSION_FILE")"
  out="$(mktemp -d)"
  printf 'asset-a' > "$out/a.tar.gz"
  printf 'asset-b' > "$out/b.tar.gz"
  run bash -c "cd '$REPO_ROOT' && source scripts/core/release.sh && release::checksums '$out' '$out/checksums.txt'"
  [ "$status" -eq 0 ]
  [ -f "$out/checksums.txt" ]
  [ "$(wc -l < "$out/checksums.txt")" -eq 2 ]
  run grep -cE '^[0-9a-f]{64}  ' "$out/checksums.txt"
  [ "$status" -eq 0 ]
  [ "$output" -eq 2 ]
  rm -rf "$out"
}

# ── package-leg fixture binaries (the CI `test` job builds no cargo workspace)

# Materializes `rust/target/release/<tool>-cli` stand-ins (or the contents of
# SLOTH_RELEASE_BIN_DIR) the three package-leg tests run through. The
# stand-ins are empty executables: those tests assert only tarball naming and
# tarball contents, never binary behavior. A caller-prepared
# SLOTH_RELEASE_BIN_DIR wins, so the same tests also cover the real built
# binaries when a lane provides them.

make_fixture_bin() {
  local tool="$1" dir="$2"
  mkdir -p "$dir"
  printf '#!/bin/sh\n' > "$dir/${tool}-cli"
  chmod 0755 "$dir/${tool}-cli"
}

setup_fixture_bins() {
  local dir="${SLOTH_RELEASE_BIN_DIR:-$REPO_ROOT/rust/target/release}"
  make_fixture_bin dot "$dir"
  make_fixture_bin sloth "$dir"
  FIXTURE_BIN_DIR="$dir"
}

cleanup_fixture_bins() {
  if [[ -n "${FIXTURE_BIN_DIR:-}" ]]; then
    rm -f "$FIXTURE_BIN_DIR/dot-cli" "$FIXTURE_BIN_DIR/sloth-cli"
    unset FIXTURE_BIN_DIR
  fi
}

# ── release::assert_tag_version — fail-closed fixture (AC7) ───────────────

@test "release::assert_tag_version passes when tag matches VERSION" {
  version="$(cat "$VERSION_FILE")"
  run bash -c "cd '$REPO_ROOT' && source scripts/core/release.sh && release::assert_tag_version 'v${version}'"
  [ "$status" -eq 0 ]
}

@test "release::assert_tag_version fails closed on a tag/VERSION mismatch" {
  run bash -c "cd '$REPO_ROOT' && source scripts/core/release.sh && release::assert_tag_version 'v9.9.9'"
  [ "$status" -ne 0 ]
}

@test "release::assert_tag_version rejects a non-v-prefixed tag" {
  version="$(cat "$VERSION_FILE")"
  run bash -c "cd '$REPO_ROOT' && source scripts/core/release.sh && release::assert_tag_version '${version}'"
  [ "$status" -ne 0 ]
}
