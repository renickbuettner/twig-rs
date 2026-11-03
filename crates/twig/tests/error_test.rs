//! Port of `ErrorTest.php`: errors carry the template name, line and source so a debug page
//! can show an excerpt. PHP-only parts (wrapping of `\Exception`s, compiled-class file and line,
//! custom compile nodes) have no counterpart; see docs/parity.md.

use twig_rs::env::{EnvironmentOptions, Function};
use twig_rs::loader::{ArrayLoader, FilesystemLoader};
use twig_rs::runtime::Params;
use twig_rs::{Array, Environment, Error, ErrorKind, Value};

fn env(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        strict_variables: true,
        debug: true,
        ..EnvironmentOptions::default()
    });
    env.set_loader(ArrayLoader::with_templates(templates.iter().copied()));
    env
}

fn render_err(env: &Environment, name: &str, ctx: &Array) -> Error {
    match env.load(name).and_then(|t| t.render(ctx)) {
        Ok(out) => panic!("expected an error, got {out:?}"),
        Err(e) => e,
    }
}

#[test]
fn host_function_errors_are_enriched_with_source_and_line() {
    let mut env = env(&[("index", "foo\n{{ fail() }}")]);
    env.add_function(Function::new("fail"));
    env.natives_mut().function("fail", Params::new(), |_, _| {
        Err(Error::runtime("Runtime error."))
    });
    let e = render_err(&env, "index", &Array::new());
    assert_eq!(e.kind(), ErrorKind::Runtime);
    assert_eq!(e.raw_message(), "Runtime error.");
    assert_eq!(e.template_line(), Some(2));
    assert_eq!(e.template_name(), Some("index"));
    assert_eq!(e.to_string(), "Runtime error in \"index\" at line 2.");
}

#[test]
fn missing_variable_in_a_child_block() {
    let t = [
        ("base.html", "{% block content %}{% endblock %}"),
        (
            "index.html",
            "{% extends 'base.html' %}\n{% block content %}\n    {{ foo.bar }}\n{% endblock %}\n{% block foo %}\n    {{ foo.bar }}\n{% endblock %}",
        ),
    ];
    let e = render_err(&env(&t), "index.html", &Array::new());
    assert_eq!(
        e.to_string(),
        "Variable \"foo\" does not exist in \"index.html\" at line 3."
    );
    assert_eq!(e.template_line(), Some(3));
    assert_eq!(e.source().map(|s| s.name()), Some("index.html"));
}

#[test]
fn filesystem_loader_errors_know_the_file() {
    let dir = std::env::temp_dir().join(format!("twig-rs-error-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let code = "{% extends 'base.html' %}\n\n{{ foo.bar }}\n";
    let _ = std::fs::write(dir.join("index.html"), code);
    let _ = std::fs::write(dir.join("base.html"), "{% block content %}{% endblock %}");
    let mut env = env(&[]);
    env.set_loader(FilesystemLoader::new([dir.to_string_lossy().into_owned()], None).expect("dir"));
    let e = render_err(&env, "index.html", &Array::new());
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(e.template_line(), Some(3));
    assert_eq!(e.template_name(), Some("index.html"));
    assert!(
        e.template_path().is_some_and(|p| p.ends_with("index.html")),
        "{:?}",
        e.template_path()
    );
    assert_eq!(e.source().map(|s| s.code()), Some(code));
}

#[test]
fn error_location_follows_the_template_that_failed() {
    // (templates, failing template, line)
    type Case<'a> = (&'a [(&'a str, &'a str)], &'a str, usize);
    let cases: [Case<'_>; 6] = [
        (
            &[("index", "\n\n{{ foo.bar }}\n\n\n{{ 'foo' }}")],
            "index",
            3,
        ),
        (
            &[
                ("index", "{% include 'partial' %}"),
                ("partial", "{{ foo.bar }}"),
            ],
            "partial",
            1,
        ),
        (
            &[
                (
                    "index",
                    "{% extends 'base' %}\n{% block content %}\n{{ parent() }}\n{% endblock %}",
                ),
                ("base", "{% block content %}{{ foo.bar }}{% endblock %}"),
            ],
            "base",
            1,
        ),
        (
            &[
                (
                    "index",
                    "{% extends 'base' %}\n{% block content %}\n{{ foo.bar }}\n{% endblock %}\n{% block foo %}\n{{ foo.bar }}\n{% endblock %}",
                ),
                ("base", "{% block content %}{% endblock %}"),
            ],
            "index",
            3,
        ),
        (
            &[
                ("index", "\n{% embed 'base' %}\n{% endembed %}"),
                ("base", "{% block foo %}{{ foo.bar }}{% endblock %}"),
            ],
            "base",
            1,
        ),
        (
            &[
                (
                    "index",
                    "\n{% embed 'base' %}\n{% block foo %}\n{{ foo.bar }}\n{% endblock %}\n{% endembed %}",
                ),
                ("base", "{% block foo %}{% endblock %}"),
            ],
            "index",
            4,
        ),
    ];
    for (templates, name, line) in cases {
        let e = render_err(&env(templates), "index", &Array::new());
        assert_eq!(
            e.to_string(),
            format!("Variable \"foo\" does not exist in \"{name}\" at line {line}."),
            "{templates:?}"
        );
        assert_eq!(e.template_line(), Some(line));
        assert_eq!(e.source().map(|s| s.name()), Some(name));
    }
}

fn null_variable_error(template: &str, code: &str) -> Error {
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates([(template, code)]));
    let t = env.load(template).expect("compiles");
    let mut ok = Array::new();
    ok.insert_str(
        "variable",
        Value::array(Array::from_list([1, 2, 3, 4].map(Value::Int))),
    );
    assert!(t.render(&ok).is_ok());
    let mut bad = Array::new();
    bad.insert_str("variable", Value::Null);
    t.render(&bad).expect_err("null is not iterable")
}

#[test]
fn array_filters_on_null_fail_with_the_template_line() {
    for (name, code) in [
        (
            "filter-null.html",
            "{# c #}\n{% for n in variable|filter(x => x > 3) %}{{ n }}{% endfor %}",
        ),
        (
            "map-null.html",
            "{# c #}\n{% for n in variable|map(x => x * 3) %}{{ n }}{% endfor %}",
        ),
        (
            "reduce-null.html",
            "{# c #}\n{{ variable|reduce((carry, x) => carry + x) }}",
        ),
    ] {
        let e = null_variable_error(name, code);
        assert_eq!(e.kind(), ErrorKind::Runtime, "{name}");
        assert_eq!(e.template_line(), Some(2), "{name}");
        assert_eq!(e.source().map(|s| s.name()), Some(name));
    }
}

#[test]
fn syntax_errors_carry_name_and_line() {
    let env = env(&[("index", "\n\n\n\n{{ foo() }}")]);
    let e = env.load("index").err().expect("unknown function");
    assert_eq!(e.kind(), ErrorKind::Syntax);
    assert_eq!(
        e.to_string(),
        "Unknown \"foo\" function in \"index\" at line 5."
    );
    assert_eq!(e.template_line(), Some(5));
    let excerpt = e.source_excerpt(1).expect("source is known");
    assert_eq!(excerpt.iter().map(|l| l.number).collect::<Vec<_>>(), [4, 5]);
    assert!(excerpt[1].is_error_line && excerpt[1].text == "{{ foo() }}");
}

#[test]
fn a_missing_parent_is_reported_in_the_extending_template() {
    let include = "\n\n\n{% extends 'invalid.twig' %}";
    let env = env(&[
        ("index.twig", "{% include \"include.twig\" %}"),
        ("include.twig", include),
    ]);
    let e = render_err(&env, "index.twig", &Array::new());
    assert_eq!(e.kind(), ErrorKind::Loader);
    assert_eq!(e.raw_message(), "Template \"invalid.twig\" is not defined.");
    assert_eq!(e.template_line(), Some(4));
    assert_eq!(e.template_name(), Some("include.twig"));
    assert_eq!(e.source().map(|s| s.code()), Some(include));
}

#[test]
fn a_missing_parent_from_the_filesystem_loader() {
    let dir = std::env::temp_dir().join(format!("twig-rs-error-ext-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let include = "\n\n\n{% extends 'invalid.twig' %}";
    let _ = std::fs::write(dir.join("index.twig"), "{% include 'include.twig' %}");
    let _ = std::fs::write(dir.join("include.twig"), include);
    let mut env = env(&[]);
    env.set_loader(FilesystemLoader::new([dir.to_string_lossy().into_owned()], None).expect("dir"));
    let e = render_err(&env, "index.twig", &Array::new());
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        e.raw_message()
            .contains("Unable to find template \"invalid.twig\""),
        "{}",
        e.raw_message()
    );
    assert_eq!(e.template_line(), Some(4));
    assert_eq!(e.template_name(), Some("include.twig"));
    assert_eq!(e.source().map(|s| s.code()), Some(include));
}
