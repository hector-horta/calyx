use super::*;

/// A fresh folder of its own: the test removes it at the end.
fn runtime_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("calyx_bus_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_set_address_is_a_session_bus() {
    assert!(has_session_bus(
        Some("unix:path=/run/user/1000/bus".into()),
        None
    ));
}

#[test]
fn without_address_the_runtime_socket_decides() {
    let dir = runtime_dir("socket");
    assert!(!has_session_bus(None, Some(dir.clone())));
    std::fs::write(dir.join("bus"), b"").unwrap();
    assert!(has_session_bus(None, Some(dir.clone())));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn nothing_set_means_no_bus() {
    assert!(!has_session_bus(None, None));
    assert!(!has_session_bus(Some("".into()), None));
}
