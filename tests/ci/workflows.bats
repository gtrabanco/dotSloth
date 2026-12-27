#!/usr/bin/env bats
# bats file=true

# Test for .github/workflows/ci.yml + root VERSION — unit 15-ci-binaries P1
# (SPEC S2/S5/S7, AC2/AC4/AC7). These are text-level workflow receipts: the
# workflow is shipped YAML, so its contract is asserted on the file itself.

load "../helpers/setup"

setup() {
  REPO_ROOT="${BATS_TEST_DIRNAME}/../.."
  CI_YML="${REPO_ROOT}/.github/workflows/ci.yml"
  VERSION_FILE="${REPO_ROOT}/VERSION"
}

# ── S7 — single version source ────────────────────────────────────────────

@test "VERSION file exists at the repository root" {
  [ -f "$VERSION_FILE" ]
}

@test "VERSION holds one bare semver line" {
  run cat "$VERSION_FILE"
  [ "$status" -eq 0 ]
  [[ "$output" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
}

@test "VERSION equals the workspace version in rust/Cargo.toml" {
  local workspace_version
  workspace_version="$(grep -oE '^version = "[0-9]+\.[0-9]+\.[0-9]+"' "$REPO_ROOT/rust/Cargo.toml" | head -n1 | grep -oE '[0-9]+\.[0-9]+\.[0-9]+')"
  [ -n "$workspace_version" ]
  [ "$(cat "$VERSION_FILE")" = "$workspace_version" ]
}

@test "every crate version is the workspace version or pinned to VERSION (S7 single source)" {
  local version line
  version="$(cat "$VERSION_FILE")"
  while IFS= read -r line; do
    case "$line" in
      *"version.workspace = true"*) continue ;;
      *"version = \"$version\""*) continue ;;
      *) return 1 ;;
    esac
  done < <(grep -hE '^version' "$REPO_ROOT"/rust/crates/*/Cargo.toml)
  return 0
}

# ── S2 — path-filtered triggers re-enabled ────────────────────────────────

@test "ci.yml has no manual-only note left" {
  run grep -n "Manual-only" "$CI_YML"
  [ "$status" -ne 0 ]
}

@test "ci.yml push trigger targets main with the S2 path filter" {
  run grep -n -A 10 '^  push:' "$CI_YML"
  [ "$status" -eq 0 ]
  [[ "$output" == *"branches:"* ]]
  [[ "$output" == *"- main"* ]]
  [[ "$output" == *"paths:"* ]]
  [[ "$output" == *"'rust/**'"* ]]
  [[ "$output" == *"'bin/**'"* ]]
  [[ "$output" == *"'installer'"* ]]
  [[ "$output" == *"'VERSION'"* ]]
}

@test "ci.yml pull_request trigger targets main" {
  run grep -n -A 4 '^  pull_request:' "$CI_YML"
  [ "$status" -eq 0 ]
  [[ "$output" == *"branches:"* ]]
  [[ "$output" == *"- main"* ]]
}

@test "ci.yml keeps workflow_dispatch as a non-gating manual re-run" {
  run grep -n '^  workflow_dispatch:' "$CI_YML"
  [ "$status" -eq 0 ]
}

@test "docs-only paths are not in the push path filter" {
  # AC2: a docs-only push must not trigger builds — the filter is an
  # allow-list (paths:), so 'docs/**' must never appear under it.
  run grep -n "docs/\*\*" "$CI_YML"
  [ "$status" -ne 0 ]
}

# ── S5 — legacy job retired, cargo job is the core ────────────────────────

@test "legacy build job is gone from ci.yml" {
  run grep -nE '^  build:$' "$CI_YML"
  [ "$status" -ne 0 ]
}

@test "DOTLY_PR_REPOSITORY / DOTLY_BRANCH leftovers are dropped" {
  run grep -nE 'DOTLY_PR_REPOSITORY|DOTLY_BRANCH' "$CI_YML"
  [ "$status" -ne 0 ]
}

@test "performance job exists, is non-gating and runs the bench command" {
  run grep -n -A 30 '^  performance:$' "$CI_YML"
  [ "$status" -eq 0 ]
  [[ "$output" == *"continue-on-error: true"* ]]
  [[ "$output" == *"test_performance"* ]]
}

@test "cargo job stays the pipeline core (workspace build + tests)" {
  run grep -n -A 6 '^  cargo:$' "$CI_YML"
  [ "$status" -eq 0 ]
  run grep -n 'cargo test --locked' "$CI_YML"
  [ "$status" -eq 0 ]
  run grep -n 'cargo build --locked --release' "$CI_YML"
  [ "$status" -eq 0 ]
}

@test "gate jobs (lint, format, static-analysis, test) are still present" {
  for job in format static-analysis lint test; do
    run grep -nE "^  ${job}:$" "$CI_YML"
    [ "$status" -eq 0 ]
  done
}

@test "no stray run_cargo dispatch gate reference remains" {
  # S5: workflow_dispatch stops being the only trigger; the dispatch-era
  # run_cargo input gate goes away with the dispatch-only state.
  run grep -n 'run_cargo' "$CI_YML"
  [ "$status" -ne 0 ]
}
