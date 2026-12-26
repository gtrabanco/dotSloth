#!/usr/bin/env bash

# Release pipeline helpers — unit 15-ci-binaries (SPEC S1/S3/S4/S6/S7).
#
# Sourced by `.github/workflows/release.yml`: the gate job's tag/VERSION
# check, the build-matrix legs' asset packaging and the publish job's
# checksums. Every function is plain POSIX-safe bash so the workflow steps
# and the local package leg (`tests/ci/release.bats`) exercise one code path.

set -euo pipefail

##? Release pipeline helpers (tag/VERSION gate, A1 asset packaging, checksums)
##?
##? Usage:
##?    release::assert_tag_version <tag>
##?    release::asset_name <tool> <version> <os> <arch>
##?    release::pack_asset <tool> <output-dir>
##?    release::checksums <dir> <output-file>
##?
##? Arguments:
##?    tag            Tag ref to check (`vX.Y.Z`)
##?    tool           `dot` or `sloth`
##?    version        Semver without the leading `v`
##?    os             linux | darwin | freebsd
##?    arch           x86_64 | aarch64
##?    output-dir     Directory the tarball is written to
##?    dir            Directory whose *.tar.gz files are hashed
##?    output-file    checksums.txt path
##?
##? Options:
##?    -h --help      Gives this help
#? v1.0.0

release::_root() {
  printf '%s\n' "${SLOTH_PATH:-${DOTFILES_PATH:-${DOTLY_PATH:-$PWD}}}"
}

# S7/AC7: the pushed tag must be `v<VERSION>` matching the root VERSION file
# on that commit. Fails closed before any build: a mismatch exits non-zero.
release::assert_tag_version() {
  local tag="${1:-}" version_file version
  version_file="$(release::_root)/VERSION"

  if [[ -z "$tag" ]]; then
    echo "release::assert_tag_version: missing tag argument" >&2
    return 1
  fi
  if [[ "$tag" != v* ]]; then
    echo "release::assert_tag_version: tag '$tag' must carry the leading v" >&2
    return 1
  fi
  if [[ ! -r "$version_file" ]]; then
    echo "release::assert_tag_version: $version_file is missing" >&2
    return 1
  fi

  version="$(tr -d '[:space:]' < "$version_file")"
  if [[ "$tag" != "v${version}" ]]; then
    echo "release::assert_tag_version: tag '$tag' does not match VERSION '${version}' (expected v${version})" >&2
    return 1
  fi
  echo "release::assert_tag_version: '$tag' matches VERSION ${version}"
}

# S4/AC5: the A1 asset name per tool — `dot-v<ver>-<os>-<arch>.tar.gz` /
# `sloth-v<ver>-<os>-<arch>.tar.gz` (the sloth name is the updater's A1
# template: `sloth-{tag}-{os}-{arch}.tar.gz`).
release::asset_name() {
  local tool="${1:-}" version="${2:-}" os="${3:-}" arch="${4:-}"

  case "$tool" in
    dot | sloth) ;;
    *)
      echo "release::asset_name: unknown tool '$tool' (expected dot or sloth)" >&2
      return 1
      ;;
  esac
  if [[ -z "$version" || -z "$os" || -z "$arch" ]]; then
    echo "release::asset_name: version, os and arch are required" >&2
    return 1
  fi

  printf '%s-v%s-%s-%s.tar.gz\n' "$tool" "${version#v}" "$os" "$arch"
}

# Pack one already-built binary into its A1-named tarball.
release::pack_asset() {
  local tool="${1:-}" output_dir="${2:-}"
  local version os arch binary dir dest staging

  version="${SLOTH_RELEASE_VERSION:-}"
  os="${SLOTH_RELEASE_OS:-}"
  arch="${SLOTH_RELEASE_ARCH:-}"

  if [[ -z "$output_dir" ]]; then
    echo "release::pack_asset: missing output directory" >&2
    return 1
  fi
  if [[ -z "$version" ]]; then
    version="$(tr -d '[:space:]' < "$(release::_root)/VERSION")"
  fi

  dest="$(release::asset_name "$tool" "$version" "$os" "$arch")" || return 1

  # The built binary — the workspace release build (`rust/target/release`),
  # overridable through SLOTH_RELEASE_BIN_DIR for the local linux-x86_64
  # package leg:
  #   dot   <- the dot-cli crate's bin
  #   sloth <- the sloth-cli crate's bin (the single self-contained `sloth`
  #            binary: `sloth --version` reports the crate name and
  #            `sloth self-update` replaces its own `current_exe()`)
  binary="${SLOTH_RELEASE_BIN_DIR:-$(release::_root)/rust/target/release}/${tool}-cli"
  if [[ ! -x "$binary" ]]; then
    echo "release::pack_asset: no built ${tool} binary at $binary (run cargo build --locked --release in rust/ first)" >&2
    return 1
  fi

  staging="$(mktemp -d)"
  mkdir -p "$output_dir"
  cp "$binary" "${staging}/${tool}"
  chmod 0755 "${staging}/${tool}"
  tar -czf "${output_dir}/${dest}" -C "$staging" "$tool"
  rm -rf "$staging"
  echo "release::pack_asset: ${output_dir}/${dest}"
}

# S4/AC5: one tag-level checksums.txt — sha256 over every asset in `dir`.
release::checksums() {
  local dir="${1:-}" output="${2:-}"

  if [[ -z "$dir" || ! -d "$dir" ]]; then
    echo "release::checksums: missing asset directory" >&2
    return 1
  fi
  [[ -z "$output" ]] && output="${dir}/checksums.txt"

  # Resolve the output path BEFORE entering `dir` so a caller-relative output
  # (the workflow's `release::checksums dist dist/checksums.txt`) stays
  # caller-relative instead of opening `dist/dist/checksums.txt`.
  [[ "$output" == /* ]] || output="${PWD}/${output}"

  : > "$output"
  (
    cd "$dir" || exit 1
    local asset
    # The glob expands sorted, so the checksum lines keep the asset order.
    for asset in *.tar.gz; do
      [[ -f "$asset" ]] || continue
      # sha256sum is absent on macOS/BSD runners; shasum(1) ships there.
      if command -v sha256sum > /dev/null 2>&1; then
        sha256sum "$asset" >> "$output"
      else
        shasum -a 256 "$asset" >> "$output"
      fi
    done
  )
  echo "release::checksums: ${output}"
}
