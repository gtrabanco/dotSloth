//! `sloth self-update` — the native updater (P4, S3, AC7, O6).
//!
//! Day-1 self-update over GitHub Releases (INV-016) via the `self_update`
//! crate: the release listing comes from the repository's releases API, the
//! asset name follows the A1 template (`sloth-{tag}-{os}-{arch}.tar.gz`), and
//! the replacement is rename-into-place so the running binary is only ever
//! touched by a successful download (a failed download leaves it untouched).
//!
//! The install path is the `sloth-cli` binary itself (the process's
//! `current_exe`), because the binary IS the `sloth` surface this unit
//! ships; `SLOTH_UPDATE_PATH` overrides it for a side-by-side install.
//!
//! Everything the network touches is injected through [`UpdateOptions`] —
//! [`release_tag_url`] + [`asset_name`] build the A1 URLs the options carry —
//! so the battery drives a loopback HTTP server and never needs the network.

use std::path::PathBuf;

use self_update::Release;
use self_update::backends::custom::Update as CustomUpdate;

use self_update::ReleaseSource;

/// The GitHub releases listing URL for the repository whose releases the
/// binary consumes (A1).
pub fn release_tag_url(owner: &str, repo: &str) -> String {
    format!("https://api.github.com/repos/{owner}/{repo}/releases")
}

/// The A1 release-asset name: `sloth-{tag}-{os}-{arch}.tar.gz`.
///
/// `tag` may arrive with or without the leading `v`; the asset carries
/// exactly one `v` so the template is stable for the release unit.
pub fn asset_name(tag: &str, os: &str, arch: &str) -> String {
    let bare = tag.strip_prefix('v').unwrap_or(tag);
    format!("sloth-v{bare}-{os}-{arch}.tar.gz")
}

/// The GitHub tag to asset URL for one release (A1's `{repo}/releases/
/// download/{tag}/…` shape).
pub fn asset_download_url(owner: &str, repo: &str, tag: &str, os: &str, arch: &str) -> String {
    format!(
        "https://github.com/{owner}/{repo}/releases/download/{tag}/{}",
        asset_name(tag, os, arch)
    )
}

/// Run one update check against `options`' release source.
///
/// The listing is fetched with the `self_update` crate's HTTP client (TLS
/// included) and the asset is downloaded and installed by the crate's own
/// extract + replace path (rename-into-place), so a failed download fails
/// before the install path is touched.
pub fn run_update(options: &UpdateOptions) -> self_update::Result<SelfUpdateOutcome> {
    let source = ListingSource {
        listing_url: options.source.listing_url.clone(),
        download_base: options.source.download_url.clone(),
        client: std::sync::Arc::new(self_update::http_client::ReqwestClient::default()),
    };

    let mut builder = CustomUpdate::configure();
    builder
        .source(source)
        .bin_name(&options.bin_name)
        .bin_path_in_archive(&options.bin_name)
        .current_version(&options.current_version)
        .target(&options.target)
        .bin_install_path(&options.install_path)
        .show_output(options.show_output)
        .show_download_progress(false)
        .no_confirm(true)
        .unattended();
    if let Some(identifier) = options.asset_identifier.as_deref() {
        builder.asset_identifier(identifier);
    }

    let status = builder.build()?.update()?;
    Ok(match status {
        self_update::VersionStatus::Updated(version) => SelfUpdateOutcome::Updated { version },
        self_update::VersionStatus::UpToDate(version) => SelfUpdateOutcome::UpToDate { version },
        other => SelfUpdateOutcome::UpToDate {
            version: other.version().to_string(),
        },
    })
}

/// The release listing source the updater reads: one listing URL plus the
/// download base the listing's assets are resolved against.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReleaseSourceSpec {
    pub listing_url: String,
    pub download_url: String,
}

/// One `sloth self-update` invocation's inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateOptions {
    pub source: ReleaseSourceSpec,
    pub current_version: String,
    /// `<os>-<arch>` target (`linux-x86_64`, `darwin-aarch64`).
    pub target: String,
    pub bin_name: String,
    /// The path that gets replaced (the running `sloth-cli` binary).
    pub install_path: PathBuf,
    /// Optional substring used to pick the asset out of a release listing.
    pub asset_identifier: Option<String>,
    pub show_output: bool,
}

/// The updater's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelfUpdateOutcome {
    Updated { version: String },
    UpToDate { version: String },
    Failed { message: String },
}

impl SelfUpdateOutcome {
    /// The exit code the CLI reports for this verdict.
    pub fn exit_code(&self) -> u8 {
        match self {
            SelfUpdateOutcome::Updated { .. } | SelfUpdateOutcome::UpToDate { .. } => 0,
            SelfUpdateOutcome::Failed { .. } => 1,
        }
    }
}

/// download base the listing's assets are resolved against.
///
/// The listing is fetched with the `self_update` crate's own HTTP client
/// (`ReqwestClient`, TLS included), so https listings work exactly like the
/// crate's built-in backends; each release's assets name their
/// `browser_download_url`, with `download_base` as the fallback when a listing
/// carries a bare asset name.
#[derive(Clone)]
struct ListingSource {
    listing_url: String,
    download_base: String,
    client: std::sync::Arc<dyn self_update::http_client::HttpClient>,
}

impl ListingSource {
    fn fetch(&self) -> self_update::Result<Vec<Release>> {
        // The GitHub API rejects requests without a product user agent (403);
        // the crate's default `self-update/<version>` is not accepted there.
        let mut headers = self_update::http_client::HeaderMap::new();
        headers.insert(
            self_update::http_client::header::USER_AGENT,
            self_update::http_client::header::HeaderValue::from_static(concat!(
                "sloth-cli/",
                env!("CARGO_PKG_VERSION")
            )),
        );
        let response = self.client.get(&self.listing_url, &headers, None)?;
        let mut body = String::new();
        {
            use std::io::Read;
            response.body().read_to_string(&mut body).map_err(|err| {
                self_update::Error::invalid_response(format!("self-update listing: {err}"))
            })?;
        }
        parse_releases(&body, &self.download_base)
    }
}

impl ReleaseSource for ListingSource {
    fn get_releases(&self) -> self_update::Result<Vec<Release>> {
        self.fetch()
    }
}

fn io_error(message: String) -> self_update::Error {
    self_update::Error::invalid_response(format!("self-update listing: {message}"))
}

/// Parse the JSON release listing into [`Release`] rows.
///
/// The listing is a JSON array; the crate's `serde_json` dependency is not
/// re-exported, so this parses the flat shape the releases API returns (each
/// object carries `tag_name`, `name`, and an `assets` array of `{name,
/// browser_download_url}`). Unknown members are skipped, nested objects are
/// handled by bracket depth.
fn parse_releases(body: &str, download_base: &str) -> self_update::Result<Vec<Release>> {
    let mut releases = Vec::new();
    for object in top_level_objects(body) {
        let Some(tag) = json_string(&object, "tag_name") else {
            continue;
        };
        let version = tag.strip_prefix('v').unwrap_or(&tag).to_string();
        let name = json_string(&object, "name").unwrap_or_else(|| version.clone());
        let mut release = Release::builder();
        release.version(&version).name(&name);
        for asset in asset_objects(&object) {
            let Some(asset_name) = json_string(&asset, "name") else {
                continue;
            };
            let url = json_string(&asset, "browser_download_url")
                .unwrap_or_else(|| format!("{download_base}/download/{asset_name}"));
            release.asset(self_update::ReleaseAsset::new(asset_name, url));
        }
        releases.push(
            release
                .build()
                .map_err(|err| io_error(format!("release row: {err}")))?,
        );
    }
    Ok(releases)
}

/// The `{…}` substrings at the top level of a JSON array.
fn top_level_objects(body: &str) -> Vec<String> {
    let mut objects = Vec::new();
    let mut depth = 0usize;
    let mut start: Option<usize> = None;
    for (index, ch) in body.char_indices() {
        match ch {
            '{' => {
                if depth == 0 {
                    start = Some(index);
                }
                depth += 1;
            }
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some(begin) = start.take()
                {
                    objects.push(body[begin..=index].to_string());
                }
            }
            _ => {}
        }
    }
    objects
}

/// The `{…}` objects inside a release's `"assets":[…]` member.
fn asset_objects(object: &str) -> Vec<String> {
    let Some(index) = object.find("\"assets\"") else {
        return Vec::new();
    };
    let rest = &object[index..];
    let Some(open) = rest.find('[') else {
        return Vec::new();
    };
    let mut depth = 0usize;
    let mut start: Option<usize> = None;
    let mut assets = Vec::new();
    for (offset, ch) in rest[open..].char_indices() {
        match ch {
            '{' => {
                if depth == 0 {
                    start = Some(offset);
                }
                depth += 1;
            }
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some(begin) = start.take()
                {
                    assets.push(rest[open + begin..open + offset + 1].to_string());
                }
            }
            _ => {}
        }
    }
    assets
}

/// The string value of a top-level `"key"` member (flat JSON member scan).
fn json_string(object: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let index = object.find(&needle)?;
    let rest = &object[index + needle.len()..];
    let rest = rest.trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut value = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(value),
            '\\' => {
                if let Some(escaped) = chars.next() {
                    value.push(escaped);
                }
            }
            other => value.push(other),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_release_listing_into_releases() {
        let body = r#"[{"tag_name":"v1.2.3","name":"1.2.3","assets":[{"name":"sloth-v1.2.3-linux-x86_64.tar.gz","browser_download_url":"https://example.test/a.tar.gz"}]}]"#;
        let releases = parse_releases(body, "https://example.test").unwrap();
        assert_eq!(releases.len(), 1);
        assert_eq!(releases[0].version(), "1.2.3");
        assert_eq!(
            releases[0].assets()[0].name(),
            "sloth-v1.2.3-linux-x86_64.tar.gz"
        );
        assert_eq!(
            releases[0].assets()[0].download_url(),
            "https://example.test/a.tar.gz"
        );
    }

    #[test]
    fn a_missing_asset_url_falls_back_to_the_download_base() {
        let body =
            r#"[{"tag_name":"v2.0.0","assets":[{"name":"sloth-v2.0.0-darwin-aarch64.tar.gz"}]}]"#;
        let releases = parse_releases(body, "https://example.test").unwrap();
        assert_eq!(
            releases[0].assets()[0].download_url(),
            "https://example.test/download/sloth-v2.0.0-darwin-aarch64.tar.gz"
        );
    }
}
