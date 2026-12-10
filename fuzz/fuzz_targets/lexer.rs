#![no_main]

use libfuzzer_sys::fuzz_target;
use twig_rs::{Lexer, LexerOptions, Source};

fuzz_target!(|data: &[u8]| {
    if let Ok(source) = std::str::from_utf8(data) {
        let lexer = Lexer::new(LexerOptions::default());
        let _ = lexer.tokenize(&Source::new(source, "fuzz.twig"));
    }
});
