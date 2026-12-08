use std::fs;
use std::path::Path;
use std::process;

use schain::{display_chain, resolve_chain, ResolveError};

#[cfg(unix)]
#[test]
fn cycle_message_lists_links() {
    let dir = std::env::temp_dir().join(format!("schain-report-{}", process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    std::os::unix::fs::symlink(Path::new("b"), dir.join("a")).unwrap();
    std::os::unix::fs::symlink(Path::new("a"), dir.join("b")).unwrap();

    match resolve_chain(&dir.join("a")) {
        Err(ResolveError::Cycle { chain }) => {
            let rendered = display_chain(&chain);
            assert!(rendered.contains("a"));
            assert!(rendered.contains("b"));
            assert!(rendered.contains(" -> "));
        }
        other => panic!("expected cycle, got {other:?}"),
    }
    fs::remove_dir_all(dir).unwrap();
}
