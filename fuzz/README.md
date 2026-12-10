# Fuzzing

Install `cargo-fuzz` once:

```sh
cargo install cargo-fuzz
```

Run a target with nightly Rust:

```sh
cargo +nightly fuzz run lexer
cargo +nightly fuzz run parser
cargo +nightly fuzz run render_sandbox
cargo +nightly fuzz run pcre
```

Each target accepts UTF-8 input and ignores inputs that are not valid UTF-8. `pcre` splits its input at the first NUL byte or newline; the prefix is the pattern and the suffix is the subject.
