# Charter — 341-cache-interpreter-resolution

Cut interactive shell startup interpreter spawns in `shell/init-sloth.sh` per
unit doc `docs/fix/341-cache-interpreter-resolution/SPEC.md`: cache brew/gem/
python resolution with binary-mtime staleness, zero warm-path spawns, cold
behavior byte-identical, `GEM_HOME` fast-skip, the double `python3` USER_BASE
spawn removed.

The finish line is that unit doc's **Acceptance criteria** section (AC1–AC8,
frozen at triage in the doc's `ac-hash:` frontmatter line). Scope boundaries are
the doc's **Non-goals** — referenced there, not restated here.
