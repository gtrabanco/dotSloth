# Roadmap

The single source of truth for feature **numbering, ordering, and dependencies**.
Every feature folder under `docs/features/<NN>-<slug>/` must have a row here, and
every row must have a corresponding folder.

## Features

| # | Slug | Status | Depends on | Description | Issue |
|---|------|--------|------------|-------------|-------|
| 01 | `rust-tooling` | in-progress | — | Rust CLI tooling workspace: docparser replaces docpars/docopts, shared clap-rs basis for `dot`/`up` migration | [#236](https://github.com/gtrabanco/dotSloth/issues/236) |
| 02 | `rust-dot-cli` | done · [#344](https://github.com/gtrabanco/dotSloth/pull/344) | 01 | Migrar comando `dot` a Rust con clap-rs para parsing robusto | [#237](https://github.com/gtrabanco/dotSloth/issues/237) |
| 03 | `rust-up-cli` | planned | 01 | Migrar comando `up` a Rust con manejo robusto, timeouts, feedback | [#238](https://github.com/gtrabanco/dotSloth/issues/238) |
| 04 | `upstream-sync` | done | — | Sincronizar mejoras upstream de CodelyTV/dotly · [#215](https://github.com/gtrabanco/dotSloth/pull/215) | [#214](https://github.com/gtrabanco/dotSloth/issues/214) |
| 05 | `testing-framework` | done | — | Implementar sistema de testing completo con bats-core · [#251](https://github.com/gtrabanco/dotSloth/pull/251) | [#250](https://github.com/gtrabanco/dotSloth/issues/250) |
| 06 | `pm-timeouts` | done | — | Mejorar sistema de package managers con timeouts configurables · [#294](https://github.com/gtrabanco/dotSloth/pull/294) | [#292](https://github.com/gtrabanco/dotSloth/issues/292) |
| 07 | `restorer-v2` | done | — | Mejorar restorer con validación, rollback, restauración parcial · [#295](https://github.com/gtrabanco/dotSloth/pull/295) | [#296](https://github.com/gtrabanco/dotSloth/issues/296) |
| 08 | `test-coverage-expansion` | done | — | Add tests for sloth_update.sh auto-updater flow + critical path coverage · [#293](https://github.com/gtrabanco/dotSloth/pull/293) | [#291](https://github.com/gtrabanco/dotSloth/issues/291) |
| 09 | `mock-harness` | done | — | Mock harness for external commands (unblocks #268, #273) · [#303](https://github.com/gtrabanco/dotSloth/pull/303) | [#302](https://github.com/gtrabanco/dotSloth/issues/302) |
| 10 | `core-library-tests` | done | 09 | Deep functional tests for core libraries (array, str, json, git) · [#310](https://github.com/gtrabanco/dotSloth/pull/310) | [#301](https://github.com/gtrabanco/dotSloth/issues/301) |
| 11 | `local-ci-pre-commit` | done | — | Add pre-commit hooks (format → lint → test), local Makefile targets, CI format job, and merge gate constraint · [#327](https://github.com/gtrabanco/dotSloth/pull/327) | [#328](https://github.com/gtrabanco/dotSloth/issues/328) |
| 12 | `skill-lockfile` | done | — | Package dump/import for agent skills (`bunx`/`npx` skills) with YAML lockfile and skills.sh integration · [#340](https://github.com/gtrabanco/dotSloth/pull/340) | [#330](https://github.com/gtrabanco/dotSloth/issues/330) |
| 13 | `sloth-single-binary` | done · [#348](https://github.com/gtrabanco/dotSloth/pull/348) | 01 | Single self-contained binary: `sloth dot|up|sloth|pbcopy/pbpaste|open` subcommands over the Rust workspace, env-var config (`DOT_SCRIPTS_DIR`, `DOT_UP_EXTENSIONS`), day-1 self-update, bundled core scripts | [#342](https://github.com/gtrabanco/dotSloth/issues/342) |

| 14 | `gem-functional-tests` | in-progress | 09 | Convert #265 grep-based regression guards (tests 5-6 in `tests/package/gem.bats`) into functional `gem::update_apps` tests using the mock harness | [#273](https://github.com/gtrabanco/dotSloth/issues/273) |
| 15 | `ci-binaries` | in-progress | 13 | CI automation rebuilt around the Rust workspace: auto-generate binaries on main merges (dot/sloth × linux/darwin/freebsd × x86_64/aarch64) with checksums + `stable` marker; push/PR triggers restored; legacy jobs fixed or retired | [#346](https://github.com/gtrabanco/dotSloth/issues/346) |
## Fixes

| # | Folder | Status | Depends on | Description | Issue |
|---|--------|--------|------------|-------------|-------|
| 268 | `268-restorer-installer-tests` | done · [#324](https://github.com/gtrabanco/dotSloth/pull/324) | — | tests for restorer and installer bootstrap | [#268](https://github.com/gtrabanco/dotSloth/issues/268) |
| 300 | `300-audit-set-euo-pipefail` | pending | — | audit standalone scripts for missing set -euo pipefail | [#300](https://github.com/gtrabanco/dotSloth/issues/300) |
| 329 | `329-bun-dump-readonly-error` | done · [#331](https://github.com/gtrabanco/dotSloth/pull/331) | — | fix `dot package dump` crash with custom manager files lacking dump function | [#329](https://github.com/gtrabanco/dotSloth/issues/329) |
| 333 | `333-happy-path-import-test` | done · [#335](https://github.com/gtrabanco/dotSloth/pull/335) | — | add happy-path integration test for skills::import | [#333](https://github.com/gtrabanco/dotSloth/issues/333) |
| 338 | `338-package-import` | done · [#339](https://github.com/gtrabanco/dotSloth/pull/339) | — | correct skills::import install command (skills add subcommand) | [#338](https://github.com/gtrabanco/dotSloth/issues/338) |

## Status legend

- `idea` — a roadmap row exists, but product design has not been completed. Next action: design step of `unit-lane`.
- `defined` — `SPEC.md` exists with its product half complete and `Design status: designed`.
- `planned` — in the roadmap, not started
- `in-progress` — branch open, phases executing
- `done` — built and its PR open (the last step opened the PR); **merge state lives
  in the forge**, not the status — a `done` row may still be awaiting a human merge

## Conventions

- Numbers are assigned in order and never reused.
- A feature that depends on another cannot start until its dependency is **merged**
  (not merely `done` — a `done` dep with an open PR isn't on `main` yet).
- A unit is executable only when `planned` or above. Sub-`planned` work returns to design (`idea`) or planning (`defined`) before execution.
- Keep this table consistent with the feature folders (the `audit-docs` skill
  checks for drift).
- Each feature should have a corresponding GitHub issue referenced in the Issue column.
- When a feature PR is merged, close the referenced issue.
