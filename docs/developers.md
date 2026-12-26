# Developers

Contributor-facing reference for working on `.Sloth`: the local gate, the CI
workflow, and the release pipeline.

## Local checks

The verification gate is the same pair CI runs on every pull request:

```bash
./scripts/core/lint              # shfmt formatting check
./scripts/core/static_analysis   # shellcheck, warnings and above
```

Run both before every commit. The full test battery runs with
[BATS-core](https://github.com/bats-core/bats-core):

```bash
bats --recursive tests/          # everything
bats tests/ci/release.bats       # one file
```

Workflow files are checked with
[`action-validator`](https://github.com/mpalmer/action-validator) (the `mpalmer`
release binary; the npm package of the same name is unrelated):

```bash
action-validator .github/workflows/ci.yml
action-validator .github/workflows/release.yml
```

Validators resolve `paths:` globs against the working tree, so `VERSION` must
exist on disk (it does, committed at the repo root).

The Rust workspace builds and tests under `rust/`:

```bash
cd rust && cargo build --locked --release && cargo test --locked
```

## Release pipeline

The release pipeline is tag-driven and lives in
[`.github/workflows/release.yml`](../.github/workflows/release.yml); its gate,
packaging and checksum helpers are in
[`scripts/core/release.sh`](../scripts/core/release.sh). Contributors rarely
run it by hand — the maintainer does, on the `v*.*.*` tag push that cuts a
release.

### Version bump → tag convention

One version line (`docs/features/15-ci-binaries/SPEC.md` D1): the root
[`VERSION`](../VERSION) file, `workspace.package.version` in `rust/Cargo.toml`
and the crates pinned to it all move together.

1. Bump `VERSION` (bare semver, no `v`; e.g. `0.2.0`) together with the crate
   versions, in a visible commit on `main`.
2. Push the matching tag with the leading `v`:
   `git tag v0.2.0 && git push origin v0.2.0`.
3. The workflow's `gate` job asserts `v<VERSION>` against the `VERSION` file on
   that commit and **fails closed** before any build. `v0.2.1` against
   `VERSION=0.2.0`, or a bare `0.2.0` tag, stops the run — nothing is built or
   published.

### Release outputs

Every pushed release tag produces one asset per `{linux, darwin, freebsd} ×
{x86_64, aarch64}` combo (the build matrix) plus a single tag-level checksum
list, published as one forge Release:

```text
dot-v<version>-<os>-<arch>.tar.gz     # <os> ∈ linux|darwin|freebsd, <arch> ∈ x86_64|aarch64
sloth-v<version>-<os>-<arch>.tar.gz
checksums.txt                         # sha256 over every asset
```

Each tarball holds one executable at its root (`dot` or `sloth`). The Release
is labelled **Latest** (the forge label for the newest semver release — there
is no forged `latest` tag, so `v*.*.*` listings stay clean), and the movable
`stable` marker — a bare tag force-moved onto the release commit — is the
pointer `SLOTH_UPDATE_VERSION=stable` resolves to. `latest` resolves through
the forge Latest label, and a pinned `vX.Y.Z` resolves to that release.

### Download ergonomics

The `latest` path follows the forge Latest label and keeps working across
releases; the pinned path names the version tag:

```bash
# latest release (the `dot` tarball for this platform), unpacked into `.`
curl -fsSL https://github.com/gtrabanco/dotSloth/releases/latest/download/dot-v0.2.0-linux-x86_64.tar.gz | tar -xz

# a specific version
curl -fsSL https://github.com/gtrabanco/dotSloth/releases/download/v0.2.0/sloth-v0.2.0-darwin-aarch64.tar.gz | tar -xz
```

Substitute the asset name for your platform using the naming pattern above.
An installed `sloth` can replace itself with `sloth self-update`.

### FreeBSD caveat

GitHub-hosted runners have no FreeBSD, so the two `freebsd` legs cross-compile
with `cross` (pinned `0.2.5`) on the ubuntu runner. If a combo cannot be
satisfied at that pin, the release workflow records the gap in its release
summary — the combo is never silently skipped — and the `checksums.txt` of the
release shows which assets actually shipped. (`aarch64-unknown-freebsd`'s cross
image availability is the open assumption, recorded as A2 in
`docs/features/15-ci-binaries/decisions.md`; the first live release run is its
receipt.)
