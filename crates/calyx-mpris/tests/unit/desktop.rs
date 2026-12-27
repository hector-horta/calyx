use super::*;

#[test]
fn install_in_dir_creates_desktop_and_icon_without_overwriting() {
    let dir = std::env::temp_dir().join(format!("calyx-mpris-test-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }

    DesktopInstaller::install_in_dir(&dir).unwrap();

    let desktop = dir.join("applications").join("calyx.desktop");
    let icon = dir.join("icons/hicolor/scalable/apps/calyx.svg");
    let contents = std::fs::read_to_string(&desktop).unwrap();
    assert!(contents.contains("Icon=calyx"));
    assert!(contents.contains("Name=Calyx"));
    assert!(!std::fs::read(&icon).unwrap().is_empty());

    std::fs::write(&desktop, "custom").unwrap();
    DesktopInstaller::install_in_dir(&dir).unwrap();
    assert_eq!(std::fs::read_to_string(&desktop).unwrap(), "custom");

    std::fs::remove_dir_all(&dir).unwrap();
}
