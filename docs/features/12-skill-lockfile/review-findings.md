# Review findings — 12-skill-lockfile

## Original findings (from prior audit)

Rows reconstructed from the `/audit-pr` BLOCKED verdict on PR #340
(`feat/12-skill-lockfile-p2-closeout` → `main`), per fold-findings Step 0 and
the audit-pr delivery contract.

| id | file:line | axis | severity | class | route | folded |
| F1 | .github/workflows/ci.yml (paths-ignore: docs/**) | review-verify | med | fix-now | fix-now | yes | *Folded: known project-wide CI config ignores all docs/* — not scoped to this feature |
| F2 | PR #340 body — Closes #330 backticked in review-findings.md | workflow | med | fix-now | fix-now | yes |
| F3 | Makefile — no `gate` target; docs gate is `static_analysis`+`lint` | review-verify | low | fix-now | fix-now | yes |

## New findings (PR #340 review pass — code, security, verify)

### BLOCKER / CRITICAL (must fix before merge)

| id | file:line | axis | severity | class | route | folded |
| B1 | .agentic-workflow/hooks/fullauto-merge.sh:48 — `repo` variable held JSON object, now fixed to `repo_owner` via `-q '.nameWithOwner'` extraction | code-correctness | critical | fix-now | fix-now | yes | Fixed: extracted `repo_owner` string, updated `repos/$repo` → `repos/$repo_owner` in gh api call |

### MEDIUM fixes (done before merge)

| id | file:line | axis | severity | class | route | folded |
| M1 | .agentic-workflow/hooks/fullauto-merge.sh:42-43 — `head_sha` and `remote_head` were identical (no-op check). Now re-fetches PR head before merge via `fresh_head=$(gh pr view "$pr" --json headRefOid -q '.headRefOid')` | code-correctness | medium | fix-now | fix-now | yes | Fixed: added pre-merge PR head re-fetch with clear error message |
| M2 | .agentic-workflow/hooks/fullauto-merge.sh:70 — `base64 --decode` is GNU-specific; replaced with portable `base64 -d` | code-portability | medium | fix-now | fix-now | yes | Fixed: replaced with POSIX-compatible `base64 -d` |
| M3 | .agentic-workflow/hooks/fullauto-merge.sh:109 — `gh pr merge` failure not handled by set -e; now wrapped with `|| fail "merge failed"` | code-correctness | medium | fix-now | fix-now | yes | Fixed: added error handler |
| M4 | docs/features/ROADMAP.md:row 12 — PR link #332 now updated to #340 | workflow | medium | fix-now | fix-now | yes | Fixed: updated PR link to #340 |

### LOW / INFO (nice-to-have, not blocking merge)

| id | file:line | axis | severity | class | route | folded |
| L1 | .agentic-workflow/hooks/guard-command.sh:3 — missing `set -o pipefail` (fullauto-merge.sh has it). Align for consistency. | arch-consistency | low | proposal | replan-in-unit | no | |
| L2 | .agentic-workflow/hooks/guard-command.sh:28 — `is_env_path` regex may false-positive on `config.env` (not dot-env). Tighten to `(^|/)\.env($|[./])` | security | low | proposal | replan-in-unit | no | |
| L3 | .agentic-workflow/hooks/guard-command.sh:55 — `printenv` pattern doesn't catch `echo "printenv"` (quote-delimited). Minor — guard is not a sandbox | security | low | ignore | ignore | no | Document: quote-delimited printenv is not a real attack vector |
| L4 | .agentic-workflow/hooks/guard-command.sh:60 — `.env.local`/`.env.production` paths not caught by `is_env_path` regex (only the command pattern catches them). Gap is low-severity | security | low | proposal | replan-in-unit | no | Append alternation `.env\.[a-zA-Z0-9_]` to regex |
| L5 | .agentic-workflow/hooks/tests/test-command-guard.sh — missing tests for `env > file.txt` bypass, `env 2>/dev/null`, `env FOO=bar` | test-coverage | low | proposal | replan-in-unit | no | Add expect_block tests for env bypass variants |
| L6 | .agentic-workflow/hooks/tests/test-fullauto-merge.sh — missing test for base64 decode failure and gh pr merge failure path | test-coverage | low | proposal | replan-in-unit | no | Add test fixtures |
| L7 | .agentic-workflow/hooks/adapters/copilot-guard.sh:18-20 — no stdout output on allow; Copilot may expect JSON. Consider `printf '{"continue":true}\n'` before exit 0 | code-correctness | low | proposal | replan-in-unit | no | |
| L8 | .agentic-workflow/hooks/adapters/pre-tool-guard.sh:14 uses `exec`, copilot-guard.sh calls as child process — inconsistent. Document why or unify | arch-consistency | low | proposal | replan-in-unit | no | Document design choice |
| L9 | docs/features/12-skill-lockfile/TASKS.md: P3 manual test gate still unchecked `[ ] Manual test: skills::import on valid YAML` | workflow | low | proposal | replan-in-unit | yes | Folded: gate checked with justification note — automated test `import: installs skills from valid YAML lockfile` (tests/package/skills.bats) covers install commands + summary output, and the P4 manual `dot package import` gate was already checked |

## Cycle 2 — review-change re-review (delta→full escalation), HEAD 14cadf1

Delta mode per fold receipt (reviewed=243044e, sha=0ae80eb, route=RE-REVIEW-REQUIRED).
Width escalation fired: the delta includes files outside the fold batch's cited-file union
(.pi/mcp.json, opencode.json/opencode.jsonc + .opencode plugin, .serena/project.yml) →
full pass over the branch diff (39 files vs origin/main, +2646/−122). Folded rows
re-verified at cited locations: B1, M1–M4, F2, F3, L9 confirmed fixed; F1 keeps its
recorded project-wide disposition; L1–L8 remain open proposals.

### Findings (cycle 2)

| id | file:line | axis | severity | class | route | folded |
| N1 | .agentic-workflow/hooks/tests/test-fullauto-merge.sh (cause: .agentic-workflow/hooks/fullauto-merge.sh:42-43) | review-verify | medium | source | fix-now | yes |
| N2 | .agentic-workflow/hooks/tests/test-opencode-guard.sh:6 | review-verify | medium | source | fix-now (delete) | yes |
| N3 | .agentic-workflow/hooks/tests/test-init-workspace-contract.sh:8,20-25,76 | review-verify | medium | source | fix-now (delete) | yes |

> Fold note (cycle 2): N2/N3 are deletion findings — their protected surfaces are confirmed gone
> (.opencode plugin removed at 4dfae02; template/ + skills/init-workspace/ never existed in dotSloth).
> The rows were initially typed plain `fix-now`; the route is corrected to `fix-now (delete)` per
> test-deletion-authority@1 so the fold executes the evidenced deletion (ground: dead-surface).

**N1 — regression of B1.** Fold 1f2aedd replaced jq extraction with `gh repo view --json … -q …`;
the test's fake gh ignores `-q` and returns the full JSON blob → `default_base` becomes the blob →
"PR base is not the forge default branch", exit 1. Repro: `bash .agentic-workflow/hooks/tests/test-fullauto-merge.sh`
at 14cadf1 → exit 1; same test with wrapper at 1f2aedd~1 → PASS. The wrapper is valid against real gh
(`-q` is supported); the fixture is stale. Fix: emulate `-q` in the fixture or revert to jq extraction —
test must be green, assertions not weakened.

**N2 — dead reference.** Commit 4dfae02 removed `.opencode/plugins/agentic-workflow-guard.ts`
("keep only pi") but the test still copies it → `cp: No such file or directory`, exit 1.
Fix: delete the test (branch intent is pi-only) together with its call site in test-init-workspace-contract.sh.

**N3 — scaffold test unrunnable in this repo.** Test from the awl package repo: references
`template/…` and `skills/init-workspace/references/BOOTSTRAP_DISCOVERY.md`, which do not exist in
dotSloth; `repo_root` computed with 4 `..` levels (→ parent of repo) instead of 3; also invokes
test-opencode-guard.sh. Has never passed in this repo. Fix: delete from dotSloth (belongs to the
awl package scaffold).

### Confirmation marks (finding-mark@1)

| VF-1 | .agentic-workflow/hooks/tests/test-fullauto-merge.sh · reviewer review-change · HEAD 14cadf1dd7ba0aed9bf606e80f0e498f4344528f · recheck `bash .agentic-workflow/hooks/tests/test-fullauto-merge.sh` → exit 1 "PR base is not the forge default branch"; same test with wrapper at 1f2aedd~1 → PASS | review-verify | confirmed | finding-mark | n/a | n/a |
| VF-2 | .agentic-workflow/hooks/tests/test-opencode-guard.sh · reviewer review-change · HEAD 14cadf1dd7ba0aed9bf606e80f0e498f4344528f · recheck `bash .agentic-workflow/hooks/tests/test-opencode-guard.sh` → exit 1 "cp: … .opencode/plugins/agentic-workflow-guard.ts: No such file or directory" | review-verify | confirmed | finding-mark | n/a | n/a |
| VF-3 | .agentic-workflow/hooks/tests/test-init-workspace-contract.sh · reviewer review-change · HEAD 14cadf1dd7ba0aed9bf606e80f0e498f4344528f · recheck `bash .agentic-workflow/hooks/tests/test-init-workspace-contract.sh` → exit 1 (missing template/ + skills/init-workspace/, repo_root one level too high, invokes test-opencode-guard.sh) | review-verify | confirmed | finding-mark | n/a | n/a |

### Run marks

| REVIEW-RAN | HEAD 14cadf1dd7ba0aed9bf606e80f0e498f4344528f | n/a | n/a | review-mark | n/a | n/a |
| GATE-RAN | HEAD 14cadf1dd7ba0aed9bf606e80f0e498f4344528f | make test; bun scripts/core/static_analysis; shellcheck (changed .sh); make lint; bash .agentic-workflow/hooks/tests/*.sh | exit 1 | gate-ran | absent: scripts/local-gate.mjs — no handshake gate declared; runner gate-receipt run degraded (unrecognized-gate-output) | make test 0 (203/203), static_analysis 0, shellcheck 0, make lint 1 (shell/init-sloth.sh double blank line — pre-existing on origin/main, not in branch diff), hooks/tests 1 (N1–N3) |