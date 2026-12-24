//! `sloth-lib` — compile-time bundle of dotSloth's `scripts/` + `shell/`
//! trees (include_dir, D2) with extraction and the manifest the release
//! unit consumes. The binary serves bundled scripts when the local tree
//! lacks them (the install boundary — SPEC § Design contract, "Sloth lib").

mod bundle;

pub use bundle::{Bundle, ExtractReport, ManifestRow, bundled_path, extract, sha256_hex};

use include_dir::{Dir, include_dir};

/// The compile-time bundle: `scripts/` + `shell/`, materialized from
/// `OUT_DIR` by `build.rs` (muted walk — regular files only).
static BUNDLE: Dir<'_> = include_dir!("$OUT_DIR/bundle");

/// The build-emitted modes ledger (`path<TAB>octal-mode` per line) so
/// extraction restores exec bits — include_dir embeds content only.
static BUNDLE_MODES_TEXT: &str = include_str!(concat!(env!("OUT_DIR"), "/bundle_modes.txt"));
