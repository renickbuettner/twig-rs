# Slug tables and their oracle

The built-in slugger of `StringExtension` (`src/ext/string/slug.rs`) follows Symfony's
`AsciiSlugger` for Latin, Cyrillic, Greek, Georgian, Armenian, Hebrew and Arabic text. Its tables and its test fixtures are
generated here.

| File | What it is |
| --- | --- |
| `translit.mjs` | Writes `src/ext/string/translit/data.bin` from the inputs below. Stops at any rule syntax it does not handle. |
| `icu/*.txt` | Transliteration rules of ICU 78.1 (`icu4c/source/data/translit`), unchanged. ICU 76.1, which answers the oracle, gives the same results. |
| `symfony.json` | `AbstractUnicodeString::TRANSLIT` of symfony/string 8.2.1. |
| `iconv.tsv` | What glibc 2.41 `iconv` makes of the characters that reach it; written by `cases.mjs --iconv`. |
| `cache/` | Unicode Character Database 16.0.0, and `UnicodeData.txt` of 15.0.0 for the two sets upstream takes from PCRE2; downloaded by `translit.mjs` on first run; not in git. |
| `cases.mjs` | Writes the fixtures `tests/data/slug/*.tsv`: requests and the oracle's answers. |
| `oracle.sh`, `Containerfile`, `oracle.php`, `composer.*` | The oracle: PHP 8.4 with intl and glibc iconv, symfony/string and twig/string-extra. |

| Task | Command | Needs |
| --- | --- | --- |
| Regenerate the tables | `node crates/twig/gen/slug/translit.mjs` | Node.js 24; network once, for the Unicode files |
| Regenerate the fixtures | `node crates/twig/gen/slug/cases.mjs` | podman or docker (`CONTAINER_ENGINE`); network once, to build the image |
| Regenerate `iconv.tsv` | `node crates/twig/gen/slug/cases.mjs --iconv` | the same |
| Wide sweep (every code point, all letter triples, 300 000 random texts) | `node crates/twig/gen/slug/cases.mjs --wide DIR`, then `SLUG_ORACLE_DIR=DIR cargo test --release -p twig-rs --lib the_slugger` | the same; about 115 MB |

Both generators are deterministic: a rerun leaves `data.bin` and the fixtures byte-identical, as
long as the oracle image is the same. The `Containerfile` names the tags `php:8.4-cli` and
`composer:2`, which move; the header of each fixture names the versions that answered.

The wide sweep is where the remaining differences show: code points of scripts without rules
here (Han, Hangul, kana and others). Code points of the seven scripts, Common and Inherited
have none.

A further script whose ICU transliterator is a rule file needs a line in `TRANSFORMS` and
`SCRIPTS` of `translit.mjs`, its locale in `transliterator()` of `slug.rs`, and an entry in
`SCRIPTS` of `cases.mjs`.
