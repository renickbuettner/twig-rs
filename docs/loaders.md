# Loaders and environment setup

How an `Environment` finds templates, which options exist and what `auto_reload` costs. For
compiled-in templates see [embedding.md](embedding.md); for the cache see
[template-cache.md](template-cache.md).

## Which loader

| Loader | Source of templates | Use when | Feature |
|---|---|---|---|
| `FilesystemLoader` | Directories on disk, optional `@namespace` | Normal file-based setup, development | core |
| `ArrayLoader` | In-memory name/source pairs | Tests, `template!` pairs | core |
| `ChainLoader` | Several loaders, first match | Combine the above | core |
| `EmbeddedLoader` | Static sorted `(name, source)` table | Templates compiled into the binary | core |
| `TemplateDir` (`templates!`) | Disk in debug, `EmbeddedLoader` in release | One call site, two behaviours | `embed` |
| `TemplateSet` | `#[derive(Template)]` structs | Let other templates include a derived one | `derive` |

```mermaid
flowchart TD
  A["Where do templates live?"] --> B{"on disk at run time?"}
  B -->|yes| C["FilesystemLoader or builder templates_dir"]
  B -->|no| D{"directory compiled in?"}
  D -->|yes| E["templates! or embed_templates!"]
  D -->|no| F["ArrayLoader or EmbeddedLoader table"]
```

Decision details per macro are in [embedding.md](embedding.md#which-one-do-i-use).

## Path arguments

`FilesystemLoader::new`, `set_paths`, `add_path`, `prepend_path` (and the `_unchecked` variants)
accept anything `AsRef<Path>`: `&str`, `String`, `&Path`, `PathBuf`. No more
`dir.to_string_lossy()`. `Cow<str>` is not `AsRef<Path>`; pass the path itself. The root argument of
`new`/`empty` stays `Option<&str>` so `None` keeps inferring; use `rooted` for a `Path`.

```rust
let loader = FilesystemLoader::from_dir("templates")?;              // one directory
let loader = FilesystemLoader::new([dir_path_buf], None)?;           // several, optional root
let loader = FilesystemLoader::rooted(project_dir);                  // relative dirs resolve here
loader.add_path("src/admin/views", "admin")?;                        // @admin/index.twig
```

## Building an environment

Two spellings were considered:

| Spelling | Trade-off | Status |
|---|---|---|
| `Environment::with_dir("templates")?` | Shortest, but every extra option needs another constructor | Not implemented (would be a one-line wrapper) |
| `Environment::builder()....build()?` | Reads as a list of settings; extends to namespaces and options without new constructors | **Implemented**: `EnvironmentBuilder` (`env/builder.rs`) |

```rust
let mut env = Environment::builder()
    .templates_dir("templates")                    // main namespace
    .namespace_dir("admin", "src/admin/views")     // @admin/...
    .root(project_dir)                             // base of relative dirs (default: cwd)
    .auto_reload(cfg!(debug_assertions))
    .relative_template_names(true)
    .debug(false).strict_variables(true)
    .build()?;                                     // Err when a directory is missing
```

`.loader(my_loader)` replaces the directories (combining both is an error); `.options(..)` sets all
options at once.

## Environment options

`EnvironmentOptions` (defaults from `Default`); the builder has a method for `debug`,
`strict_variables`, `autoescape`, `auto_reload`, `relative_template_names`; the others go through
`.options(..)` or `Environment::with_options`.

| Option | Default | Effect | Cost |
|---|---|---|---|
| `debug` | `false` | Enables debug features such as `dump()` | not measured |
| `charset` | `"UTF-8"` | Output charset | not measured |
| `strict_variables` | `false` | Error on undefined variables | not measured |
| `autoescape` | `Strategy("html")` | Automatic escaping mode | not measured |
| `optimizations` | `-1` (all) | Bit set of enabled optimizations | not measured |
| `template_cache_limit` | `None` (unlimited) | Byte budget of the template cache | [template-cache.md](template-cache.md#cost) |
| `relative_template_names` | `false` | Resolve `./x`, `../x` against the requesting template | not measured; see [relative-names.md](relative-names.md) |
| `auto_reload` | `false` | Re-parse a cached template when the loader says it changed, and let the loader look names up again | One `is_fresh` (for `FilesystemLoader` one `stat`) per template per render plus one directory search per name per render; with the option off, one extra bool test |

## Configure first, then share

| Step | Methods | Receiver |
|---|---|---|
| Configure | `set_loader`, `add_global`, `add_filter`, `add_function`, `add_test`, `add_extension` | `&mut self` |
| Render | `render`, `load`, ... | `&self`; `Environment` is `Send + Sync` |

Configure, then wrap it in an `Arc` (or a `OnceLock`) and share it. After that it cannot be configured.

## `auto_reload`

`EnvironmentOptions::auto_reload`, default `false`. With it on, a cache hit calls
`Loader::is_fresh(name, loaded_time)`; when it says `false` the template is parsed again (cache side:
[template-cache.md](template-cache.md#auto_reload-in-the-cache)).

| Aspect | Behaviour |
|---|---|
| Cost | One `is_fresh` per template per render. `Interp` remembers which names it already checked, so a partial included 100 times costs one call. The top-level template is checked once per `render`/`load`. Option off: cache path untouched (one extra bool test) |
| `FilesystemLoader::is_fresh` | Fresh when the name still resolves to the file it was read from and that file's mtime (nanoseconds) and size are the ones seen then, so a same-second rewrite is detected, and so is a file that appeared in a directory searched earlier. For a name it never read it falls back to "not modified before `time`" (PHP's rule) |
| Lookup caches | Cleared when a render starts and when a template is loaded or tested by name (`load`, `load_template`, `template_exists`); see [Lookup caches](#lookup-caches) |
| New file | Found on the next render, also when an earlier render already failed to find it |
| Deleted file | The loader error (`Unable to find template`) is reported on the next render |
| Parent or include changed | Seen when that template is next loaded (each is checked on its own); a child's change is seen directly |
| Custom loaders | The default `Loader::is_fresh` returns `true`; override it to opt in. The trait is otherwise unchanged (default methods only) |
| Conformance | `TWIG_CONFORMANCE_AUTO_RELOAD=1` reruns the suite with it on: 483/483 |

## Lookup caches

`FilesystemLoader` remembers which file a name resolved to and which names it could not find;
`ChainLoader` remembers which names exist. Twig for PHP has the same caches, where they end with
the request. Here they live as long as the loader, which for a server is as long as the process.

| Situation, `auto_reload` off | What the loader answers |
|---|---|
| A template is created after a lookup for it failed | still "not found" |
| A template is deleted after it was found | `exists` stays `true`; reading it fails |
| A file appears in a directory that is searched earlier | the old file keeps winning |
| `add_path`, `prepend_path`, `set_paths`, `ChainLoader::add_loader` | clear the caches themselves |

Ways out, from least to most effort for the host:

| Way | Effect | Cost |
|---|---|---|
| `auto_reload` | The environment calls `Loader::clear_cache` when a render starts and before `load`, `load_template` and `template_exists`. Within one render the caches are used, so a render sees one consistent set of files, as a PHP request does | one directory search per name per render |
| `loader.clear_cache()` | One-off, after templates were deployed, removed or moved. `ChainLoader::clear_cache` also clears the loaders in the chain | none until called |
| `loader.set_lookup_cache(false)` | The loader stops remembering; every lookup searches the directories. On a `ChainLoader` this covers the chain's own memory only, the loaders in it keep their setting | one `stat` per directory searched, per lookup |

Both caches hold at most 4 096 names and start over when full.

```rust
let loader = Arc::new(FilesystemLoader::from_dir("templates")?);
env.set_loader(loader.clone());
// ... later, after new templates were written to disk:
loader.clear_cache();
```

A custom loader with a memory of its own overrides `Loader::clear_cache` (default: does nothing) to
take part in `auto_reload`. The environment's compiled-template cache is separate and described in
[template-cache.md](template-cache.md).

## `context!` and `render`

```rust
use twig_rs::context;
let (title, items) = ("Hi", vec![1, 2, 3]);
let ctx = context! {
    title,                              // shorthand for "title" => title
    items,
    "user" => { "name" => "Ada" },
    ..defaults                          // last: entries of another Array that are not set above
};
env.render("page.twig", &ctx)?;   // or env.render("page.twig", ctx)?
```

| Topic | Rule |
|---|---|
| Value conversion | By-reference trait `ToValue` (full list in [derive.md](derive.md#1-tovalue-and-context)), so a variable is borrowed, not moved |
| Keys | Any expression giving a `&str`/`String` |
| Type with only `Into<Value>` | Needs a `ToValue` impl or `Value::from(x)` at the call site |
| `render` argument | `Environment::render` and `TemplateRef::render` take `impl AsRef<Array>`: `Array`, `&Array` and `Arc<Array>` all work |
| Clippy | `needless_borrows_for_generic_args` now flags `render(name, &Array::new())`; drop the `&` for temporaries |
