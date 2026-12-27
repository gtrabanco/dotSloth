# docparser and dot-cli

Parse docopt-style `##?` usage blocks and match argv against them — the Rust
replacement for the abandoned `docpars`/`docopts` tools that dotSloth's
`docs::parse` shells out to — and the native `dot` CLI that consumes it. First
crates of the `rust/` tooling workspace and the foundation for the `dot`/`up`
CLI migration (units 03/04, issues
[#237](https://github.com/gtrabanco/dotSloth/issues/237),
[#238](https://github.com/gtrabanco/dotSloth/issues/238)), which consume the
`docparser parse` contract below.

## Build and test

Requires a Rust toolchain (edition 2024). All commands run from `rust/`:

```sh
cargo test             # unit + integration tests (parser, matcher, CLI, dot-cli)
cargo build --release  # produces target/release/docparser and dot-cli
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Fixtures in `crates/docparser/tests/fixtures/` are copied verbatim from
repository scripts (`bin/dot`, `bin/up`, `scripts/core/lint`, `scripts/core/loader`,
`scripts/package/add`, `scripts/shell/{bash,zsh}`) and define the supported
grammar: program literals, `<var>` positionals (with `...` repeats), short and
long flags, `|` alternations, `[optional]` / `(required)` groups, and `...`
repetition on positionals and flag groups. Unhandled constructs and degenerate
usage blocks (conflicting program tokens, patterns without a program token)
are rejected with clear errors — never matched as something wrong.

## CLI contract: `docparser parse`

```
docparser parse (--usage-file | -f) <FILE> [--] [ARGS]...
```

`--usage-file`/`-f` is required: the script or text file carrying the `##?`
usage block. Everything else on the command line is passed through verbatim
as `[ARGS]` for the matcher (flag-like tokens included). The CLI reserves only
`--usage-file`/`-f` and `--help`; a literal `-h` inside `[ARGS]` must be given
after `--` so clap does not intercept it (`docparser parse -f f.sh -- -h`).

`[ARGS]` is matched against the block's usage patterns:

- Flags are a global vocabulary (declared in `Options:` or on a usage line);
  they are extracted anywhere in argv. Aliased spellings bind the same option
  (`-v` and `--version` surface both keys).
- A flag declared with `<arg>` (or `<flag> <arg>` adjacent on the usage line)
  consumes the next argv word as its value; repeating a value flag keeps the
  last value.
- Repeated boolean flags bind a count (`-v -v` → `"-v": 2`).
- Alternations fork on word-stream position; the first pattern in source
  order whose positional sequence consumes every positional word wins.
- A valueless flag directly feeding a single positional slot is a rejected
  alternative — no clap-style rescue.

### Output and exit codes

| Outcome | Stream | Exit | Document |
|---|---|---|---|
| Match | stdout | 0 | `{"ok":true,"pattern_index":N,"matched":"pattern N","bindings":{...}}` |
| No match | stderr | 1 | `{"ok":false,"error":"no_match","message":"..."}` |
| Input error | stderr | 2 | `{"ok":false,"error":"io_error"\|"parse_error","message":"..."}` |
| CLI misuse (missing required `--usage-file`, `--usage-file` without a value, unknown top-level flag) | stderr | 2 | clap diagnostics (not JSON) |

`message` carries matcher triage for exit 1: vocabulary words that matched no
pattern yield plain `no usage pattern matched argv`, while a `-`-token outside
the whole vocabulary yields `unknown flag: <token> (no usage pattern matched)`.
Both documents are a single line of JSON.

### Examples

Given `scripts/shell/bash` as the usage file:

```console
$ docparser parse --usage-file scripts/shell/bash test_performance
{"bindings":{},"matched":"pattern 2","ok":true,"pattern_index":2}

$ docparser parse --usage-file scripts/shell/bash --bogusflag
{"error":"no_match","message":"unknown flag: --bogusflag (no usage pattern matched)","ok":false}  # on stderr; exit 1

$ docparser parse -f scripts/shell/bash -v -v
{"bindings":{"--version":2,"-v":2},"matched":"pattern 0","ok":true,"pattern_index":0}
```

Missing usage file / unreadable file → `{"error":"io_error",...}` exit 2; a
file without a usable `##?` block or with a degenerate one →
`{"error":"parse_error",...}` exit 2.

## Library use

The `docparser` crate exposes the same machinery for the consumer crates of
units 02/03:

```rust
use docparser::{match_argv, parse};

let usage = parse(script_text)?;                  // ##? block → Usage
let result = match_argv(&usage.spec, &argv);      // argv → MatchResult | MatchError
```

`parse` (text → `Usage`), `parse_lines` (pre-extracted lines → `Usage`),
`extract_doc_lines` (raw text → `##?` lines), and the model types
(`UsageSpec`, `Element`, `Pattern`, `OptionDef`) are public. Parser failures
(`ParseError::NoUsagePatterns`, `NoProgramToken`, `ProgramMismatch`,
`UnhandledConstruct`) and match failures (`MatchError::NoMatch`,
`UnknownFlag`) are typed, never silent wrong matches.

# dot-cli

The `dot` command as a native CLI — the Rust port of `bin/dot` (unit 02,
issue #237). Binary target `dot-cli`, library target `dot_cli`: the crate's
library exports the resolution API unit 03 consumes
(`resolve_sloth_path`, `Resolution`) and the built-in machinery
(`builtins`).

## CLI contract: `dot-cli`

Byte-for-byte parity with the Bash `bin/dot` built-ins. The argv shape is
classified before anything else runs:

| Invocation | Behavior | Exit |
|---|---|---|
| `<bin> -h` / `--help` | Render the install's `bin/dot` `##?` block through the `docparser` library — the same text `docs::parse_docopt` prints, with `$0` → script name and `\$`/`` \` `` un-escaped. Green backtick highlighting on a TTY, plain text off-TTY. Never shells to `docopts`. | 0 |
| `<bin> -v` / `--version` | `.Sloth <version>` — `git -C $SLOTH_PATH describe --tags --abbrev=0` (or `brew list gtrabanco/tools/dot --versions` when `HOMEBREW_SLOTH=true`). No tag → empty version, still exit 0. | 0 |
| `<bin> -l` / `--latest` | `.Sloth v<latest>` — `git -C $SLOTH_PATH ls-remote --tags --refs <url> v*.*.*`, highest tag in version order (`sort -V` semantics). Unreachable remote → empty version, exit 0. | 0 |
| `<bin> --prefix` | Print `$SLOTH_PATH` (resolved). | 0 |
| `<bin> shellenv` | Exec `${SLOTH_PATH}/bin/dot core loader shellenv` (argv preserved). | child's |
| `<bin> self-update` / `update` | Exec `${SLOTH_PATH}/bin/dot core update`. | child's |
| `<bin> async-update` | Exec `${SLOTH_PATH}/bin/dot core update --async`. | child's |
| `<bin> <context> <script> [<args>...]` | P3 dispatch (`doesn't exist` + exit 1 when missing). | — |
| `<bin>` / `<bin> <context>` | P3 picker. | — |
| `<bin> completions --shell <preset>` | clap-generated completion script on stdout (`bash`, `zsh`, `fish`, `powershell`, `elvish`). | 0 |

The `only` gate: `self-update`/`update`/`async-update`/`--prefix` are built-ins
only as the whole argv (`args::total_is 1` in Bash); with a second token the
argv falls through to dispatch. `shellenv` delegates on the first argument
regardless of the count.

Install-root resolution mirrors the Bash preamble (`resolve_sloth_path`): a
valid `$SLOTH_PATH` dir wins, then `$DOTLY_PATH`; with neither, the root is
derived by walking up to the nearest directory owning `bin/dot`, `scripts/core`
or `scripts`. No derivable root → `Could not find the .Sloth source code.`
(`output::error` shape: ` > <red>…<reset>`), exit 1.

## Completions

`dot completions --shell <preset>` emits a completion script generated by
`clap_complete` from the `dot` command definition (S3): `bash`, `zsh`, `fish`,
`powershell`, `elvish`. The script completes the `dot` names (`completions`,
`self-update`, `update`, `async-update`, `shellenv`, and the flags `-h/-v/-l`,
`--prefix`). A missing `--shell` or an unknown preset is clap misuse — exit 2,
no stdout.

The shipped `shell/{bash,zsh}/completions/_dot` scripts stay in place (D5):
they complete *contexts and scripts* from the Bash core, which the generated
script does not. A user who wants the native script installs it by hand
(`dot completions --shell bash > ~/.local/share/bash-completion/completions/dot`).

## `bin/dot` shim (A3)

`bin/dot` is a thin Bash exec shim with a three-level binary lookup, then the
legacy inline body as the fallback:

1. `$SLOTH_PATH/rust/target/release/dot-cli` when it is executable;
2. `dot-cli` on `PATH` (`command -v`);
3. the legacy inline Bash path (`bin/dot`'s original body) — unchanged, so a
   checkout with no built binary behaves exactly as before (AC5).

The chosen binary is `exec`'d with the original argv and the current
environment; the shim adds no env var and does not change the exit code.
`DOT_DOT_CLI_LEGACY=true` forces the legacy path (escape hatch).

## Library use

```rust
use dot_cli::builtins::{self, Builtin, Env, Operator, ProcessOperator};
use dot_cli::resolve_sloth_path;

let resolution = resolve_sloth_path(None, None, None, &cwd)?; // Option<Resolution>
let kind = builtins::classify(&argv);                         // Builtin
let help = builtins::render_help(&bin_dot_text, "dot", false); // Option<String>
```

`builtins::classify` maps argv to `Help | Version | Latest | Prefix | Shellenv
| SelfUpdate { only } | AsyncUpdate | Dispatch | Picker`; the pure helpers
(`current_version`, `latest_version`, `render_help`) take their subprocess
boundary through the [`Operator`] trait so unit tests never need git, brew or
a TTY. `builtins::run` executes a built-in against an explicit [`Env`] and
returns an `Outcome` whose `exec` field carries a delegated command for the
caller to spawn.

Delegation boundaries (D2): deep update semantics (`sloth_update.sh`),
`core loader shellenv`, and P3's target-script execution stay Bash-owned —
the Rust crate never re-implements them.

# sloth-cli

`sloth` — the single self-contained binary (unit 13, issue
[#342](https://github.com/gtrabanco/dotSloth/issues/342)). Binary target
`sloth-cli`, library target `sloth_cli`. One executable fronts the whole
surface:

| Invocation | Behavior |
|---|---|
| `sloth dot <args…>` | `bin/dot` side-pass. With `DOT_SCRIPTS_DIR` set and carrying `<context>/<script>`, the override is searched first (D3) and the script runs through `dot_cli::dispatch`'s decision rules; otherwise the install's own `bin/dot` runs with argv untouched (A3). |
| `sloth up <args…>` | `bin/up` engine through the sloth interpreter (`bin/sloth bin/up <args…>`, D6). `DOT_UP_EXTENSIONS` filters the manager list binary-side (D4) — see below. `--split` rides the same argv pass-through. |
| `sloth sloth <script> [args…]` | The script runner (D7): no args → exit 0; `-h`/`--help` renders the script's `##?` block through `docparser` (never `docopts`); `-v`/`--version` the `docs::parse_version` branches byte-identically — the `sort -Vr`-highest `SCRIPT_VERSION` as `<basename> <version>`, else the raw `#?` header lines (one per line, no prefix), else `<basename> v0.0.0`; a non-executable script delegates to `bin/dot` argv-equal; an executable script delegates to `bin/sloth` with `DOT_SLOTH_LEGACY=true` so its legacy docs::parse-gated source path runs byte-identically. |
| `sloth open <args…>` | Native launcher (INV-011): PATH `open` minus self → WSL `cmd.exe` / `xdg-open` / `gnome-open` / `cygstart` → exit 4 on linux, exit 1 on an unknown OS. |
| `sloth pbcopy` / `sloth pbpaste` | Native clipboard (INV-011): `xclip` (`-o` for paste) → platform `pbcopy`/`pbpaste` → `Unsupported feature` on stdout, exit 0. |
| `sloth self-update` | Native updater (S3): GitHub Releases, asset template A1, rename-into-place replace; a failed download leaves the binary untouched. |
| `sloth --help` / `sloth <sub> --help` | clap help, exit 0; unknown subcommand/flag is a clap error, exit 2. |

## Env-var contract (D3/D4)

The two owner-named variables are the binary's whole env-config surface —
no config file is read.

- **`DOT_SCRIPTS_DIR`** — *first-searched* scripts directory (D3). When set
  to an existing directory it is tried before today's chain
  (`SLOTH_PATH` → `DOTFILES_PATH` → `DOTLY_PATH`, INV-013); `<context>/<script>`
  and context listings see it first, then fall through. Unset, or set to a
  missing path, resolution is byte-identical to today's behavior.
- **`DOT_UP_EXTENSIONS`** — comma/whitespace-separated package-manager filter
  for `sloth up` (D4). Each entry is expanded against `scripts/package/*` in
  the resolved roots (override → sloth root → dotfiles tree; the bundled tree
  counts); matched entries are passed to `bin/up` as its
  `<package_managers>…` argv, unmatched ones warn on stderr
  (`warning: no package target matches '<entry>'`). Unset = `bin/up` with no
  extra argv. The variable is exported as given to the child.

## Self-update contract (S3, A1)

`sloth self-update` uses the `self_update` crate's GitHub backend against
`gtrabanco/dotSloth` releases. The asset name template is:

```
sloth-{tag}-{os}-{arch}.tar.gz
```

`os` ∈ `darwin`, `arch` ∈ `aarch64` (macos arm only — the supported target),
`tag` carries exactly one leading `v` (`sloth-v1.2.3-darwin-aarch64.tar.gz`).
The release unit publishes assets with this name; the updater replaces the
running binary rename-into-place, so a failed check or download leaves the
binary untouched.
`SLOTH_UPDATE_PATH` overrides the replaced path for side-by-side installs.
The `SLOTH_UPDATE`-tag flow of `sloth_update.sh` is untouched — this updater
replaces only the binary's own update path.

## `bin/sloth`, `bin/open`, `bin/pbcopy`, `bin/pbpaste` shims (D5)

The four entrypoints are unit-02-pattern shims: binary-first lookup
(`$SLOTH_PATH/rust/target/release/sloth-cli` when executable → `sloth-cli` on
`PATH` → the pre-existing Bash body), and each keeps its original body as the
fallback, so a binary-less install behaves exactly as before. Escape hatches:
`DOT_SLOTH_LEGACY=true`, `DOT_OPEN_LEGACY=true`, `DOT_PBCOPY_LEGACY=true`,
`DOT_PBPASTE_LEGACY=true`. `bin/dot` and `bin/up` are untouched.

# sloth-lib

`sloth-lib` embeds dotSloth's `scripts/` + `shell/` trees at compile time
(`include_dir`, D2) with extraction and the build manifest the release unit
consumes.

- `extract(root)` writes the tree under `root`; it is idempotent (identical
  files are skipped) and restores the exec bits from the build's modes ledger
  (`path<TAB>octal-mode`).
- The build emits a manifest (file count + sha256 per file) into the binary;
  the bundle tests compare it against the embedded content and the repo's
  regular files.
- Bundled-tree lookup order for dispatch: the extracted local install tree
  first, the embedded tree when the local tree lacks the entry.

```rust
use sloth_lib::{extract, ManifestRow};

let report = extract(&install_root)?; // ExtractReport { written, skipped_identical }
```

## Library use (sloth-cli)

```rust
use sloth_cli::env_config::{resolve_scripts_dir, up_extensions};
use sloth_cli::self_update::{asset_name, run_update, UpdateOptions};
```

`env_config` carries the D3 resolution and the D4 parser; `passthrough` builds
the `dot`/`up` argv and the `DOT_UP_EXTENSIONS` filter (`up_filter`,
`unmatched_warning`, `up_argv`, `dot_argv`); `runner` decides the `sloth sloth`
outcome for an argv (`RunnerOutcome`); `launcher`/`clipboard` are pure
decision units (`plan()` → `Run`/`Unsupported`/`Fail`); `self_update` carries
the A1 helpers (`asset_name`, `release_tag_url`, `asset_download_url`) and
`run_update` over an `UpdateOptions` (the release source is injected, so tests
drive a loopback server and never the network).

Delegation boundaries: `bin/dot` stays the dispatch entry point, `bin/up` the
update engine, and the executable-script source path stays `bin/sloth`'s
legacy body (D6/D7). The crates never re-implement library logic they delegate
to Bash.
