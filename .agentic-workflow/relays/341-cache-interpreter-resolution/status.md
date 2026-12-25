# Baton — 341-cache-interpreter-resolution

State: Active
Legs: 1 → 2
Phase: P2
Location: branch `fix/341-cache-interpreter-resolution` @ 1ca5940 (base `main` 4da0217; worktree `.worktrees/fix-341-cache-interpreter-resolution`, inside the repo root because the agent write guard only permits paths under it — the planned sibling `../dotSloth-…` was refused)
Progress: P1 done (1ca5940): `shell/init-sloth.sh` caches brew `--prefix`, `gem env gempath` and `python3 site.USER_BASE` under `$XDG_CACHE_HOME/sloth` (fallback `~/.cache/sloth`, `chmod 700`, unwritable dir disables caching) via `sloth::cached` + `sloth::mtime`; entries stamped with the producing binary mtime; `GEM_HOME` already on PATH skips the gem block; `USER_BASE` computed once and reused; helpers unset at the trailing loader unset line. Gate green + full `bats --recursive tests/` 203 ok at 81402d3.
Evidence: `docs/fix/341-cache-interpreter-resolution/SPEC.md` · its `## Evidence` rows, never copied here
Gaps: P2 bats battery `tests/shell/init_sloth.bats` (AC1–AC6, AC8), P3 full gate + PR with `Closes #341` (merge needs explicit human permission) + review receipt at PR head before Complete; obligations O1–O8 all still `planned` in the SPEC obligations table
Checks: `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/static_analysis` · exit 0 (verified at 81402d3; P1 code unchanged at 1ca5940); `bats --recursive tests/` 203 ok / 0 failures (verified at 81402d3; P1 code unchanged at 1ca5940)
Review: pending
Blockers: none
