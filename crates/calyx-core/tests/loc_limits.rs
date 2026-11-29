//! Every source file of the workspace stays at or under 300 lines. Tests
//! live in `tests/unit/`, so they do not count. Over the limit, split the
//! file by responsibility before adding to it.

use std::path::{Path, PathBuf};

/// The limit for any file under a crate's `src/`.
const MAX_LINES: usize = 300;

/// Every `.rs` file under `dir`, recursively.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

#[test]
fn source_files_stay_under_the_line_limit() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();

    for entry in std::fs::read_dir(&crates).expect("read crates/") {
        let src = entry.expect("crate entry").path().join("src");
        if src.is_dir() {
            rust_files(&src, &mut files).expect("read src/");
        }
    }

    assert!(files.len() > 50, "found only {} source files", files.len());

    let too_long: Vec<String> = files
        .iter()
        .filter_map(|f| {
            let lines = std::fs::read_to_string(f)
                .expect("read a source file")
                .lines()
                .count();
            (lines > MAX_LINES).then(|| format!("{} ({lines} lines)", f.display()))
        })
        .collect();

    assert!(
        too_long.is_empty(),
        "over {MAX_LINES} lines, split them: {too_long:#?}"
    );
}
