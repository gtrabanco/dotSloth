# Baton — 341-cache-interpreter-resolution

State: Active
Legs: 1 → 2
Phase: P2
Location: branch `fix/341-cache-interpreter-resolution` @ 09501d0 (base `97795e3`; worktree `.worktrees/fix-341-cache-interpreter-resolution`, inside the repo root because the agent write guard only permits paths under it — the planned sibling `../dotSloth-…` was refused)
Progress: P1 done (shell commit `279cc94`, decisions `09501d0`): `shell/init-sloth.sh` caches brew `--prefix`, `gem env gempath` and `python3 site.USER_BASE` under `$XDG_CACHE_HOME/sloth` (fallback `~/.cache/sloth`, `chmod 700`, unwritable dir disables caching) via `sloth::cached`, `sloth::mtime` and `sloth::python_user_base`; entries stamped with the producing binary mtime (GNU `stat -c %Y`, BSD `stat -f %m`); `GEM_HOME` set and its `bin` already on `PATH` skips the gem block; `USER_BASE` computed once and reused; helpers/vars unset at the trailing loader unset line. SPEC Progress log + AC7 evidence row updated; decisions.md relay-seam row closed and the GEM_HOME-gate decision recorded.
Evidence: `docs/fix/341-cache-interpreter-resolution/SPEC.md` · its `## Evidence` rows, never copied here
Gaps: P2 bats battery `tests/shell/init_sloth.bats` (AC1–AC6, AC8) + timing receipt (AC6); P3 full gate + PR with `Closes #341` (merge needs explicit human permission) + review receipt at PR head before Complete; obligations O1–O8 all still `planned` in the SPEC obligations table (no E lines tagged yet)
Checks: `SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/lint && SLOTH_PATH=$PWD DOTFILES_PATH=$PWD/dotfiles_template ./scripts/core/static_analysis` · exit 0 (verified at `09501d0`); `bats --recursive tests/` 203 ok / 0 failures (verified at `09501d0`)
Note: `bats` was absent from the environment; installed 1.14.0 to `~/.local/share/bats-core` + symlink `~/.local/bin/bats` (not in repo). Manual A/B harness lives in `/tmp/sloth341` (scratch, not committed): cold 3 spawns (brew, gem, python3) vs baseline 4, warm 0, cold env dump identical modulo repo path, mtime touch re-resolves one entry, `HOMEBREW_PREFIX` preset skips brew, read-only cache dir falls back live with rc 0.
Review: pending
Blockers: none
