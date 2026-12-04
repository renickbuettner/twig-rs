//! `FilesystemLoader` accepts `&str`, `String`, `&Path` and `PathBuf`.

use std::fs;
use std::path::{Path, PathBuf};
use twig_rs::loader::{FilesystemLoader, Loader};

fn dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("twig-paths-{tag}-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("a.twig"), "x").expect("w");
    dir
}

#[test]
fn path_like_arguments() {
    let d = dir("like");
    let s: &str = d.to_str().expect("utf8");
    assert!(
        FilesystemLoader::new([s], None)
            .expect("str")
            .exists("a.twig")
    );
    assert!(
        FilesystemLoader::new([s.to_owned()], None)
            .expect("String")
            .exists("a.twig")
    );
    assert!(
        FilesystemLoader::new([d.as_path()], None)
            .expect("&Path")
            .exists("a.twig")
    );
    assert!(
        FilesystemLoader::new([d.clone()], None)
            .expect("PathBuf")
            .exists("a.twig")
    );
    assert!(
        FilesystemLoader::new(Vec::<&Path>::new(), None)
            .expect("empty")
            .paths("__main__")
            .is_empty()
    );
    assert!(
        FilesystemLoader::from_dir(&d)
            .expect("from_dir")
            .exists("a.twig")
    );
    let l = FilesystemLoader::rooted(&d);
    l.add_path(".", "ns").expect("relative to root");
    l.prepend_path(d.as_path(), "ns").expect("prepend");
    assert!(
        l.exists("@ns/a.twig"),
        "{:?}",
        l.source("@ns/a.twig").err().map(|e| e.to_string())
    );
    assert!(FilesystemLoader::from_dir("/no/such/dir").is_err());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn is_fresh_uses_mtime_and_size() {
    let d = dir("fresh");
    let l = FilesystemLoader::from_dir(&d).expect("dir");
    let now = i64::MAX;
    // never read through the loader: judged by mtime against the given time
    assert_eq!(l.is_fresh("a.twig", now).ok(), Some(true));
    assert_eq!(l.is_fresh("a.twig", 0).ok(), Some(false));
    l.source("a.twig").expect("read");
    assert_eq!(
        l.is_fresh("a.twig", 0).ok(),
        Some(true),
        "unchanged since it was read"
    );
    fs::write(d.join("a.twig"), "longer").expect("w");
    assert_eq!(l.is_fresh("a.twig", now).ok(), Some(false), "size changed");
    assert!(l.is_fresh("missing.twig", 0).is_err());
    let _ = fs::remove_dir_all(&d);
}
