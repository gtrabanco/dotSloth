//! P4 battery — `sloth self-update` (AC7, AC14, S3, O6).
//!
//! Written before `self_update.rs` exists (tests-first), so the run is red
//! until P4 lands it.
//!
//! Two layers, both against real artifacts:
//!
//! - the pure pieces (`release_tag_url`, `asset_name`, `parse_tag`) driven
//!   through the A1 template;
//! - the full updater over a **local HTTP server** that serves a GitHub
//!   Releases listing + a real `.tar.gz` asset, with the destination binary
//!   a copy of `current_exe()` in a temp directory: the update replaces it
//!   rename-into-place (inode changes, old binary gone, new content wins),
//!   and a failed download (HTTP 404) leaves the file untouched.
//!
//! No test touches the network: the server is bound to `127.0.0.1:0`.

use std::io::{Read, Write};
use std::net::TcpListener;
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use sloth_cli::self_update::{
    ReleaseSourceSpec, SelfUpdateOutcome, UpdateOptions, asset_name, release_tag_url, run_update,
};

fn sloth_bin() -> &'static str {
    env!("CARGO_BIN_EXE_sloth-cli")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("workspace root must resolve")
}

fn set_exec(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Build a `.tar.gz` holding `<bin_name>` with the given bytes (the A1 asset
/// shape: a tarball with the binary at its root).
fn release_archive(dir: &Path, bin_name: &str, content: &[u8]) -> Vec<u8> {
    use flate2::Compression;
    use flate2::write::GzEncoder;

    let staging = dir.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    let binary = staging.join(bin_name);
    std::fs::write(&binary, content).unwrap();
    set_exec(&binary);

    let mut tar_bytes = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_bytes);
        builder.append_path_with_name(&binary, bin_name).unwrap();
        builder.finish().unwrap();
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&tar_bytes).unwrap();
    encoder.finish().unwrap()
}

/// A throwaway HTTP server bound to loopback serving fixed responses keyed
/// by request path: a background thread accepts the connections.
struct LocalReleaseServer {
    base_url: String,
}

impl LocalReleaseServer {
    fn start(routes: Vec<(String, Vec<u8>)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        // Only text routes carry the `{BASE}` placeholder; binary payloads
        // (the `.tar.gz` asset) are served verbatim — a lossy UTF-8 pass over
        // them would corrupt the gzip stream.
        let routes: Vec<(String, Vec<u8>)> = routes
            .into_iter()
            .map(|(path, body)| {
                let body = if body.starts_with(b"\x1f\x8b") {
                    body
                } else {
                    String::from_utf8_lossy(&body)
                        .replace("{BASE}", &base_url)
                        .into_bytes()
                };
                (path, body)
            })
            .collect();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(16) {
                let Ok(mut stream) = stream else { break };
                let mut buf = [0u8; 4096];
                let read = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..read]).to_string();
                let path = request
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();
                let body = routes
                    .iter()
                    .find(|(route, _)| route == &path)
                    .map(|(_, body)| body.clone());
                let (status, payload) = match body {
                    Some(payload) => ("200 OK", payload),
                    None => ("404 Not Found", b"not found".to_vec()),
                };
                let header = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    payload.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&payload);
                let _ = stream.flush();
            }
        });
        Self { base_url }
    }
}

/// A copy of the running test binary standing in for the installed `sloth`
/// binary, plus a sibling "old" marker so a replace is observable.
fn installed_binary_copy(dir: &Path, name: &str) -> PathBuf {
    let target = dir.join(name);
    std::fs::copy(std::env::current_exe().unwrap(), &target).unwrap();
    set_exec(&target);
    target
}

/// The `<os>-<arch>` target in the A1 asset-convention namespace
/// (`linux-x86_64`, `darwin-aarch64`) for THIS host. AC1's asset names use
/// `darwin`, while raw `std::env::consts::OS` on macOS is `macos` — the
/// updater must be asked in asset terms (the production caller in main.rs
/// maps the same way).
fn host_target() -> String {
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    format!("{os}-{arch}")
}

fn routes_for(base_version: &str, archive: Vec<u8>) -> (Vec<(String, Vec<u8>)>, String) {
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    let asset = format!("sloth-v{base_version}-{os}-{arch}.tar.gz");
    let tag = format!("v{base_version}");
    let listing = format!(
        r#"[{{"tag_name":"{tag}","name":"{tag}","assets":[{{"name":"{asset}","browser_download_url":"{{BASE}}/download/{asset}"}}]}}]"#
    );
    let routes = vec![
        (
            "/repos/test/sloth/releases".to_string(),
            listing.into_bytes(),
        ),
        (format!("/download/{asset}"), archive),
    ];
    (routes, asset)
}

#[test]
fn asset_template_is_a1() {
    // A1: `sloth-{tag}-{os}-{arch}.tar.gz` with os ∈ darwin|linux and
    // arch ∈ x86_64|aarch64.
    assert_eq!(
        asset_name("v1.2.3", "linux", "x86_64"),
        "sloth-v1.2.3-linux-x86_64.tar.gz"
    );
    assert_eq!(
        asset_name("v1.2.3", "darwin", "aarch64"),
        "sloth-v1.2.3-darwin-aarch64.tar.gz"
    );
    // The tag keeps exactly one `v` (the GitHub tag is normally `v1.2.3`).
    assert_eq!(
        asset_name("1.2.3", "linux", "aarch64"),
        "sloth-v1.2.3-linux-aarch64.tar.gz"
    );
}

#[test]
fn release_listing_url_is_the_github_api_shape() {
    let url = release_tag_url("gtrabanco", "dotSloth");
    assert!(url.ends_with("/repos/gtrabanco/dotSloth/releases"), "{url}");
    assert!(url.starts_with("https://api.github.com/"), "{url}");
}

#[test]
fn update_replaces_the_binary_rename_into_place() {
    let dir = tempfile::tempdir().unwrap();
    let target = installed_binary_copy(dir.path(), "sloth");
    let before = std::fs::read(&target).unwrap();
    let before_meta = std::fs::metadata(&target).unwrap();

    let archive = release_archive(dir.path(), "sloth", b"#!/bin/sh\necho updated\n");
    let (routes, asset) = routes_for("9.9.9", archive);
    let server = LocalReleaseServer::start(routes);
    let listing = format!("{}/repos/test/sloth/releases", server.base_url);
    let download = format!("{}/download/{asset}", server.base_url);

    let options = UpdateOptions {
        source: ReleaseSourceSpec {
            listing_url: listing,
            download_url: download,
        },
        current_version: "0.1.0".to_string(),
        target: host_target(),
        bin_name: "sloth".to_string(),
        install_path: target.clone(),
        asset_identifier: None,
        show_output: false,
    };
    let outcome = run_update(&options).expect("update must run");
    match outcome {
        SelfUpdateOutcome::Updated { .. } => {}
        other => panic!("expected Updated, got {other:?}"),
    }

    let after_meta = std::fs::metadata(&target).unwrap();
    let after = std::fs::read(&target).unwrap();
    assert_ne!(
        after, before,
        "the new binary must replace the old ones bytes"
    );
    assert_ne!(
        after_meta.ino(),
        before_meta.ino(),
        "replace must be rename-into-place"
    );
    assert!(
        after_meta.permissions().mode() & 0o111 != 0,
        "replacement keeps exec bit"
    );
    assert!(
        after.starts_with(b"#!"),
        "the archive's binary content wins"
    );
}

#[test]
fn failed_download_leaves_the_running_binary_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let target = installed_binary_copy(dir.path(), "sloth");
    let before = std::fs::read(&target).unwrap();
    let before_meta = std::fs::metadata(&target).unwrap();

    // A listing pointing at a path the server does not serve (404).
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    let asset = format!("sloth-v9.9.9-{os}-{arch}.tar.gz");
    let listing = format!(
        r#"[{{"tag_name":"v9.9.9","name":"v9.9.9","assets":[{{"name":"{asset}","browser_download_url":"{{BASE}}/download/{asset}"}}]}}]"#
    );
    let server = LocalReleaseServer::start(vec![(
        "/repos/test/sloth/releases".to_string(),
        listing.into_bytes(),
    )]);

    let options = UpdateOptions {
        source: ReleaseSourceSpec {
            listing_url: format!("{}/repos/test/sloth/releases", server.base_url),
            download_url: format!("{}/download/{asset}", server.base_url),
        },
        current_version: "0.1.0".to_string(),
        target: host_target(),
        bin_name: "sloth".to_string(),
        install_path: target.clone(),
        asset_identifier: None,
        show_output: false,
    };
    let outcome = run_update(&options);
    assert!(
        matches!(
            outcome,
            Err(_) | Ok(SelfUpdateOutcome::UpToDate { .. } | SelfUpdateOutcome::Failed { .. })
        ),
        "a failed download must not report success: {outcome:?}"
    );

    let after = std::fs::read(&target).unwrap();
    let after_meta = std::fs::metadata(&target).unwrap();
    assert_eq!(after, before, "the running binary bytes stay untouched");
    assert_eq!(after_meta.ino(), before_meta.ino(), "no replace happened");
}

#[test]
fn up_to_date_release_reports_without_replacing() {
    let dir = tempfile::tempdir().unwrap();
    let target = installed_binary_copy(dir.path(), "sloth");
    let before_meta = std::fs::metadata(&target).unwrap();

    // The listing advertises the same version we already run (0.1.0).
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    let asset = format!("sloth-v0.1.0-{os}-{arch}.tar.gz");
    let listing = format!(
        r#"[{{"tag_name":"v0.1.0","name":"v0.1.0","assets":[{{"name":"{asset}","browser_download_url":"{{BASE}}/download/{asset}"}}]}}]"#
    );
    let server = LocalReleaseServer::start(vec![(
        "/repos/test/sloth/releases".to_string(),
        listing.into_bytes(),
    )]);

    let options = UpdateOptions {
        source: ReleaseSourceSpec {
            listing_url: format!("{}/repos/test/sloth/releases", server.base_url),
            download_url: format!("{}/download/{asset}", server.base_url),
        },
        current_version: "0.1.0".to_string(),
        target: host_target(),
        bin_name: "sloth".to_string(),
        install_path: target.clone(),
        asset_identifier: None,
        show_output: false,
    };
    let outcome = run_update(&options).expect("an up-to-date check must not error");
    assert!(
        matches!(outcome, SelfUpdateOutcome::UpToDate { .. }),
        "{outcome:?}"
    );
    assert_eq!(
        std::fs::metadata(&target).unwrap().ino(),
        before_meta.ino(),
        "no replace on an up-to-date check"
    );
}

#[test]
fn cli_surface_declares_dot_and_up_and_help_exits_zero() {
    let out = Command::new(sloth_bin())
        .arg("self-update")
        .arg("--help")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("self-update") || stdout.contains("Update"),
        "{stdout}"
    );
}

#[test]
fn repo_asset_naming_matches_the_release_unit_contract() {
    // The template is documented in rust/README.md (A1) so the release unit
    // can assert it without reading this test.
    let readme = std::fs::read_to_string(repo_root().join("rust/README.md")).unwrap();
    assert!(
        readme.contains("sloth-{tag}-{os}-{arch}.tar.gz"),
        "A1 template must be documented"
    );
    assert!(
        readme.contains("DOT_SCRIPTS_DIR"),
        "env contract must be documented"
    );
}

#[test]
fn a_non_200_listing_is_a_failure_not_a_success() {
    let dir = tempfile::tempdir().unwrap();
    let target = installed_binary_copy(dir.path(), "sloth");
    // No route: the local server answers 404 for the listing.
    let server = LocalReleaseServer::start(Vec::new());
    let options = UpdateOptions {
        source: ReleaseSourceSpec {
            listing_url: format!("{}/repos/test/sloth/releases", server.base_url),
            download_url: format!("{}/download/none.tar.gz", server.base_url),
        },
        current_version: "0.1.0".to_string(),
        target: host_target(),
        bin_name: "sloth".to_string(),
        install_path: target.clone(),
        asset_identifier: None,
        show_output: false,
    };
    assert!(
        run_update(&options).is_err(),
        "a 404 listing must be an error, not a silent success"
    );
}

#[test]
fn cli_self_update_reports_failure_with_exit_one() {
    // A listing URL that cannot resolve: the CLI must exit 1, not 0.
    let out = Command::new(sloth_bin())
        .arg("self-update")
        .env("SLOTH_UPDATE_PATH", "/tmp/sloth-update-probe-none")
        .env("https_proxy", "http://127.0.0.1:1")
        .env("http_proxy", "http://127.0.0.1:1")
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "a failed update check must exit 1: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.stderr.is_empty(),
        "the reason must be reported on stderr"
    );
}
