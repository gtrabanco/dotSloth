# docparser

Parse docopt-style `##?` usage blocks and match argv against them — the Rust
replacement for the abandoned `docpars`/`docopts` tools that dotSloth's
`docs::parse` shells out to. First crate of the `rust/` tooling workspace and
the parsing foundation for the `dot`/`up` CLI migration (units 02/03, issues
[#237](https://github.com/gtrabanco/dotSloth/issues/237),
[#238](https://github.com/gtrabanco/dotSloth/issues/238)), which consume the
`docparser parse` contract below.

## Build and test

Requires a Rust toolchain (edition 2024). All commands run from `rust/`:

```sh
cargo test             # unit + integration tests (parser, matcher, CLI)
cargo build --release  # produces target/release/docparser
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
