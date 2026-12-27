//! Installs `calyx.desktop` and `calyx.svg` into the user's XDG data dir on
//! Linux, so GNOME and KDE resolve MPRIS `DesktopEntry = "calyx"` to our icon.
//! Only an entry calyx wrote (it carries `MARKER`) is ever replaced: one from a
//! package or edited by the user (without the marker) is left alone, icon too.

use std::io::ErrorKind;
use std::path::Path;

/// Marks the entry as calyx's own; remove the line to keep your edits.
const MARKER: &str = "X-Calyx-Managed=true";
const DESKTOP_ENTRY: &str = "[Desktop Entry]\nType=Application\nName=Calyx\nComment=Apple Music Terminal Player\nExec=calyx\nIcon=calyx\nTerminal=true\nCategories=AudioVideo;Audio;Player;\nNoDisplay=true\nX-Calyx-Managed=true\n";
const ICON_SVG: &[u8] = include_bytes!("../../../docs/logo.svg");

pub struct DesktopInstaller;

impl DesktopInstaller {
    /// Installs (or refreshes) the entry and icon under `data_dir`, unless an
    /// entry without `MARKER` is there; returns whether it wrote a file.
    pub fn install_in_dir(data_dir: &Path) -> std::io::Result<bool> {
        let entry = data_dir.join("applications").join("calyx.desktop");
        let icon = data_dir
            .join("icons")
            .join("hicolor")
            .join("scalable")
            .join("apps")
            .join("calyx.svg");

        match std::fs::read_to_string(&entry) {
            Ok(text) if !text.contains(MARKER) => return Ok(false),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }

        let wrote_entry = write_if_different(&entry, DESKTOP_ENTRY.as_bytes())?;
        let wrote_icon = write_if_different(&icon, ICON_SVG)?;
        Ok(wrote_entry || wrote_icon)
    }

    /// Best effort, in `XDG_DATA_HOME` (`~/.local/share`). Skipped when a
    /// package installed `calyx.desktop` system-wide: ours would shadow it.
    #[cfg(target_os = "linux")]
    pub fn register() {
        if has_system_entry() {
            return;
        }
        let Some(data_dir) = dirs::data_dir() else {
            return;
        };
        match Self::install_in_dir(&data_dir) {
            Ok(true) => {
                tracing::info!(dir = %data_dir.display(), "installed calyx.desktop and icon")
            }
            Ok(false) => {}
            Err(e) => tracing::debug!(error = %e, "could not install calyx.desktop"),
        }
    }
}

/// Whether `calyx.desktop` is in one of `XDG_DATA_DIRS` (a packaged install).
#[cfg(target_os = "linux")]
fn has_system_entry() -> bool {
    let dirs = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
    dirs.split(':')
        .any(|d| Path::new(d).join("applications/calyx.desktop").exists())
}

/// Writes `bytes` to `path` (creating its folder) unless it already holds
/// them; returns whether it wrote.
fn write_if_different(path: &Path, bytes: &[u8]) -> std::io::Result<bool> {
    if std::fs::read(path).is_ok_and(|current| current == bytes) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    Ok(true)
}

#[cfg(test)]
#[path = "../tests/unit/desktop.rs"]
mod tests;
