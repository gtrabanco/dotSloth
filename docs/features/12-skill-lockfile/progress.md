# Progress: 12-skill-lockfile

## P1: Core infrastructure
- Status: done
- Goal: YAML parser/writer, wrapper scripts producing `.skill-lock.json`, skills.sh skeleton
- Result:
  - `scripts/package/src/lib/yaml.sh` — 6 functions: `yaml::write_value`, `yaml::write_array_item`, `yaml::write_array`, `yaml::write_document`, `yaml::read_value`, `yaml::read_array`
  - `scripts/package/src/wrappers/skills-add-bunx.sh` — bunx wrapper with directory diffing and `.skill-lock.json` write
  - `scripts/package/src/wrappers/skills-add-npx.sh` — npx variant of above
  - `scripts/package/src/package_managers/skills.sh` — skeleton with `skills::title`, `skills::is_available`, `skills::setup`, no-op `skills::dump`/`skills::import`
- Gate: static_analysis ✓, lint ✓

## P2: Dump flow
- Status: done
- Goal: Skills discovery (`.skill-lock.json` primary, `package.json` fallback), provider grouping, YAML output
- Result:
  - `skills::_discover_skills_with_lockfiles` — scans `$HOME/.agents/skills/` for `.skill-lock.json`, extracts provider/branch/agents/command
  - `skills::_discover_skills_from_package_json` — fallback for skills without lockfiles, reads `package.json` name/branch
  - `skills::dump` — orchestrates discovery → merge → group-by-provider → `yaml::write_document` to `$DOTFILES_PATH/agents/skill-lock.yaml`
  - Fixes to `yaml.sh`: `yaml::write_value` outputs bare `key:` for empty values; `yaml::write_array` reads indent from last positional arg
- Gate: static_analysis ✓, lint ✓

## P3: Import flow
- Status: done
- Goal: Read `skill-lock.yaml`, reinstall skills via `bunx`/`npx` wrappers, verification, summary reporting
- Result:
  - `skills::_parse_yaml_document` — state machine parser using `yaml::read_value` for format validation, indent-level tracking for provider/skill/agent extraction
  - `skills::_parse_yaml_raw` — fallback regex-based parser for malformed YAML
  - `skills::_execute_single_install` — constructs command from `command` field + provider/branch/agent, executes via bash array to preserve `#branch` literal
  - `skills::_verify_install` — checks `$SKILLS_DIR/<name>` exists and `.skill-lock.json` is present
  - `skills::import` — orchestrates: format validation → parser selection → per-entry iteration with agent loop → failure aggregation → summary
  - Edge cases: missing YAML file (error), invalid format (version error), missing required fields (skip with warning), `bunx`/`npx` not found (per-entry error), empty agents (install without `--agent`), all-fail (exit 1), partial success (exit 0)
- Gate: static_analysis ✓, lint ✓

## P4: Testing & Hardening
- Status: done
- Goal: Integration tests, code hardening, gate verification
- Result:
  - `tests/package/skills.bats` — 22 tests covering: function existence (5), discovery helpers (6), dump flow (3), import flow (3), verify install (2), execute single install (1), YAML parser (3)
  - YAML parse error line numbers (`_emit_parse_error` with `line_num` tracking in `_parse_yaml_document`)
  - Reimport idempotency (`_execute_single_install` checks existing `.skill-lock.json` and skips)
  - Command availability detection (`command -v $cmd_tool` in `skills::import`)
  - Missing-command guard in both wrapper scripts
  - `_json_read_array_flat` regex fix (accepts optional spaces after colon)
- Gate: static_analysis ✓, lint ✓, `make test` ✓ (all 199 tests / 0 failures)

## Closeout: L9 resolution
- P3 manual import gate checked with justification: covered by automated test
  `import: installs skills from valid YAML lockfile` (tests/package/skills.bats)
  plus the already-completed P4 manual `dot package import` gate.
- review-findings.md L9 marked folded: yes.

## Fold 5 — review cycle 4 findings (F15–F17) sweep declarations

Claim-shaped surfaces this fold changed: the guard's disclosure patterns and its
audit-marker policy, and the hooks README's automated-merge claim. Each stale
form's survivor count outside the surfaces that legitimately keep it (the
ledger's own quote of the finding, the fixtures that must carry the marker to
exercise the guard) is declared here.

swept: /printenv\(\[\[:space:\]\]\|\$\)/ → expected 0 in .agentic-workflow/hooks/
swept: /declare\|typeset\)\[\[:space:\]\]\+-x\(\[\[:space:\]\]\|\$\)/ → expected 0 in .agentic-workflow/hooks/
swept: /audit-pr:merge-ready/ → expected 7 in .agentic-workflow/hooks/
