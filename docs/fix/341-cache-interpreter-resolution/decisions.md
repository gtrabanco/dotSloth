# decisions — 341-cache-interpreter-resolution

Append-only open-questions log (`open-questions@1`). One row per question; a
row closes with an owner answer, a "Decide for me" + reason, or `none`.

| Date | Q | Type | Status | Resolution |
|---|---|---|---|---|
| 2026-12-25 | Relay legs or inline `/execute-phase 341-cache-interpreter-resolution P1`? (triage prints `relay: bootstrap-needed`, seam `ask` — the owner's answer is required before any dispatch) | relay-seam | RESOLVED (owner answer 3d927b2a) | Relay legs — baton set `Active`, leg 1 dispatched. |
| 2026-12-25 | Cache file format — one file per command vs one combined file? | design-closure (own decision, low criticality) | RESOLVED (Decide for me) | One file per command (`brew-prefix`, `gem-gempath`, `python-user-base`) + binary-mtime sidecar line: simplest staleness rule, no partial-parse of a combined file, each block evolves independently. Cheap default recorded as an assumption. |
| 2026-12-25 | Cache TTL beyond binary mtime? | design-closure (own decision, low criticality) | RESOLVED (Decide for me) | No fixed TTL — mtime of the producing binary + explicit env precedence is sufficient; brew/gem/python locations change only on install/upgrade. Cheap default recorded as an assumption. |
| 2026-12-25 | `GEM_HOME` set — skip the gem block unconditionally or only when its `bin` is already on `PATH`? | design-closure (issue text) | RESOLVED (issue #341 wording) | Skip only when `GEM_HOME` is set **and** `${GEM_HOME}/bin` is already on `PATH` — issue #341 says "skip the whole block when `GEM_HOME` is already set and on PATH". The dotfiles template exports `GEM_HOME="$HOME/.gem"` without putting it on `PATH` at that point, so the unconditional reading would drop the gempath entries from every template shell and break cold behavior (AC2). |
