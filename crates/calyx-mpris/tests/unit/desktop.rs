use super::*;
use std::path::PathBuf;

/// A fresh folder of its own: each test removes it at the end.
fn data_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("calyx_desktop_{name}_{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    dir
}

fn entry(dir: &Path) -> PathBuf {
    dir.join("applications").join("calyx.desktop")
}

fn icon(dir: &Path) -> PathBuf {
    dir.join("icons/hicolor/scalable/apps/calyx.svg")
}

#[test]
fn a_fresh_dir_gets_the_entry_and_the_icon_once() {
    let dir = data_dir("fresh");
    assert!(DesktopInstaller::install_in_dir(&dir).unwrap());
    let text = std::fs::read_to_string(entry(&dir)).unwrap();
    assert!(text.contains("Icon=calyx") && text.contains("Exec=calyx") && text.contains(MARKER));
    assert_eq!(std::fs::read(icon(&dir)).unwrap(), ICON_SVG);
    // Nothing changed: nothing is written again.
    assert!(!DesktopInstaller::install_in_dir(&dir).unwrap());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn an_outdated_entry_of_ours_is_refreshed() {
    let dir = data_dir("ours");
    std::fs::create_dir_all(dir.join("applications")).unwrap();
    std::fs::write(
        entry(&dir),
        format!("[Desktop Entry]\nName=Old\n{MARKER}\n"),
    )
    .unwrap();
    assert!(DesktopInstaller::install_in_dir(&dir).unwrap());
    assert_eq!(std::fs::read_to_string(entry(&dir)).unwrap(), DESKTOP_ENTRY);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn an_entry_without_the_marker_is_left_alone() {
    let dir = data_dir("theirs");
    std::fs::create_dir_all(dir.join("applications")).unwrap();
    std::fs::write(entry(&dir), "custom").unwrap();
    assert!(!DesktopInstaller::install_in_dir(&dir).unwrap());
    assert_eq!(std::fs::read_to_string(entry(&dir)).unwrap(), "custom");
    assert!(!icon(&dir).exists());
    std::fs::remove_dir_all(&dir).ok();
}
