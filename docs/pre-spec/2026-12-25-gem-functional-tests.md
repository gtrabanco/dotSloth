# Pre-spec — 2026-12-25 — gem-functional-tests

```text
pre-spec@1
checklist:
  unit_kind: feature            # route = unit-lane --from-issue #273; no unit folder existed; roadmap feature folder, not docs/fix
  risk_tier: standard           # ceremony tier classify --paths tests/package/gem.bats → standard (executable-content, signals: [], ceremony: unit-doc, verification: gates) — runner verdict, restated not decided
  dependency_merged: true       # feature 09 mock-harness PR #303 merged (forge-read pr 303 → state=closed, merged=true) — the issue's reopen trigger fires
  issue_state: open             # forge-read issue 273 → state=open, labels=enhancement (verify date 2026-12-25)
  claims_verified: true         # both claims confirmed at HEAD b021803: tests 5-6 are grep-based (tests/package/gem.bats:30-52); gem::update_apps captures `gem outdated 2> /dev/null` and checks gem_outdated_exit (scripts/package/src/package_managers/gem.sh:44-69)
  acs_source: issue             # ACs induced from issue #273 § Acceptance criteria (4 checkboxes, owner-authored) + differential contract from fix/265 SPEC ACs
  scenario_observed: true       # FEA-01: the maintainer runs `bats tests/package/gem.bats`; behavioral tests exercise gem::update_apps against a stub gem (verified live: T1 exit=1 error · T2 "Already up-to-date" · T3 parse+update echo · T4 stderr discarded)
  lane_collision: none          # ANY-01: only fix/341 open on a different surface; tests/package untouched by any open unit
  reversibility: revert-diff    # ANY-02: test-only change, undone by reverting its own diff
  open_questions: none          # one-shot evidence — the issue body names the actor, the three stub scenarios, and the non-goal (no duplication); the tooling gap is closed
```

## Claim verification (evidence, HEAD b021803)

| Issue claim | Evidence |
|---|---|
| Tests 5-6 in `tests/package/gem.bats` grep the source file instead of calling the function | `tests/package/gem.bats:30-52` — `grep -q 'gem_outdated_exit' …`, `grep -q 'gem outdated 2> /dev/null' …` |
| A true functional test needs a mock of `gem outdated` with the three exit/stdout shapes | `tests/helpers/mock.sh` provides exactly that (feature 09, merged via PR #303): `mock_command gem --exit-code 1 --stdout ""`, `--exit-code 0 --stdout ""`, `--exit-code 0 --stdout "pkg (a < b)"`, plus `--stderr` for the discarded-stderr scenario — stubs land in `tests/helpers/mocks/`, PATH-prepended by `tests/helpers/setup.bash:13` |
| "This issue tracks upgrading them to true functional tests when a mock harness is available" | The harness is available and merged; the trigger named in the 2026-07-06 triage comment fires |
| Real `gem` is unavailable here, so functional tests could not run without mocks | `command -v gem` → not found (no Ruby in the environment); only the mocked layer can pass both locally and in CI — the same reason the issue was postponed until the harness existed |

## Differential contract (what must keep behaving, from fix/265 SPEC ACs)

| gem::update_apps scenario | Expected observable |
|---|---|
| `gem outdated` exits non-zero (any code, stdout empty) | return 1 + `output::error` message naming the exit code — never "Already up-to-date" |
| `gem outdated` exits 0, stdout empty | return 0 + `output::answer` "Already up-to-date" |
| `gem outdated` exits 0, stdout = `pkg (cur < new)` | return 0 + per-package `♦️ pkg` / `└ cur -> new` block and a `gem update pkg` call |
| `gem outdated` exits non-zero AND prints error text on stdout | exit code wins: return 1, stdout garbage is never parsed as packages |
| `gem outdated` stderr | discarded (`2> /dev/null`), never parsed as package names |

The false-positive regression pair (non-zero exit with non-empty stdout, and
non-zero exit with error text on stderr) is the #265 scenario the grep guards
were protecting — functional versions keep exactly that protection with the
string-presence crutch removed.

## Non-goals (from the issue body — not widened)

- No new mock-harness capabilities: existing `mock_command`/`clear_mocks` cover all four scenarios (verified live).
- No duplicated grep tests — converted, not added (issue AC 4).
- No production-code change (`scripts/package/src/package_managers/gem.sh` untouched).
