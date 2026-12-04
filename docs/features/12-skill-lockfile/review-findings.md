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

## Cycle 3 — review-change re-review (post-fold of N1–N3) — user-instructed, HEAD e0ad7b9

Counting under `review-mark@1` marks + forge receipts: cycles 1 and 2 completed; this
third cycle runs only under the user's explicit instruction (direct `/review-change`
invocation on the changed HEAD), per REVIEW_PROCESS.md.

Full pass over the branch diff (39 files vs origin/main, +3530/−122): four isolated
finder passes (review-code, review-security, review-verify, review-perf), one isolated
classifier (review-implementation) and one isolated debt transform (review-debt).
Folded rows N1–N3 re-verified at cited locations: both hook suites `rc 0` at e0ad7b9
(orchestrator repro); deleted test files absent from HEAD and invoked nowhere.
Architectural invariants: n/a (none declared). Handshake gate: absent
(`scripts/local-gate.mjs`) — declared gate commands run directly, absence recorded.
No prior ledger rows touched (L2 stays the one row at guard-command.sh:33 + security).

### Findings (cycle 3) — fix-now rows

| id | file:line | axis | severity | class | route | folded |
| F4 | .agentic-workflow/gate/gate-receipt.json:5-10 (+ gate-receipt.log:1) | verify/gate | critical | fix-now | fix-now | yes | Receipt degraded (unrecognized-gate-output): gate command references `scripts/local-gate.mjs` (absent), provenance head 14cadf1 ≠ reviewed HEAD e0ad7b9 — the last fold commit changed hook source under no green receipt |
| F5 | Makefile:103 | review-verify | warning | fix-now | fix-now | yes | `make gate` red at reviewed HEAD from pre-existing `shell/init-sloth.sh` shfmt drift (file absent from branch diff) — closeout cannot hand over a non-green gate; tools unpinned in the gate path |
| F6 | scripts/core/src/dotly.sh:3-8 | verify | warning | fix-now | fix-now | yes | New `.agentic-workflow/hooks/` shell surface (7 .sh) absent from every declared lint/format scope (`dotly::list_bash_files` covers bin/dotfiles_template/scripts/shell/installer/restorer only) |
| F7 | .agentic-workflow/hooks/guard-command.sh:50-57 | security | warning | fix-now | fix-now | yes | Direct-merge denial bypass via escaped space: `gh\ pr\ merge 12 --squash` ALLOWED; README claims "Direct merge commands are always blocked" |
| F8 | .agentic-workflow/hooks/guard-command.sh:79 | security | warning | fix-now | fix-now | yes | Bash-read `.env` guard bypass: `cat secrets.env` ALLOWED (regex requires non-alnum boundary before `.env`) while `cat .env` blocks |
| F9 | .agentic-workflow/hooks/guard-command.sh:33,79 | code-correctness | warning | fix-now | fix-now | yes | `.env`-name policy self-contradictory between checks: `--path .envrc` ALLOW, `--command "cat .envrc"` BLOCK; `.env.example` blocked both ways |
| F10 | .agentic-workflow/hooks/guard-command.sh:73 | perf | warning | fix-now | fix-now | yes | Superlinear regex backtracking on the per-command hot path: `env A=<100k-char token>` → 2.2s; scaling 10k→40k = 124→322ms |
| F11 | .agentic-workflow/hooks/guard-command.sh:50-79 | perf | warning | fix-now | fix-now | yes | 9 `printf\|grep` pipelines per match block ≈ ~20 fork/execs, ~100ms overhead per Bash/Read tool call |
| F12 | package.json:5-7 (+ bun.lock:652-658) | security/package | warning | fix-now | fix-now | yes | Unused npm deps `version@0.1.2` (drags archived `request@2.12.0`) and `view@1.1.1` (drags `cheerio 0.19.x`, `marked 0.3.4`) with no consuming code in the repo |
| F13 | .agentic-workflow/hooks/README.md:13-17 (+ CLAUDE.md:35) | docs-correctness | warning | fix-now | fix-now | yes | Activation docs instruct copying example files that do not exist (`.cursor/hooks.json.example`, `.github/hooks/agentic-workflow.json.example`, `.opencode/plugins/agentic-workflow-guard.ts.example`); CLAUDE.md claims an OpenCode adapter this same branch removed |
| F14 | skills-lock.json:3-14 | verify | warning | fix-now | fix-now | no | Lock file locks 2 of 3 committed skills (`initialize-awl` entry missing) and no script/hook/CI on the branch consumes `skills-lock.json` — closeout artifact incomplete and inert |

### Confirmation marks (finding-mark@1)

| VF-4 | .agentic-workflow/gate/gate-receipt.json · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck `cat .agentic-workflow/gate/gate-receipt.log` → `Module not found …/scripts/local-gate.mjs`; receipt verdict `degraded`; provenance head_sha ≠ HEAD | verify/gate | confirmed | finding-mark | n/a | n/a |
| VF-5 | Makefile:103 · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck verify-pass provisioned run (`shfmt v3.12.0`) `bash scripts/core/lint` → exit 1 on `shell/init-sloth.sh` (file absent from `git diff origin/main...HEAD --name-only`) | review-verify | confirmed | finding-mark | n/a | n/a |
| VF-6 | scripts/core/src/dotly.sh:3-8 · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck scope list read at HEAD — `.agentic-workflow/hooks` absent from all listed dirs; shellcheck/shfmt were run ad-hoc (not by any declared target) | verify | confirmed | finding-mark | n/a | n/a |
| VF-7 | .agentic-workflow/hooks/guard-command.sh · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck `bash .agentic-workflow/hooks/guard-command.sh --command 'gh\ pr\ merge 12 --squash'` → exit 0 (ALLOW), reproduced at reviewed HEAD | security | confirmed | finding-mark | n/a | n/a |
| VF-8 | .agentic-workflow/hooks/guard-command.sh · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck `bash .agentic-workflow/hooks/guard-command.sh --command 'cat secrets.env'` → exit 0 (ALLOW), reproduced at reviewed HEAD | security | confirmed | finding-mark | n/a | n/a |
| VF-9 | .agentic-workflow/hooks/guard-command.sh · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck orchestrator repro at HEAD: `--path .envrc` → rc 0 (ALLOW); `--command "cat .envrc"` → rc 2 (BLOCK) | code-correctness | confirmed | finding-mark | n/a | n/a |
| VF-10 | .agentic-workflow/hooks/guard-command.sh · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck perf-pass measurement on reviewed bytes: `env A=<100k-char token>` → 2.2s; 10k→20k→40k = 124→165→322ms | perf | confirmed | finding-mark | n/a | n/a |
| VF-11 | .agentic-workflow/hooks/guard-command.sh · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck perf-pass trace: 9 `printf\|grep` pipelines in the match blocks (~18-22 forks/call), ~100ms trivial-command invocation | perf | confirmed | finding-mark | n/a | n/a |
| VF-12 | package.json · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck `rg -n '"version": \["version@|"view": \["view@' bun.lock` → entries with `request@2.12.0`/`cheerio 0.19.x` deps; repo-wide rg over sources finds no consumer of either | security/package | confirmed | finding-mark | n/a | n/a |
| VF-13 | .agentic-workflow/hooks/README.md · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck `ls .cursor .github/hooks .opencode` → all absent at reviewed HEAD (`git ls-tree` empty) | docs-correctness | confirmed | finding-mark | n/a | n/a |
| VF-14 | skills-lock.json · reviewer review-change · HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd · recheck `rg -n 'initialize-awl' skills-lock.json` → no match; repo-wide `rg 'skills-lock'` (code) → no consumer, docs only | verify | confirmed | finding-mark | n/a | n/a |

### Run marks

| REVIEW-RAN | HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd | n/a | n/a | review-mark | n/a | n/a |
| GATE-RAN | HEAD e0ad7b99d7c4ba152a8ec142a984b3ce6cb764fd | make test (declared bats; absent in this env) + bash scripts/core/lint + shellcheck/shfmt (hooks tree, ad-hoc) | exit 1 | gate-ran | absent: scripts/local-gate.mjs — no handshake gate declared; declared gate commands run directly | make test 0 with provisioned bats (verify pass: 203/203) + hooks suites rc 0 (2/2, orchestrator repro); make lint 1 (pre-existing `shell/init-sloth.sh` shfmt drift, absent from branch diff); static_analysis infra-blocked this env (shellcheck install refused) — verify-pass provisioned run exit 0 |

### Reviewer marks (added-by-fold-note)

Fold note (cycle 3): F4–F14 are all NEW fix-now rows on surfaces never folded before
(gate receipt, Makefile gate, lint scope, guard regexes, hot-path cost, package deps,
activation docs, lock completeness) — no dedupe conflict with F1–F14 prior grammar
(no row re-litigates a prior folded location).

### Run marks

| REVIEW-RAN | HEAD 14cadf1dd7ba0aed9bf606e80f0e498f4344528f | n/a | n/a | review-mark | n/a | n/a |
| GATE-RAN | HEAD 14cadf1dd7ba0aed9bf606e80f0e498f4344528f | make test; bun scripts/core/static_analysis; shellcheck (changed .sh); make lint; bash .agentic-workflow/hooks/tests/*.sh | exit 1 | gate-ran | absent: scripts/local-gate.mjs — no handshake gate declared; runner gate-receipt run degraded (unrecognized-gate-output) | make test 0 (203/203), static_analysis 0, shellcheck 0, make lint 1 (shell/init-sloth.sh double blank line — pre-existing on origin/main, not in branch diff), hooks/tests 1 (N1–N3) |
## Cycle 4 — review-change re-review (user-instructed, post-fold of F4–F14) — HEAD f989dda

Full pass over the branch diff (39 files vs origin/main, +2706/−122, bun.lock excluded from
review reads, reviewed in the dep-advisory pass). Four isolated finder passes (review-code,
review-security, review-verify, review-perf), one isolated classifier (review-implementation),
one isolated debt transform (review-debt). Folded rows re-verified at cited locations: B1, M1–M4,
F1–F3, F5–F13, L9 all confirmed fixed at f989dda (both hook suites rc 0, 42/42 guard tests,
declared gate commands exit 0, shfmt -d clean across bin/scripts/shell/hooks). Architectural
invariants: n/a (none declared). Handshake gate: absent — the declared absence is recorded in the
GATE-RAN mark below; the declared gate commands were run directly and exited 0. No row
re-litigates a prior folded location; the cycle-4 family is new (guard regex tails, forgeable
audit authority, dep-advisory gate on the new tree, frozen-receipt contradiction, ## Log gap).
Next: the cycle-3 fold record below is intact and precedes cycle-4's rows.

### Findings (cycle 4) — fix-now rows

| id | file:line | axis | severity | class | route | folded |
| F15 | .agentic-workflow/hooks/guard-command.sh:102-103 | code+security | WARNING | fix-now | fix-now | yes |
| F16 | .agentic-workflow/hooks/fullauto-merge.sh:72-75 | security | WARNING | fix-now | fix-now | yes |
| F17 | bun.lock:96,102,190,248,312,482 | package/security | CRITICAL | fix-now | fix-now | yes |
| F18 | docs/workflow/REPOSITORY_STATE.md:62 (+54-55,91,93,178,181,205) | workflow (docs evidence) | WARNING | fix-now | resolve-repository-state | no |
| F19 | docs/features/12-skill-lockfile (a `## Log` entry with per-pattern swept declarations) | workflow | WARNING | fix-now | fold | yes |

F15 — printenv/declare/typeset disclosure patterns use tail `([[:space:]]|$)` instead of the
separator-aware tail the env/export patterns use: `printenv;`, `printenv|grep TOKEN`,
`declare -x;` all ALLOW (orchestrator repro at f989dda: rc 0); contradicts hooks README claim
"the policy blocks obvious environment disclosure". Fold: extend the tail regex
(`([^;&|)]|$)` per the env pattern) + add expect_block cases to test-command-guard.sh.
F16 — the automerge script's sole audit-authorization gate is `jq contains($marker)` over
`comments[].body` (fullauto-merge.sh:72-75); any `gh pr comment` (inline/--body-file), the
REST issues-comments API, or a raw curl POST can post the SHA-bound merge-ready marker, and the
guard has no pattern covering comment-body tools (its REST/GraphQL merge patterns do cover
merge calls, so the asymmetry is real); the README claims the wrapper is "the sole automated
merge authority ... only after a fresh SHA-bound audit" without disclosing the seam. Fold:
extend guard-command.sh to block comment-body commands carrying the marker, and disclose the
seam in hooks README + the fullauto-merge header. (Note: the host's operator-level permission
layer independently blocks marker-carrying inline bodies in THIS agent session; that layer is
not part of the reviewed repository and does not close the finding.)

F17 — the dependency tree ADDED by this change (top-level package.json + bun.lock are new files\s
in the diff) carries blocking advisories pinned inside bun.lock: cross-spawn@7.0.6 (critical,\sfixed 7.1.0, GHSA-ghv9-86vm-4vmm), @modelcontextprotocol/client@2.0.0 (high, fixed 2.2.0,\sfixed 2.2.0, GHSA-6qxp-fccf-f76h), @modelcontextprotocol/sdk@1.30.0 (high x3, fixed >=1.32.0),
fast-uri@3.1.5 via ajv@8.20.0 (high, fixed 3.1.9+); dependency-advisory pass resolved 326
packages / 79 advisories / 25 blocking. Fold: bump the tree (cross-spawn>=7.1.0, MCP
client>=2.2.0, SDK>=1.32.0, fast-uri>=3.1.9 via ajv override) until the advisory pass carries
zero blocking rows for the added tree.

F18 — the PR ships a frozen evidence doc contradicted by the bytes it cites in the same PR:
REPOSITORY_STATE.md:62 claims `.engram/.awl-agent-setup.json` declares `backends: [pi, opencode]` while the file declares `["pi"]`; rows :54-55, 91, 93, 178, 181, 205 still assert
opencode.json/opencode.jsonc/.opencode/plugins exist although commits 4dfae02 + e0ad7b9 in this
same diff delete them — no resolve-repository-state rotation recorded. Route: /resolve-repository-state
(sole writer of frozen facts). Never hand-edit the frozen rows.

F19 — the fold's execution log carries no `## Log` section and no `swept:` declarations although
the fold changed claim-shaped surfaces (REPOSITORY_STATE fact rows, hooks README authority
claims, TASKS gate checkboxes). Fold: write the unit doc's `## Log` entry with per-pattern
`swept: /<pattern>/<flags> -> expected <n> in <glob>` declarations before any closeout audits.

### Confirmation marks (finding-mark@1)

| VF-5 | .agentic-workflow/hooks/guard-command.sh:102-103 · reviewer review-change · HEAD f989dda
     · recheck `--command 'printenv; echo hi'` → exit 0 ALLOW · `--command 'declare -x; echo hi'`
     → exit 0 ALLOW · `--command 'env; echo hi'` → exit 2 BLOCK (confirmed at tested head)
| VF-6 | .agentic-workflow/hooks/fullauto-merge.sh:72-75 · reviewer review-change · HEAD f989dda
     · recheck in isolated security-pass context: inline gh comment / --body-file / REST
     issues-comments / curl POST all ALLOW×4; guard source: `rg 'audit-pr' guard-command.sh`
     → no match (confirmed at tested head)
| VF-7 | bun.lock:96,102,190,248,312,482 · reviewer review-change · HEAD f989dda · recheck direct
     read: pinned resolutions match the cited advisory versions; package.json is a NEW file in
     this diff (baseline 34d8e87 has none) → baseline-advisory rule inapplicable (confirmed at
     tested head)
| VF-8 | docs/workflow/REPOSITORY_STATE.md:62 · reviewer review-change · HEAD f989dda · recheck
     direct read: doc line vs `.engram/.awl-agent-setup.json` content mismatch confirmed;
     removal commits named above are in this same diff (confirmed at tested head)
| VF-9 | docs/features/12-skill-lockfile/* · reviewer review-change · HEAD f989dda · recheck
     `rg '## Log' docs/features/12-skill-lockfile/` → no match · `rg 'swept:' ...` → no match
     (confirmed at tested head) |

### Run marks

| REVIEW-RAN | HEAD f989ddae3daed5c99e29a90c0b14ed909bf3915a | n/a | n/a | review-mark | n/a | n/a |
| GATE-RAN | HEAD f989ddae3daed5c99e29a90c0b14ed909bf3915a | bash scripts/core/lint (provisioned shfmt v3.12.0) + bash
     scripts/core/static_analysis (provisioned shellcheck v0.10.0) + make gate + make lint +
     hooks suites test-command-guard.sh + test-fullauto-merge.sh + ceremony acceptance hash/
     check-drift | exit 0 | gate-ran | absent: scripts/local-gate.mjs — no handshake gate
     declared; runner gate-receipt run refused both --gate slot forms (parses the value as a
     Bun module; rejects the repo's shell gate scripts) — the declared absence is recorded
     here; the declared gate commands ran directly | scripts/core/lint rc 0 · static_analysis rc
     0 · make gate rc 0 · make lint rc 0 · test-command-guard.sh rc 0 (9 allowed, 32 blocked,
     adapters normalized) · test-fullauto-merge.sh rc 0 (transient marker cleaned; PR comment
     idempotent) · acceptance hash 0 (blob-sha eb2e6a26952ff189aa62b3b5eda65c9cc34703276419a591c9460b17046cb24e)
     · acceptance check-drift 0 (34d8e87..HEAD enforced both receipts carrying the same digest) |

## Cycle 3 fold — F4–F14 (fold-findings)

Folded in one batch, one root cause per group; the gate ran at the batch's bytes
before the closing commit.
|---|---|---|
| guard mechanism | F7 F8 F9 F10 F11 | `guard-command.sh` matched with nine `printf\|grep` pipelines per check over un-normalized input, with per-pattern regex tails that rescan; replaced by one bash-native matcher, backslash/newline normalization, a 4096-byte scan cap and a basename-judged `.env` policy shared by the path and command checks |
| dependency hygiene | F12 | `version@0.1.2` / `view@1.1.1` (unconsumed, pulling archived `request@2.12.0` + `cheerio 0.19.x`) removed; `bun.lock` regenerated; the NRS dependency row corrected |
| docs reality | F13 | hooks activation table trimmed to the shipped adapters; the removed OpenCode claim dropped from `CLAUDE.md` |
| gate integrity | F4 F5 F6 | `shell/init-sloth.sh` formatting drift corrected so `shfmt -d` is clean at the pinned v3.8.0; `.agentic-workflow/hooks` added to `dotly::list_bash_files` so hooks are formatted and analysed by the declared gate; hooks formatted to that gate; the degraded/stale gate receipt deleted (its per-check rows cannot be produced — `gate-producer@1`'s `absent` clause forbids fabricating one) and the regenerable directory ignored |

F14 stays open (`folded: no`): `BLOCKED` — adding the missing `initialize-awl`
entry needs registry provenance (`source` + `computedHash`) that this repository
does not hold, and the file is awl's harness artifact rather than a feature-12
output. A hash is never fabricated to close a row.

### Fold 5 outcome (cycle 4 rows)

| id | verdict |
|---|---|
| F15 | folded — guard disclosure tails now use `([^[:alnum:]_-]|$)`; 4 expect_block cases added |
| F16 | folded — the guard denies any command carrying the audit marker text, with its sanctioned writer named; README discloses the seam the command policy cannot reach |
| F17 | folded — `overrides` pin the flagged packages to patched versions; the advisory pass reports 0 blocking rows (was 25) |
| F18 | blocked — `docs/workflow/REPOSITORY_STATE.md` is a frozen receipt whose only writer is `/resolve-repository-state`; `runner repository-state` refuses it (`missing-table: no snapshot table under "## Snapshot"`), so the row cannot be closed by hand-editing here |
| F19 | folded — the carrier is legacy (no `## Findings`, side ledger present), so the `swept:` declarations land in `progress.md`, the legacy-shaped receipt; all three reproduce (0, 0, 7) |

## audit-pr re-audit — BLOCKED verdict (2026-12-04)

Verdict `BLOCKED` at head `1d348675c241b67658b1c44898f989fa6dbf7d8d` (PR #340).
Rows persisted per audit-pr process step 6 (outcome `fail` only). The
acceptance-coverage and architectural-invariants results ride on F20 (both are
receipt-carried fields with no receipt at head); the docs-updated gate rides on
open row F18 (same evidence, not duplicated); the closure gate is a non-blocking
`design-debt` warning (no `Capability closure` heading in SPEC.md — block
predates the rule), not a finding.

| id | file:line | axis | severity | class | route | folded |
|---|---|---|---|---|---|---|
| F20 | gate: Review receipt — `runner review-receipt verify --pr 340` → exit 3, `status: absent` (no `review-change:pass` marker); newest repair receipt at this head answers `repairJudge.current=false` ("receipt class ceremony, re-derived behaviour-bearing", route RE-REVIEW-REQUIRED) | Review receipt | BLOCKER | fix-now | /review-change | no |
| F21 | .agentic-workflow/gate/gate-receipt.json — `runner gate-receipt verify` → exit 4, `status: stale`, `verdict: fail` (changed since receipt: bun.lock, progress.md, review-findings.md, package.json) | gate-receipt | BLOCKER | fix-now | runner gate-receipt run | no |
| F22 | gh run 47409863531 @1d34867 — run conclusion `failure`; required check `🚀 Build (macos-latest)` (branch protection, strict) CANCELLED alongside Format/Tests macos-latest | ci | BLOCKER | fix-now | re-run/fix CI on branch | no |
| F23 | `runner unit-lineage --unit 12-skill-lockfile` → LINEAGE BLOCKED (triage re-derivation failed: lane-era mandatory sections missing; no legacy `## Pre-execution review receipt v1 — plan` in progress.md) | Pre-execution lineage | BLOCKER | fix-now | /unit-lane 12-skill-lockfile --retriage | no |
| F24 | docs/features/12-skill-lockfile/SPEC.md:## Acceptance criteria — 9 ACs, all unchecked, none links a demonstration; PR body renders no AC section (ACCEPTANCE.md AC1 likewise links none) | acceptance-coverage | BLOCKER | fix-now | execute-phase — link one demonstration per AC, rendered in the PR body | no |
| F25 | PR #340 body — `closingIssuesReferences` → `nodes: []` for #330 (state OPEN); the only `Closes #330` is backticked inside a changes bullet (F2 was folded but the GitHub-side effect never landed) | traceability | BLOCKER | fix-now | add a bare `Closes #330` line to the PR body | no |
| F26 | git diff main...HEAD — 30 of 39 changed paths outside SPEC 12 scope (.agentic-workflow/hooks, .agents/skills, .engram/.mcp/.serena/.claude config, bun.lock/package.json, Makefile, REPOSITORY_STATE, MEMORY_POLICY, opencode.jsonc removal); no unit doc, SPEC amendment, or issue governs them | scope-creep | BLOCKER | fix-now | split out-of-scope work into its own unit/PR, or record user-approved scope in SPEC 12, then re-audit | no |
