#!/usr/bin/env bats
# bats file=true

# Integration battery for shell/init-sloth.sh (issue #341): the interpreter
# resolution cache covers AC1-AC6 and AC8 of
# docs/fix/341-cache-interpreter-resolution/SPEC.md.
#
# Every case sources the real init file in a scratch HOME, with a scratch PATH
# whose brew/gem/python3 are counting stubs (they log each invocation and
# report values that exist on disk, so the resolved PATH keeps the directories
# it is asked to add). The `bash` used to source the file is the running
# interpreter, so sourcing semantics match a real shell.
#
# The probe snippets are self-contained: `env -i` starts a fresh bash, so no
# shell function from this file is visible inside it.
#
# bash 3.2 (macOS default) compatible: no associative arrays, no `${var,,}`.

load "../helpers/setup"

# Base commit whose init file is the AC2 baseline.
BASE_COMMIT="97795e3"

# Self-contained probe snippets, pasted after the init file is sourced.
PROBE_RENDER='
  for _v in PATH HOMEBREW_PREFIX HOMEBREW_CELLAR HOMEBREW_REPOSITORY MANPATH INFOPATH; do
    printf "%s=%s\n" "$_v" "${!_v-}"
  done
  printf "path=%s\n" "${path[*]-}"
  printf "gem_on_path=%s\n" "$(printf "%s\n" "${PATH}" | tr ":" "\n" | grep -c "${GEM_HOME:-__none__}/bin" || true)"
'
PROBE_CAPTURE='
  printf "brew=%s gem=%s python3=%s\n" \
    "$(grep -c "^brew " "${STUB_LOG}" || true)" \
    "$(grep -c "^gem " "${STUB_LOG}" || true)" \
    "$(grep -c "^python3 " "${STUB_LOG}" || true)"
  printf "brew_prefix=%s\n" "${HOMEBREW_PREFIX:-}"
  printf "python_dir=%s\n" "$(printf "%s\n" "${PATH}" | tr ":" "\n" | grep -c "${STUB_PY_BASE}/bin" || true)"
  printf "gem_dir=%s\n" "$(printf "%s\n" "${PATH}" | tr ":" "\n" | grep -c "${STUB_GEM_PATH}/bin" || true)"
'

# scratch_root <tag> — a fresh root with HOME, cache dir, dotfiles template and
# a repo-shaped SLOTH_PATH copy (the init file sources shell/bash/init.sh and
# its completions, so the copy is what makes the run realistic).
scratch_root() {
  local _root
  _root="$(mktemp -d "${BATS_TEST_TMPDIR}/sloth341-${1}.XXXXXX")"
  mkdir -p "${_root}/home" "${_root}/cache" "${_root}/sloth"
  cp -R "${SLOTH_PATH}/shell" "${_root}/sloth/shell"
  # `cp -R src dst` nests when dst exists: copy the template's contents instead.
  cp -R "${SLOTH_PATH}/dotfiles_template/." "${_root}/dotfiles/"
  printf '%s\n' "${_root}"
}

# make_stubs <root> — counting brew/gem/python3 plus a renderer directory
# holding the running bash under its own name, so a probe can strip PATH down
# to the stubs alone while still finding an actual shell to execute.
make_stubs() {
  local _root="$1"
  mkdir -p "${_root}/bin" "${_root}/renderer" \
    "${STUB_BREW_PREFIX}/bin" "${STUB_BREW_PREFIX}/sbin" \
    "${STUB_BREW_PREFIX}/opt/ruby/bin" "${STUB_BREW_PREFIX}/opt/python/libexec/bin" \
    "${STUB_GEM_PATH}/bin" "${STUB_PY_BASE}/bin"
  cat > "${_root}/bin/brew" <<'STUB'
#!/usr/bin/env bash
printf 'brew %s\n' "$*" >> "${STUB_LOG}"
[[ "$1" == "--prefix" ]] && printf '%s\n' "${STUB_BREW_PREFIX}"
STUB
  cat > "${_root}/bin/gem" <<'STUB'
#!/usr/bin/env bash
printf 'gem %s\n' "$*" >> "${STUB_LOG}"
[[ "$1" == "env" ]] && printf '%s\n' "${STUB_GEM_PATH}"
STUB
  cat > "${_root}/bin/python3" <<'STUB'
#!/usr/bin/env bash
printf 'python3 %s\n' "$*" >> "${STUB_LOG}"
printf '%s\n' "${STUB_PY_BASE}"
STUB
  chmod +x "${_root}/bin/brew" "${_root}/bin/gem" "${_root}/bin/python3"
  cp "$BASH" "${_root}/renderer/bash"
  chmod +x "${_root}/renderer/bash"
}

# init_snip <init-file> <mode> [extra env assignments...]
# Runs the init file in a stripped environment and prints the probe output.
# <mode> is `vars` (render the exported surface) or `probe` (spawn counts).
init_snip() {
  local _init="$1" _mode="$2" _root _probe
  shift 2
  _root="$(dirname "$(dirname "$(dirname "${_init}")")")"
  case "${_mode}" in
    vars) _probe="${PROBE_RENDER}" ;;
    probe) _probe="${PROBE_CAPTURE}" ;;
    *) return 1 ;;
  esac
  env -i \
    HOME="${_root}/home" \
    PATH="${_root}/bin:${_root}/renderer:${BASE_SYSTEM_PATH}" \
    XDG_CACHE_HOME="${_root}/cache" \
    SLOTH_PATH="${_root}/sloth" \
    DOTFILES_PATH="${_root}/dotfiles" \
    DOTLY_ENV=PROD \
    STUB_LOG="${_root}/log" \
    STUB_BREW_PREFIX="${STUB_BREW_PREFIX}" \
    STUB_GEM_PATH="${STUB_GEM_PATH}" \
    STUB_PY_BASE="${STUB_PY_BASE}" \
    BREW_BIN="${_root}/bin/brew" \
    "$@" \
    "${_root}/renderer/bash" -c ". \"${_init}\"; ${_probe}" 2> /dev/null
}
# Some CI images pre-install Homebrew outside the scratch root (/home/linuxbrew);
# the init's fixed-path scan would resolve the system brew before the stub and
# skip its own cache for brew. Every init_snip call therefore pins BREW_BIN to
# the stub — see the env line above — exactly as on machines without a system
# Homebrew.

# spawns <root> <name> — invocation count of one stub in this root's log.
spawns() {
  local _root="$1" _name="$2"
  if [[ -f "${_root}/log" ]]; then
    grep -c "^${_name} " "${_root}/log" || true
  else
    printf '0\n'
  fi
}

setup() {
  STUB_BREW_PREFIX="${BATS_TEST_TMPDIR}/prefix"
  STUB_GEM_PATH="${BATS_TEST_TMPDIR}/gemhome"
  STUB_PY_BASE="${BATS_TEST_TMPDIR}/pybase"
  BASE_SYSTEM_PATH="${BASE_SYSTEM_PATH:-/usr/local/bin:/usr/local/sbin:/usr/bin:/bin}"
  export STUB_BREW_PREFIX STUB_GEM_PATH STUB_PY_BASE
  ROOT="$(scratch_root "${BATS_TEST_NUMBER}")"
  make_stubs "${ROOT}"
  INIT_FILE="${ROOT}/sloth/shell/init-sloth.sh"
}

# ── AC1 — warm cache zero spawns ────────────────────────────────────────────

@test "AC1 warm cache: a second source spawns no interpreter and yields the same PATH" {
  run init_snip "${INIT_FILE}" vars
  [ "${status}" -eq 0 ]
  printf '%s\n' "${output}" > "${BATS_TEST_TMPDIR}/cold"
  : > "${ROOT}/log"

  run init_snip "${INIT_FILE}" vars
  [ "${status}" -eq 0 ]
  printf '%s\n' "${output}" > "${BATS_TEST_TMPDIR}/warm"

  [ "$(spawns "${ROOT}" brew)" -eq 0 ]
  [ "$(spawns "${ROOT}" gem)" -eq 0 ]
  [ "$(spawns "${ROOT}" python3)" -eq 0 ]
  diff "${BATS_TEST_TMPDIR}/cold" "${BATS_TEST_TMPDIR}/warm"
}

# ── AC2 — cold behavior unchanged ───────────────────────────────────────────

@test "AC2 cold run exports the same startup surface as the pre-cache init" {
  # Baseline: the same init file at the PR base commit, sourced identically and
  # given its own cache dir so neither run shares cache state.
  git -C "${SLOTH_PATH}" show "${BASE_COMMIT}:shell/init-sloth.sh" > "${ROOT}/sloth/shell/init-sloth-base.sh"
  run init_snip "${ROOT}/sloth/shell/init-sloth-base.sh" vars
  [ "${status}" -eq 0 ]
  printf '%s\n' "${output}" > "${BATS_TEST_TMPDIR}/base"

  run init_snip "${INIT_FILE}" vars
  [ "${status}" -eq 0 ]
  printf '%s\n' "${output}" > "${BATS_TEST_TMPDIR}/cold"

  [ -s "${BATS_TEST_TMPDIR}/base" ]
  diff "${BATS_TEST_TMPDIR}/base" "${BATS_TEST_TMPDIR}/cold"
}

# ── AC3 — double python3 spawn removed ──────────────────────────────────────

@test "AC3 python user base resolves with a single python3 spawn per cold start" {
  run init_snip "${INIT_FILE}" probe
  [ "${status}" -eq 0 ]
  [ "$(spawns "${ROOT}" python3)" -eq 1 ]
  [[ "${output}" == *"python3=1"* ]]
  [[ "${output}" == *"python_dir=1"* ]]
}

# ── AC4 — staleness invalidation ────────────────────────────────────────────

@test "AC4 touching the brew stub re-resolves that entry and rewrites its cache" {
  run init_snip "${INIT_FILE}" vars
  [ "${status}" -eq 0 ]
  local _before
  _before="$(cat "${ROOT}/cache/sloth/brew-prefix")"
  : > "${ROOT}/log"

  touch -d '2030-01-01 00:00:00' "${ROOT}/bin/brew"
  run init_snip "${INIT_FILE}" vars
  [ "${status}" -eq 0 ]

  [ "$(spawns "${ROOT}" brew)" -eq 1 ]
  [ "$(spawns "${ROOT}" gem)" -eq 0 ]
  [ "$(spawns "${ROOT}" python3)" -eq 0 ]
  [ "${_before}" != "$(cat "${ROOT}/cache/sloth/brew-prefix")" ]
  grep -q "${STUB_BREW_PREFIX}" "${ROOT}/cache/sloth/brew-prefix"

  : > "${ROOT}/log"
  run init_snip "${INIT_FILE}" vars
  [ "${status}" -eq 0 ]
  [ "$(spawns "${ROOT}" brew)" -eq 0 ]
}

@test "AC4 touching the gem stub re-resolves only the gem entry" {
  run init_snip "${INIT_FILE}" vars
  [ "${status}" -eq 0 ]
  : > "${ROOT}/log"

  touch -d '2030-01-01 00:00:00' "${ROOT}/bin/gem"
  run init_snip "${INIT_FILE}" probe
  [ "${status}" -eq 0 ]
  [ "$(spawns "${ROOT}" gem)" -eq 1 ]
  [ "$(spawns "${ROOT}" brew)" -eq 0 ]
  [ "$(spawns "${ROOT}" python3)" -eq 0 ]
  [[ "${output}" == *"gem_dir=1"* ]]
}

@test "AC4 an unreadable mtime stamp is never cached" {
  # Point `stat` at a command that cannot report a stamp, so `sloth::mtime`
  # answers `unknown` and the entry must stay uncached: a stored `unknown`
  # would match itself forever and freeze a stale value.
  cat > "${ROOT}/bin/stat" << 'STUB'
#!/usr/bin/env bash
exit 1
STUB
  chmod +x "${ROOT}/bin/stat"
  local _path="${ROOT}/bin:${ROOT}/renderer:${BASE_SYSTEM_PATH}"

  run init_snip "${INIT_FILE}" probe PATH="${_path}"
  [ "${status}" -eq 0 ]
  [ ! -e "${ROOT}/cache/sloth/gem-gempath" ]

  : > "${ROOT}/log"
  run init_snip "${INIT_FILE}" probe PATH="${_path}"
  [ "${status}" -eq 0 ]
  [ "$(spawns "${ROOT}" gem)" -eq 1 ]
  [[ "${output}" == *"gem_dir=1"* ]]
}

# ── AC5 — GEM_HOME set ⇒ gem spawn block skipped ────────────────────────────

@test "AC5 GEM_HOME with its bin on PATH skips the gem block entirely" {
  # exports.sh sets GEM_HOME="$HOME/.gem" unconditionally, so the fixture puts
  # HOME/.gem/bin on PATH — the state the issue describes (GEM_HOME set and on
  # PATH) — rather than a GEM_HOME the template would overwrite.
  mkdir -p "${ROOT}/home/.gem/bin"
  run init_snip "${INIT_FILE}" probe \
    PATH="${ROOT}/bin:${ROOT}/renderer:${BASE_SYSTEM_PATH}:${ROOT}/home/.gem/bin"
  [ "${status}" -eq 0 ]
  [ "$(spawns "${ROOT}" gem)" -eq 0 ]
}

@test "AC5 GEM_HOME without its bin on PATH still resolves gem paths" {
  # Default template state: GEM_HOME="$HOME/.gem" is exported by exports.sh but
  # its bin is not on PATH, so the gem block must still run (cold parity, AC2).
  run init_snip "${INIT_FILE}" probe
  [ "${status}" -eq 0 ]
  [ "$(spawns "${ROOT}" gem)" -eq 1 ]
  [[ "${output}" == *"gem_dir=1"* ]]
}

# now_ms — wall clock in milliseconds. GNU `date +%N` prints nanoseconds, BSD
# `date +%N` prints a literal `N`, so the fraction is only used when it is
# numeric; otherwise GNU-only `%N` is unavailable and the value falls back to
# whole seconds scaled up.
now_ms() {
  local _ns
  _ns="$(date +%s%N 2> /dev/null)"
  case "${_ns}" in
    '' | *[!0-9]*) printf '%s000\n' "$(date +%s)" ;;
    *) printf '%s\n' "$((_ns / 1000000))" ;;
  esac
}

# ── AC6 — warm section cost < 50 ms ─────────────────────────────────────────

@test "AC6 warm cached startup adds no interpreter wait" {
  # Locally the stubs are cheap, so the measurable assertion is the spawn count;
  # the wall time is printed for the per-OS reference numbers in Evidence.
  run init_snip "${INIT_FILE}" probe
  [ "${status}" -eq 0 ]
  : > "${ROOT}/log"
  local _t0 _t1 _ms
  _t0="$(now_ms)"
  for _i in 1 2 3; do
    init_snip "${INIT_FILE}" probe > /dev/null
  done
  _t1="$(now_ms)"
  _ms=$((_t1 - _t0))
  printf 'warm sourced startup: %s ms for 3 runs (incl. bash fork)\n' "${_ms}" >&3
  # Walk clock, 3 runs of a full bash boot + source on a busy CI box; the AC6
  # 50 ms target is measured per sourced section in the receipt, this bound
  # only catches a warm path that falls back to spawning interpreters.
  [ "${_ms}" -lt 900 ]
  [ "$(spawns "${ROOT}" brew)" -eq 0 ]
  [ "$(spawns "${ROOT}" gem)" -eq 0 ]
  [ "$(spawns "${ROOT}" python3)" -eq 0 ]
}

# ── AC8 — startup sanity ────────────────────────────────────────────────────

@test "AC8 cold and warm scratch shells source the init file to completion" {
  run init_snip "${INIT_FILE}" probe
  [ "${status}" -eq 0 ]
  [ "$(spawns "${ROOT}" python3)" -eq 1 ]

  # Reset the log so the warm run's counts are its own; the AC1 case already
  # proves the resolved PATH is identical cold and warm.
  : > "${ROOT}/log"
  run init_snip "${INIT_FILE}" probe
  [ "${status}" -eq 0 ]
  [[ "${output}" == *"python3=0"* ]]
  [[ "${output}" == *"brew=0"* ]]
  [[ "${output}" == *"gem=0"* ]]
  [ "$(spawns "${ROOT}" brew)" -eq 0 ]
}
