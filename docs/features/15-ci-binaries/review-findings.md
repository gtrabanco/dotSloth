# Review findings — 15-ci-binaries

OPEN rows only — appended by `review-change` (leg 4 coherence review,
2026-12-26 at HEAD 04aa97456cc090cfb89acaabc2e327d50cb654c7). Each row carries
its `VF-` finding-mark as a `## Log` line in `SPEC.md`; verification cells for
the `fold-findings` recheck materialization live there.

| id | file:line | axis | severity | class | route | folded |
|---|---|---|---|---|---|---|
| F1 | scripts/core/release.sh:137-144 | correctness | BLOCKER | fix-now | fold | yes |
| F2 | tests/ci/release.bats:161-194 | correctness | CRITICAL | fix-now | fold | yes |
| F3 | scripts/core/release.sh:143 | correctness | CRITICAL | fix-now | fold | yes |
| F4 | .github/workflows/ci.yml:1-23 | security | WARNING | fix-now | fold | yes |
| F5 | .github/workflows/release.yml:185-197 | security | WARNING | fix-now | fold | yes |
| F6 | .github/workflows/release.yml:88,103 | security | WARNING | fix-now | fold | yes |
