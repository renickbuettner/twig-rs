//! Directory walk: every `*.twig` file below a root, sorted by its `/`-separated name.

use std::io;
use std::path::{Path, PathBuf};

/// `(name, path)` pairs sorted by byte order, as the binary search in `EmbeddedLoader` requires.
/// Names are relative to `root` with `/` on every platform.
pub fn twig_files(root: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    walk(root, "", &mut out)?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        let name = format!("{prefix}{file_name}");
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            walk(&path, &format!("{name}/"), out)?;
        } else if file_type.is_symlink() && path.is_dir() {
            // Do not follow directory symlinks: they can point back to an ancestor.
            continue;
        } else if path.extension().is_some_and(|e| e == "twig") {
            out.push((name, path));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorted_slash_names_only_twig() {
        let root = std::env::temp_dir().join(format!("twig-embed-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("b")).unwrap();
        std::fs::create_dir_all(root.join("a-x")).unwrap();
        for f in [
            "z.twig",
            "b/one.twig",
            "a-x/two.twig",
            "b/skip.txt",
            "a.twig",
        ] {
            std::fs::write(root.join(f), "x").unwrap();
        }
        let names: Vec<String> = twig_files(&root)
            .unwrap()
            .into_iter()
            .map(|e| e.0)
            .collect();
        // byte order: '-' (0x2d) sorts before '.' (0x2e) and '/' (0x2f)
        assert_eq!(names, ["a-x/two.twig", "a.twig", "b/one.twig", "z.twig"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn skips_symlinked_directory_cycles() {
        let root =
            std::env::temp_dir().join(format!("twig-embed-scan-cycle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("nested")).unwrap();
        std::fs::write(root.join("nested/page.twig"), "x").unwrap();
        std::os::unix::fs::symlink(&root, root.join("nested/back")).unwrap();

        let names: Vec<String> = twig_files(&root)
            .unwrap()
            .into_iter()
            .map(|entry| entry.0)
            .collect();
        assert_eq!(names, ["nested/page.twig"]);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
