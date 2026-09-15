use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicUsize, Ordering};

use schain::{normalize_lexical, resolve_chain, ResolveError};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn temp_dir(name: &str) -> PathBuf {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "schain-{}-{}-{}",
        process::id(),
        id,
        name
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[cfg(unix)]
fn link(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[cfg(unix)]
#[test]
fn resolves_relative_chain() {
    let dir = temp_dir("relative");
    let file = dir.join("payload.txt");
    fs::write(&file, "data").unwrap();
    link(Path::new("payload.txt"), &dir.join("one"));
    link(Path::new("one"), &dir.join("two"));

    let got = resolve_chain(&dir.join("two")).unwrap();
    assert_eq!(got.final_path, file);
    assert_eq!(got.hops.len(), 2);
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn detects_cycle() {
    let dir = temp_dir("cycle");
    link(Path::new("b"), &dir.join("a"));
    link(Path::new("a"), &dir.join("b"));

    match resolve_chain(&dir.join("a")) {
        Err(ResolveError::Cycle { chain }) => assert!(chain.len() >= 3),
        other => panic!("expected cycle, got {other:?}"),
    }
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn normalizes_dot_segments() {
    let dir = temp_dir("dots");
    let file = dir.join("target");
    fs::write(&file, "data").unwrap();
    link(Path::new("./sub/../target"), &dir.join("link"));

    let got = resolve_chain(&dir.join("link")).unwrap();
    assert_eq!(got.final_path, file);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn lexical_parent_keeps_absolute_root() {
    assert_eq!(
        normalize_lexical(Path::new("/tmp/./a/../b")),
        PathBuf::from("/tmp/b")
    );
}
