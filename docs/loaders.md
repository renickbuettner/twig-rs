# Loaders and environment setup

## Path arguments

`FilesystemLoader::new`, `set_paths`, `add_path`, `prepend_path` (and the `_unchecked` variants)
accept anything `AsRef<Path>`: `&str`, `String`, `&Path`, `PathBuf`. No more
`dir.to_string_lossy()`. (`Cow<str>` is not `AsRef<Path>`; pass the path itself.)

```rust
let loader = FilesystemLoader::from_dir("templates")?;              // one directory
let loader = FilesystemLoader::new([dir_path_buf], None)?;           // several, optional root
let loader = FilesystemLoader::rooted(project_dir);                  // relative dirs resolve here
loader.add_path("src/admin/views", "admin")?;                        // @admin/index.twig
```

The root argument of `new`/`empty` stays `Option<&str>` so `None` keeps inferring; use `rooted`
for a `Path`.

## Two spellings for "an environment for this directory"

1. `Environment::with_dir("templates")?`: shortest, but every extra option needs another
   constructor.
2. `Environment::builder().templates_dir("templates").auto_reload(true).build()?`: reads as a
   list of settings, extends to namespaces and options without new constructors.

Implemented: **2**, `EnvironmentBuilder` (`env/builder.rs`).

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

`.loader(my_loader)` replaces the directories (combining both is an error); `.options(..)`
sets all options at once. `Environment::with_dir` would be a one-line wrapper if wanted.

## Configure first, then share

`set_loader`, `add_global`, `add_filter`, `add_function`, `add_test`, `add_extension` take
`&mut self`. Rendering takes `&self` and `Environment` is `Send + Sync`: configure it, then wrap
it in an `Arc` (or a `OnceLock`) and share it. After that it cannot be configured.

## `auto_reload`

`EnvironmentOptions::auto_reload` (default `false`). With it on, a cache hit calls
`Loader::is_fresh(name, loaded_time)`; when it says `false` the template is parsed again.

* Cost: one `is_fresh` (for `FilesystemLoader` one `stat`) per template per render: `Interp`
  remembers which names it already checked, so a partial included 100 times costs one call.
  The top-level template is checked once per `render`/`load`. With the option off the cache path
  is untouched (one extra bool test).
* `FilesystemLoader::is_fresh` compares mtime (nanoseconds) and size with the values seen when it
  last read the file, so a same-second rewrite is detected. For a file it never read it falls back
  to "not modified before `time`" (PHP's rule).
* A deleted file reports the loader error on the next render. A child's change is seen; a change
  in a parent or include is seen when that template is next loaded (each is checked on its own).
* The default `Loader::is_fresh` returns `true`, so custom loaders opt in by overriding it. The
  trait is unchanged otherwise (default methods only).
* `TWIG_CONFORMANCE_AUTO_RELOAD=1` reruns the conformance suite with it on (483/483).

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

Values go through the by-reference trait `ToValue` (`&str`, `String`, all integer and float types,
`bool`, `Option<T>`, `Vec<T>`, slices, arrays, maps with string keys, `&T`, `Box`/`Rc`/`Arc`,
`Value`, `Array`, `#[derive(ToValue)]` structs), so a variable is borrowed, not moved. Keys may be
any expression giving a `&str`/`String`. A type that only has `Into<Value>` needs a `ToValue`
impl or `Value::from(x)` at the call site. `Environment::render` and `TemplateRef::render` take
`impl AsRef<Array>`, so `Array`, `&Array` and `Arc<Array>` all work.
Note: clippy's `needless_borrows_for_generic_args` now flags `render(name, &Array::new())`;
drop the `&` for temporaries.
