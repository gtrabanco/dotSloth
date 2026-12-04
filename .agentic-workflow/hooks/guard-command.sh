#!/usr/bin/env bash

set -u

command_text=""
file_path=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --command)
      [ "$#" -ge 2 ] || {
        echo "agentic-workflow guard: --command needs a value" >&2
        exit 2
      }
      command_text=$2
      shift 2
      ;;
    --path)
      [ "$#" -ge 2 ] || {
        echo "agentic-workflow guard: --path needs a value" >&2
        exit 2
      }
      file_path=$2
      shift 2
      ;;
    *)
      echo "agentic-workflow guard: unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

deny() {
  printf 'Blocked by agentic-workflow safety policy: %s\n' "$1" >&2
  exit 2
}

# Patterns live in quoted variables so bash reads them as regexes, never as
# conditional-expression syntax. The scanned text is capped (see below): an
# uncapped command lets a single long argument drive regex backtracking on the
# per-call path, which is the difference between milliseconds and seconds.
start='(^|[;&|()[:space:]])'
cmd_start='(^|[^[:alnum:]_/-])'
binary='([^[:space:];&|()]+/)?'
args='([[:space:]]+[^;&|()[:space:]]+)'
tail='([;&|)]|$)'

# A secret environment file is `.env`, an `.env.<suffix>` variant, `.envrc`, or
# a `*.env` file (`secrets.env`). Ordinary dotfiles (`app.rc`) and words that
# only contain `env` (`app.envelope`, `export-report.mjs`) are not. The name is
# judged by basename, so quotes and shell punctuation around it do not matter.
is_env_name() {
  local token base
  local IFS=$' \t'
  set -f
  for token in $1; do
    base=${token##*/}
    case $base in
      .env | .envrc | .env.* | *.env) return 0 ;;
    esac
    # Quoted or wrapped by an interpreter call: `open(".env")`, `'open(".env").read()'`.
    case $base in
      *\(*"*.env"*\)* | *\(*\'*.env\'*\)* | *\"*.env\"* | *\'*.env\'*) return 0 ;;
    esac
  done
  return 1
}

if [ -n "$file_path" ] && is_env_name "$file_path"; then
  deny "reading environment files may disclose secrets"
fi

if [ -z "$command_text" ]; then
  exit 0
fi

# Backslash escapes and line continuations are syntax, not data: normalize them
# so `gh\ pr\ merge` is the same command as `gh pr merge`.
command_text=${command_text//\\/}
command_text=${command_text//$'\n'/ }

# Only the head of a command decides its policy; the cap keeps matching linear
# while covering every realistic invocation.
max_scan=4096
[ "${#command_text}" -le "$max_scan" ] || command_text=${command_text:0:$max_scan}

# Direct merges stay blocked. Automated merges use fullauto-merge.sh, whose
# child process is outside the agent tool boundary and has its own fail-closed
# checks. There is intentionally no persistent allow marker for these patterns.
# The literal-token match is a deliberate boundary: variable-indirection
# (`cmd=gh; $cmd pr merge`) is out of scope by design, so do not rely on this
# guard as a sandbox — the forge branch rule / CI is the enforcement boundary.
if [[ $command_text =~ ${cmd_start}${binary}gh${args}{0,8}[[:space:]]+pr[[:space:]]+merge([^[:alnum:]_-]|$) ]] ||
  [[ $command_text =~ ${cmd_start}${binary}glab${args}{0,8}[[:space:]]+mr[[:space:]]+merge([^[:alnum:]_-]|$) ]] ||
  [[ $command_text =~ ${cmd_start}${binary}git${args}{0,8}[[:space:]]+merge([^[:alnum:]_-]|$) ]] ||
  [[ $command_text =~ mergePullRequest|/pulls/[0-9]+/merge([?[:space:]]|$) ]]; then
  deny "direct merge; use ship-roadmap --fullauto"
fi

# Block disclosure commands, not legitimate assignments such as
# `export NODE_ENV=test` or `env NODE_ENV=test command`.
if [[ $command_text =~ ${start}${binary}printenv([^[:alnum:]_-]|$) ]] ||
  [[ $command_text =~ ${start}${binary}(declare|typeset)[[:space:]]+-x([^[:alnum:]_-]|$) ]] ||
  [[ $command_text =~ ${start}export([[:space:]]+-p)?[[:space:]]*${tail} ]]; then
  deny "environment-variable disclosure"
fi

# `env` discloses only when it lists: no operands, `-0`/`--null`, or nothing but
# `NAME=value` assignments. Assignment values stop at shell separators, so a long
# argument costs one linear scan.
if [[ $command_text =~ ${start}${binary}env([[:space:]]+(-0|--null))?[[:space:]]*${tail} ]] ||
  [[ $command_text =~ ${start}${binary}env([[:space:]]+[A-Za-z_][A-Za-z0-9_]*=[^[:space:];&|()]+)+[[:space:]]*${tail} ]] ||
  [[ $command_text =~ ${start}${binary}set[[:space:]]*${tail} ]]; then
  deny "environment-variable disclosure"
fi

# Shell reads are covered even on platforms that expose only a shell hook.
if is_env_name "$command_text"; then
  deny "reading environment files may disclose secrets"
fi

# The automerge authority reads a SHA-bound audit marker out of the PR comments
# (fullauto-merge.sh). Publication of that marker is the auditor's act, so a tool
# call that writes it is never a forged approval path: `audit-pr-gate comment`
# posts it idempotently after verifying the head. Comment bodies are matched on
# the marker text itself, whatever flag or transport carries it.
if [[ $command_text =~ audit-pr:merge-ready ]]; then
  deny "audit markers are posted by audit-pr-gate comment, never by hand"
fi

exit 0
