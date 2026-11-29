//! Installs a newer calyx release over the running binary, on every OS.
//!
//! The archive comes from the GitHub release (URL rebuilt from the parsed
//! version), is checked against the `.sha256` file published next to it, and
//! only its `calyx`/`calyx.exe` entry is extracted, as `calyx.new` beside the
//! running binary. Windows cannot overwrite or delete a running exe but can
//! rename it, so the swap is: `calyx.exe` → `calyx.old`, `calyx.new` →
//! `calyx.exe`. The next start deletes the old binary (`remove_old_binary`).
//! The running process keeps its old image; the new version runs on restart.
//!
//! A `calyx.old` that cannot be deleted (a calyx from it is still running)
//! is skipped for `calyx-1.old`, `calyx-2.old`…, and each rename is retried
//! for a moment, since an antivirus may hold a freshly written exe.

use crate::update_check::parse_version;
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

const DOWNLOAD_BASE: &str = "https://github.com/hector-horta/calyx/releases/download";
/// Release archives are ~10 MB; anything far bigger is not ours.
const MAX_DOWNLOAD_BYTES: usize = 64 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(120);
const BIN_NAME: &str = if cfg!(windows) { "calyx.exe" } else { "calyx" };
/// Names tried to set the running binary aside (`calyx.old`, `calyx-1.old`…).
const MAX_ASIDE: usize = 10;
/// Tries of each rename, `RENAME_PAUSE` apart (about 2 s in all).
const RENAME_TRIES: u32 = 10;
const RENAME_PAUSE: Duration = Duration::from_millis(200);
/// Lowercase path pieces of package-manager installs, which update themselves.
const MANAGED_PATHS: [&str; 6] = [
    ".cargo",
    "scoop",
    "winget",
    "cellar",
    "homebrew",
    "/nix/store",
];

/// Release asset for this platform, as named in release.yml.
pub fn asset_name() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Some("calyx-windows-x86_64.zip"),
        ("linux", "x86_64") => Some("calyx-linux-x86_64.tar.gz"),
        ("macos", "aarch64") => Some("calyx-macos-arm64.tar.gz"),
        ("macos", "x86_64") => Some("calyx-macos-x86_64.tar.gz"),
        _ => None,
    }
}

/// Download URL of `asset` in release `tag`, rebuilt from the parsed version.
fn asset_url(tag: &str, asset: &str) -> Option<String> {
    let (major, minor, patch) = parse_version(tag)?;
    Some(format!("{DOWNLOAD_BASE}/v{major}.{minor}.{patch}/{asset}"))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Where the running binary goes aside: `calyx.old` for `n` = 0, then
/// `calyx-1.old`, `calyx-2.old`… (also without `.exe`).
fn aside_path(exe: &Path, n: usize) -> PathBuf {
    if n == 0 {
        return exe.with_extension("old");
    }
    let stem = exe
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    exe.with_file_name(format!("{stem}-{n}.old"))
}

/// Whether `name` is a binary an update set aside for the exe named `stem`.
fn is_aside_name(stem: &str, name: &str) -> bool {
    let Some(rest) = name.strip_prefix(stem).and_then(|r| r.strip_suffix(".old")) else {
        return false;
    };
    rest.is_empty()
        || rest
            .strip_prefix('-')
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// The first aside name that is free once older leftovers are deleted; a
/// locked one (a calyx started from it still runs) is skipped.
fn free_aside_path(exe: &Path) -> Option<PathBuf> {
    (0..MAX_ASIDE).map(|n| aside_path(exe, n)).find(|p| {
        // A missing or locked file are both fine here: `exists` decides.
        std::fs::remove_file(p).ok();
        !p.exists()
    })
}

/// Runs `op` until it succeeds, at most `RENAME_TRIES` times.
fn retry<T>(mut op: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let mut result = op();
    for _ in 1..RENAME_TRIES {
        if result.is_ok() {
            break;
        }
        std::thread::sleep(RENAME_PAUSE);
        result = op();
    }
    result
}

/// Whether `path` is the binary at the archive root (`calyx` or `./calyx`).
fn is_binary_entry(path: &Path) -> bool {
    let mut parts = path.components().filter(|c| *c != Component::CurDir);
    matches!(parts.next(), Some(Component::Normal(name)) if name == BIN_NAME)
        && parts.next().is_none()
}

/// Installed by cargo, scoop, winget, Homebrew or Nix.
fn is_managed(exe: &Path) -> bool {
    let path = exe.to_string_lossy().to_lowercase().replace('\\', "/");
    MANAGED_PATHS.iter().any(|piece| path.contains(piece))
}

/// Deletes every binary earlier updates set aside next to calyx (best
/// effort, at startup; one still in use stays until a later start).
pub fn remove_old_binary() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let (Some(dir), Some(stem)) = (exe.parent(), exe.file_stem()) else {
        return;
    };
    let stem = stem.to_string_lossy();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if is_aside_name(&stem, &entry.file_name().to_string_lossy()) {
            // Best effort: a locked one is retried at the next start.
            std::fs::remove_file(entry.path()).ok();
        }
    }
}

/// Returns the SHA256 checksum of `asset` if found in `sums` (SHA256SUM format).
/// Otherwise returns `None`.
fn expected_sha256(sums: &str, asset: &str) -> Option<String> {
    for line in sums.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        };
        let hash = parts[0];
        let name = parts[1].trim_start_matches('*');
        if name == asset && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// The root `calyx.exe` of a release zip.
fn binary_from_zip(archive: &[u8]) -> Result<Vec<u8>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(archive)).context("not a zip archive")?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        if is_binary_entry(&path) {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            return Ok(bytes);
        }
    }
    bail!("{BIN_NAME} not found in the zip")
}

/// The root `calyx` of a release tar.gz.
fn binary_from_tar_gz(archive: &[u8]) -> Result<Vec<u8>> {
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    for entry in tar.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        if entry.header().entry_type().is_file() && is_binary_entry(&path) {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            return Ok(bytes);
        }
    }
    bail!("{BIN_NAME} not found in the tar.gz")
}

/// Writes `bytes` as `calyx.new`, moves the running binary aside (a free
/// `.old` name) and the new one into its place, retrying each rename for a
/// moment; on failure the running binary is put back.
fn replace_exe(exe: &Path, bytes: &[u8]) -> Result<()> {
    let new = exe.with_extension("new");
    let old = free_aside_path(exe)
        .context("every name to set the running binary aside is in use (calyx still running?)")?;
    std::fs::write(&new, bytes).with_context(|| format!("cannot write {}", new.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755))?;
    }
    if let Err(e) = retry(|| std::fs::rename(exe, &old)) {
        std::fs::remove_file(&new).ok();
        return Err(e).context("cannot move the running binary aside");
    }
    if let Err(e) = retry(|| std::fs::rename(&new, exe)) {
        if let Err(back) = std::fs::rename(&old, exe) {
            tracing::error!(error = %back, old = %old.display(), "cannot put the running binary back");
        }
        std::fs::remove_file(&new).ok();
        return Err(e).context("cannot put the new binary in place");
    }
    Ok(())
}

/// Downloads the content from `url` into a byte vector, respecting timeout and size limits.
async fn download(client: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    let response = client.get(url).send().await?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        bail!(
            "{}",
            crate::error_text::release_not_published(crate::error_text::ui_language())
        );
    }
    let mut response = response.error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() > MAX_DOWNLOAD_BYTES {
            bail!("{url} is larger than expected");
        }
    }
    Ok(bytes)
}

/// Downloads and verifies a new release version, then replaces the current binary if valid.
pub async fn install(tag: &str) -> Result<()> {
    let Some(asset) = asset_name() else {
        bail!("no release build for this platform")
    };
    let Some(url) = asset_url(tag, asset) else {
        bail!("invalid release tag {tag}")
    };
    let exe = std::env::current_exe()?.canonicalize()?;
    if is_managed(&exe) {
        bail!("installed by a package manager; update calyx with it");
    }
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .user_agent(concat!("calyx/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let sums = String::from_utf8(download(&client, &format!("{url}.sha256")).await?)?;
    let Some(expected) = expected_sha256(&sums, asset) else {
        bail!("no checksum published for {asset}")
    };
    let archive = download(&client, &url).await?;
    if sha256_hex(&archive) != expected {
        bail!("checksum mismatch for {asset}");
    }
    let binary = if asset.ends_with(".zip") {
        binary_from_zip(&archive)?
    } else {
        binary_from_tar_gz(&archive)?
    };
    // Renames are retried with pauses: keep them off the async workers.
    tokio::task::spawn_blocking(move || replace_exe(&exe, &binary))
        .await
        .context("the update task stopped")?
}

#[cfg(test)]
#[path = "../tests/unit/self_update.rs"]
mod tests;
