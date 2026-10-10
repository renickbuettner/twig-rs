use std::path::Path;
use twig_conformance::load_all;

fn fixtures_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/twig/tests/Fixtures")
}

#[test]
fn all_upstream_fixtures_parse() {
    let all = load_all(&fixtures_dir()).expect("run `git submodule update --init`");
    assert_eq!(all.len(), 488, "Twig v3.31.1 ships 488 .test fixtures");
    assert_eq!(all.iter().filter(|f| f.legacy).count(), 33);
}
