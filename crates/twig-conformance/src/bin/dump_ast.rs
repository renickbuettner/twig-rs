//! Prints the AST of a template read from stdin (debugging aid).

use std::io::Read;
use twig_rs::Source;

fn main() {
    let mut s = String::new();
    if std::io::stdin().read_to_string(&mut s).is_err() {
        return;
    }
    let env = twig_conformance::fixture_environment();
    match env.parse(&Source::new(s, "index.twig")) {
        Ok(m) => println!("{}", twig_rs::ast::dump::dump(m.node())),
        Err(e) => println!("ERR {e}"),
    }
}
