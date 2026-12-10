# Releasing

One version for everything: the workspace version in `Cargo.toml` and the `version` of both
packages in `packages/`. The crates go out through GitHub Actions; the npm packages are
published by hand from a local checkout, because the npm account asks for a one-time code.

| What | Where it goes | How |
| --- | --- | --- |
| `twig-embed`, `twig-rs`, `twig-encoding`, `twig-rs-markdown`, `twig-intl` | crates.io | `release.yml`, started by publishing a GitHub release |
| `twig-wasm`, `twig-react` | npm | `npm publish` locally, in that order |
| documentation site | GitHub Pages | `pages.yml`, on every push to `main` |

## 1. Prepare

1. Set the version: `[workspace.package] version` and the `version = "…"` of the path
   dependencies in `crates/*/Cargo.toml`; `version` in `packages/twig-wasm/package.json` and
   `packages/twig-react/package.json`, and the `twig-wasm` range in the peer dependencies of
   `twig-react`. Then refresh the lock files: `cargo check`, and
   `npm install --package-lock-only --ignore-scripts` in `packages/twig-react` and
   `examples/react-app`.
2. `CHANGELOG.md`: a dated section and a row in the table. One line per change; every breaking
   change gets its own line.
3. Version mentions: `README.md`, `crates/twig/README.md`. The site reads the version from
   `Cargo.toml`.

## 2. Check locally

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p twig-rs --all-features
cargo test -p twig-intl --no-default-features
cargo test --release -p twig-embed-tests
RUSTDOCFLAGS="-D warnings" cargo doc -p twig-embed -p twig-rs -p twig-encoding -p twig-rs-markdown -p twig-intl --no-deps
cargo run -q -p twig-conformance --bin conformance
cargo xtask check-file-size && cargo xtask check-doc-links && cargo xtask site
bash tools/wasm-build.sh default minimal full conformance tzdata
node --test packages/twig-wasm/test/*.test.js
(cd packages/twig-react && npm ci --ignore-scripts && npm test)
cargo xtask wasm-size-check
cargo publish --dry-run -p twig-embed -p twig-rs -p twig-encoding -p twig-rs-markdown -p twig-intl
(cd packages/twig-wasm && npm pack --dry-run)
```

The wasm build needs the `wasm32-unknown-unknown` target, `wasm-bindgen-cli` 0.2.130 and
`wasm-opt` (binaryen).

## 3. Crates

1. Commit, push `main`, then run CI on that commit and wait for it: `gh workflow run ci.yml --ref main`
   (`ci.yml` only runs when started by hand).
2. Publish the release on the tested commit. The tag must be `v` plus the workspace version,
   and `--target` needs the full commit hash:

   ```sh
   gh release create v0.2.0 --target "$(git rev-parse HEAD)" --title v0.2.0 --notes-file notes.md
   ```

   The notes are the version's section of `CHANGELOG.md`.
3. `release.yml` runs the quality gates and publishes the five crates in dependency order. If
   it stops midway, the crates already published stay; a rerun fails at the first of them, so
   publish the rest by hand with `cargo publish -p <crate>`.
4. Confirm: all five crates show the version on crates.io, and the tag exists.

Release Drafter keeps a draft for the next patch version; it is rebuilt on every push and can
be ignored.

## 4. npm

The account requires a one-time code for every publish, so this step needs the owner at the
keyboard. `twig-wasm` first, because `twig-react` depends on it.

```sh
npm login                                   # once per machine, opens the browser
cd packages/twig-wasm  && npm publish --access public --otp=<code>
cd packages/twig-react && npm publish --access public --otp=<code>
```

- `<code>` is the current six digits from the authenticator app; a code lasts about 30 seconds
  and each publish needs a fresh one.
- `npm publish` in `twig-wasm` first rebuilds the wasm files (`prepack`, about a minute). If
  the code runs out meanwhile, build first (`npm run build`) and publish with
  `--ignore-scripts`.
- npm needs up to ten minutes before the package file can be downloaded; until then
  `npm install` answers 404.
- Check in an empty folder: `npm install twig-wasm@<version>` and render a template with each
  of `twig-wasm`, `twig-wasm/full` and `twig-wasm/minimal`; then `twig-react` with `react` and
  `react-dom`.

A published version cannot be replaced, and it can only be removed within 72 hours.

## 5. Afterwards

- The Pages run for the last push is green and the site shows the new version.
- `README.md` links the new release page.
