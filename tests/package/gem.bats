#!/usr/bin/env bats
# bats file=true

# Test for scripts/package/src/package_managers/gem.sh — Ruby gem package manager wrapper
# Covers the fix for #265: gem::update_apps must check the exit code of
# `gem outdated`, discard stderr, and report updates from populated stdout.

load "../helpers/setup"

# Source the gem wrapper and the core libraries it needs into the test shell,
# and bind the mock harness to a throwaway log file so `gem update` calls are
# recorded per test instead of appending to the real ~/dotly.log.
setup() {
    clear_mocks
    export DOTLY_LOG_FILE="$BATS_TEST_TMPDIR/dotly.log"
    # shellcheck disable=SC1091
    . "$SLOTH_PATH/scripts/package/src/package_managers/gem.sh"
    # shellcheck disable=SC1091
    . "$SLOTH_PATH/scripts/core/src/log.sh"
    # shellcheck disable=SC1091
    . "$SLOTH_PATH/scripts/core/src/output.sh"
}

teardown() {
    clear_mocks
    rm -f "$DOTLY_LOG_FILE"
}

# Strip ANSI escape sequences from captured output so assertions compare text
# that output::write/output::answer/::error emit with colour codes.
_strip_ansi() {
    printf '%s' "$1" | sed 's/\x1b\[[0-9;]*m//g'
}

# ── gem wrapper functions ───────────────────────────────────────────────

@test "gem::title is defined" {
    run bash -c "source '$SLOTH_PATH/scripts/package/src/package_managers/gem.sh'; declare -f gem::title"
    [ "$status" -eq 0 ]
}

@test "gem::is_available is defined" {
    run bash -c "source '$SLOTH_PATH/scripts/package/src/package_managers/gem.sh'; declare -f gem::is_available"
    [ "$status" -eq 0 ]
}

@test "gem::update_apps is defined" {
    run bash -c "source '$SLOTH_PATH/scripts/package/src/package_managers/gem.sh'; declare -f gem::update_apps"
    [ "$status" -eq 0 ]
}

@test "gem::update_all is defined" {
    run bash -c "source '$SLOTH_PATH/scripts/package/src/package_managers/gem.sh'; declare -f gem::update_all"
    [ "$status" -eq 0 ]
}

# ── #265: functional behavior of gem::update_apps ────────────────────────

@test "gem::update_apps returns 1 with an error message when gem outdated fails (#265 false positive)" {
    # The fix for #265: gem outdated can fail (exit 1) with empty stdout.
    # Previously that produced a false "Already up-to-date"; the function must
    # check the exit code and return 1 naming the exit code.
    mock_command gem --exit-code 1 --stdout ""

    run gem::update_apps
    local cleaned
    cleaned=$(_strip_ansi "$output")

    [ "$status" -eq 1 ]
    [[ "$cleaned" == *"Error checking for updates (exit code 1)"* ]]
    [[ "$cleaned" != *"Already up-to-date"* ]]
}

@test "gem::update_apps reports Already up-to-date when gem outdated is empty" {
    mock_command gem --exit-code 0 --stdout ""

    run gem::update_apps
    local cleaned
    cleaned=$(_strip_ansi "$output")

    [ "$status" -eq 0 ]
    [[ "$cleaned" == *"Already up-to-date"* ]]
}

@test "gem::update_apps parses outdated apps and calls gem update for each" {
    mock_command gem --exit-code 0 --stdout "rails (7.1.0 < 7.2.1)"

    run gem::update_apps
    local cleaned
    cleaned=$(_strip_ansi "$output")

    [ "$status" -eq 0 ]
    [[ "$cleaned" == *"♦️  rails"* ]]
    [[ "$cleaned" == *"└ 7.1.0 -> 7.2.1"* ]]
    [[ "$cleaned" != *"Already up-to-date"* ]]

    # The `gem update rails` call was made: log::file records it in the
    # throwaway DOTLY_LOG_FILE.
    [ -f "$DOTLY_LOG_FILE" ]
    grep -q "Updating ♦️ gem app: rails" "$DOTLY_LOG_FILE"
}

# ── #265: regression contract ───────────────────────────────────────────

@test "gem::update_apps does not parse failure stdout as packages when exit code is non-zero" {
    # Non-zero exit with error text on stdout must never be parsed as package
    # names or reported as updates: the exit code is checked first.
    mock_command gem --exit-code 1 --stdout "ERROR:  While executing gem ... (Gem::RemoteFetcher::FetchError)"

    run gem::update_apps
    local cleaned
    cleaned=$(_strip_ansi "$output")

    [ "$status" -eq 1 ]
    [[ "$cleaned" == *"Error checking for updates (exit code 1)"* ]]
    [[ "$cleaned" != *"♦️"* ]]
    [[ "$cleaned" != *"Already up-to-date"* ]]
}

@test "gem::update_apps ignores stderr error text instead of parsing it as packages" {
    # stderr must NOT be merged into the captured stdout (2>&1): error text
    # could otherwise be parsed as package names. Only stdout is parsed.
    mock_command gem --exit-code 0 --stdout "rails (7.1.0 < 7.2.1)" --stderr "WARNING: error text that is not a package"

    run gem::update_apps
    local cleaned
    cleaned=$(_strip_ansi "$output")

    [ "$status" -eq 0 ]
    [[ "$cleaned" == *"♦️  rails"* ]]
    [[ "$cleaned" != *"WARNING"* ]]
    [[ "$cleaned" != *"♦️  WARNING"* ]]
}
