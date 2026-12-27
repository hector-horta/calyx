//! Installs `calyx.desktop` and `calyx.svg` into XDG data dirs on Linux
//! so GNOME and KDE resolve MPRIS `DesktopEntry = "calyx"` to our icon.

use std::path::Path;

const DESKTOP_ENTRY: &str = "[Desktop Entry]\nType=Application\nName=Calyx\nComment=Apple Music Terminal Player\nIcon=calyx\nTerminal=true\nCategories=AudioVideo;Audio;Player;\nNoDisplay=true\n";
const ICON_SVG: &[u8] = include_bytes!("../../../docs/logo.svg");

pub struct DesktopInstaller;

impl DesktopInstaller {
    /// Installs the Calyx desktop entry and icon SVG into `data_dir` if missing.
    pub fn install_in_dir(data_dir: &Path) -> std::io::Result<()> {
        let desktop_path = data_dir.join("applications").join("calyx.desktop");
        let icon_path = data_dir
            .join("icons")
            .join("hicolor")
            .join("scalable")
            .join("apps")
            .join("calyx.svg");

        Self::write_if_missing(&desktop_path, DESKTOP_ENTRY.as_bytes())?;
        Self::write_if_missing(&icon_path, ICON_SVG)
    }

    fn write_if_missing(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        if path.exists() {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)
    }

    /// Best-effort registration in `XDG_DATA_HOME` (`~/.local/share`) on Linux.
    #[cfg(target_os = "linux")]
    pub fn register() {
        if let Some(data_dir) = dirs::data_dir()
            && let Err(e) = Self::install_in_dir(&data_dir)
        {
            tracing::debug!(error = %e, "failed to install calyx desktop entry");
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/desktop.rs"]
mod tests;
