use std::error::Error;
use std::hint::black_box;
use std::time::Instant;
use twig_rs::escaper::{escape_css, escape_html, escape_js, escape_url};
use twig_rs::lexer::Lexer;
use twig_rs::loader::ArrayLoader;
use twig_rs::sandbox::{Sandbox, SecurityPolicy};
use twig_rs::source::Source;
use twig_rs::{Array, Environment, Value};

const WARMUP: usize = 5;
const SAMPLES: usize = 25;

type BenchResult = Result<(), Box<dyn Error>>;

fn measure(name: &str, mut work: impl FnMut() -> BenchResult) -> BenchResult {
    for _ in 0..WARMUP {
        work()?;
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        work()?;
        samples.push(start.elapsed().as_nanos());
    }
    samples.sort_unstable();
    let min = samples[0] as f64 / 1_000.0;
    let median = samples[SAMPLES / 2] as f64 / 1_000.0;
    let p95 = samples[(SAMPLES * 95).div_ceil(100) - 1] as f64 / 1_000.0;
    println!("{name:34} min {min:9.2}  median {median:9.2}  p95 {p95:9.2} µs");
    Ok(())
}

fn environment(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates(templates.iter().copied()));
    env
}

fn context_with(name: &str) -> Array {
    let mut context = Array::new();
    context.insert_str("name", Value::str(name));
    context.insert_str("count", Value::Int(42));
    context
}

fn render_case(
    name: &str,
    templates: &[(&str, &str)],
    entry: &str,
    context: &Array,
) -> BenchResult {
    let env = environment(templates);
    let template = env.load(entry)?;
    measure(name, || {
        black_box(template.render(black_box(context))?);
        Ok(())
    })
}

fn benchmark() -> BenchResult {
    let literal = "<article class=\"card\"><h2>Static headline</h2><p>Literal text &amp; markup.</p></article>\n";
    let literal_heavy = literal.repeat(160);
    let expression =
        "{% if user.active and user.score > 10 %}{{ user.name|upper }}{% else %}none{% endif %}\n";
    let expression_dense = expression.repeat(80);

    let lexer = Lexer::default();
    let literal_source = Source::new(literal_heavy, "literal-heavy.twig");
    let expression_source = Source::new(expression_dense, "expression-dense.twig");
    measure("Lexer / literal-heavy", || {
        black_box(lexer.tokenize(black_box(&literal_source))?);
        Ok(())
    })?;
    measure("Lexer / expression-dense", || {
        black_box(lexer.tokenize(black_box(&expression_source))?);
        Ok(())
    })?;

    let parse_env = Environment::new();
    let parse_source = Source::new(expression.repeat(120), "parser.twig");
    let tokens = parse_env.tokenize(&parse_source)?;
    measure("Parser / AST build", || {
        black_box(parse_env.parse_stream(black_box(tokens.clone()))?);
        Ok(())
    })?;

    const COMPILE_TEMPLATE: &str = "{% if user.active %}{{ user.name|upper }}{% endif %}";
    measure("Compile / cold Environment::load", || {
        let env = environment(&[("compile.twig", COMPILE_TEMPLATE)]);
        black_box(env.load("compile.twig")?);
        Ok(())
    })?;

    let print_context = context_with("Ada & Grace");
    render_case(
        "Render / print and variables",
        &[("print.twig", "Hello {{ name }}: {{ count }}")],
        "print.twig",
        &print_context,
    )?;

    let items = Value::list((0..200).map(Value::Int));
    let mut loop_context = Array::new();
    loop_context.insert_str("items", items);
    render_case(
        "Render / loop 200 items",
        &[(
            "loop.twig",
            "{% for item in items %}{{ item }},{% endfor %}",
        )],
        "loop.twig",
        &loop_context,
    )?;

    const MACRO_TEMPLATE: &str = "{% macro badge(label) %}<b>{{ label }}</b>{% endmacro %}{% import _self as ui %}{{ ui.badge(name) }}";
    render_case(
        "Render / macro calls",
        &[("macro.twig", MACRO_TEMPLATE)],
        "macro.twig",
        &print_context,
    )?;

    let inheritance = [
        (
            "base.twig",
            "<main>{% block content %}base{% endblock %}</main>",
        ),
        (
            "middle.twig",
            "{% extends 'base.twig' %}{% block content %}<section>{% block inner %}middle{% endblock %}</section>{% endblock %}",
        ),
        (
            "child.twig",
            "{% extends 'middle.twig' %}{% block inner %}<strong>{{ name }}</strong>{% endblock %}",
        ),
    ];
    render_case(
        "Render / 3-level inheritance",
        &inheritance,
        "child.twig",
        &print_context,
    )?;

    let escape_input = "<a href=\"/café?q=one & two\">It's CSS/JS: \"safe?\"</a>";
    measure("Escaping / html", || {
        black_box(escape_html(black_box(escape_input)));
        Ok(())
    })?;
    measure("Escaping / js", || {
        black_box(escape_js(black_box(escape_input)));
        Ok(())
    })?;
    measure("Escaping / css", || {
        black_box(escape_css(black_box(escape_input)));
        Ok(())
    })?;
    measure("Escaping / url", || {
        black_box(escape_url(black_box(escape_input)));
        Ok(())
    })?;

    const SANDBOX_TEMPLATE: &str = "Hello {{ name }}";
    let normal_env = environment(&[("sandbox.twig", SANDBOX_TEMPLATE)]);
    let normal_template = normal_env.load("sandbox.twig")?;
    measure("Sandbox / normal", || {
        black_box(normal_template.render(black_box(&print_context))?);
        Ok(())
    })?;

    let strict_env = environment(&[("sandbox.twig", SANDBOX_TEMPLATE)]);
    let strict = Sandbox::new(
        strict_env,
        SecurityPolicy::new()
            .with_strict(true)
            .with_filters(&["escape"]),
    )
    .map_err(std::io::Error::other)?;
    let strict_template = strict.environment().load("sandbox.twig")?;
    measure("Sandbox / strict", || {
        black_box(strict_template.render(black_box(&print_context))?);
        Ok(())
    })?;

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    benchmark()
}
