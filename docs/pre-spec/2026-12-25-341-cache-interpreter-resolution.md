# Pre-spec — 2026-12-25 — 341-cache-interpreter-resolution

```text
pre-spec@1
checklist:
  unit_kind: fix            # tracked issue #341, no unit folder existed
  risk_tier: standard       # ceremony tier classify --paths shell/init-sloth.sh → standard (restated from runner verdict, not decided here)
  issue_state: open         # forge-read issue 341 → state=open (verify date 2026-12-25)
  claims_verified: true     # all three issue claims confirmed in shell/init-sloth.sh at HEAD 299686a
  acs_source: issue         # ACs induced from issue #341 § Acceptance criteria (ask-don't-infer satisfied — owner answered in the issue body)
  rust_roadmap_check: true  # shell/init-sloth.sh still the live interactive startup path (loader sources it; units 01/02/13 touched only CLI entrypoints)
  open_questions: none      # one-shot evidence
```

## Claim verification (evidence, HEAD 299686a)

| Issue claim | Evidence |
|---|---|
| `brew --prefix` spawn on every start when prefix not preset | `shell/init-sloth.sh:173` `HOMEBREW_PREFIX="${HOMEBREW_PREFIX:-$("$BREW_BIN" --prefix)}"` — runs whenever BREW_BIN resolves to a non-standard location |
| `gem env gempath` spawn every start | `shell/init-sloth.sh:211-212` |
| `python3 site.USER_BASE` executed twice | `shell/init-sloth.sh:239-240` — `command python3 -c …` runs twice per line (4 forks) |

## Alive check (user condition: "only if issue is alive and makes sense due change of roadmap adopting rust")

- `scripts/core/loader:61-64,113-116` still sources `shell/init-sloth.sh` for every interactive shell — the Rust migration (roadmap 01/02/13) replaced CLI entrypoints only; unit 13 SPEC "Feeds"/"Stops being true" keeps the Bash shell surface untouched.
- Verdict: **alive — proceed**.
