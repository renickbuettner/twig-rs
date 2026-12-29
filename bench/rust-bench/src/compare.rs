use minijinja::value::Serde;
use minijinja::{AutoEscape, Environment as MiniEnvironment, Value as MiniValue};
use serde::Serialize;
use std::hint::black_box;
use std::time::Instant;
use tera::{Context, Tera};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment as TwigEnvironment, Value};

const SAMPLES: usize = 50;
const WARMUP: usize = 10;

const SIMPLE_TEMPLATE: &str = "<!doctype html><h1>{{ title }}</h1><p>{{ author }}</p>{% if show_notice %}<aside>{{ notice }}</aside>{% else %}<aside>Archived</aside>{% endif %}";
const TABLE_TEMPLATE: &str = "<table><tbody>{% for item in items %}<tr><td>{{ loop.index }}</td><td>{{ item.title }}</td><td>{{ item.author }}</td><td>{{ item.price }}</td><td>{% for tag in item.tags %}{{ tag }}{% if not loop.last %}, {% endif %}{% endfor %}</td></tr>{% endfor %}</tbody></table>";
const BASE_TEMPLATE: &str = "<main>{% block content %}{% endblock %}</main>";
const MIDDLE_TEMPLATE: &str = "{% extends \"base.html\" %}{% block content %}<section>{% block listings %}{% endblock %}</section>{% endblock %}";
const CHILD_TEMPLATE: &str = "{% extends \"middle.html\" %}{% block listings %}<ul>{% for item in items %}<li>{{ loop.index }}: {{ item.title }} — {{ item.author }}</li>{% endfor %}</ul>{% endblock %}";

#[derive(Serialize)]
struct SimplePage<'a> {
    title: &'a str,
    author: &'a str,
    show_notice: bool,
    notice: &'a str,
}

#[derive(Serialize)]
struct Product {
    title: String,
    author: String,
    price: u32,
    tags: Vec<String>,
}

#[derive(Serialize)]
struct ProductList<'a> {
    items: &'a [Product],
}

fn make_products(count: usize) -> Vec<Product> {
    (0..count)
        .map(|index| Product {
            title: format!("Book <{}> & field notes", index + 1),
            author: format!("Author {} & Co", index % 17 + 1),
            price: 100 + index as u32,
            tags: vec![
                "reference".to_owned(),
                format!("topic <{}>", index % 5),
                "research & notes".to_owned(),
            ],
        })
        .collect()
}

fn to_twig_value(value: serde_json::Value) -> Result<Value, String> {
    match value {
        serde_json::Value::Null => Ok(Value::Null),
        serde_json::Value::Bool(value) => Ok(Value::from(value)),
        serde_json::Value::Number(value) => value
            .as_i64()
            .map(Value::from)
            .or_else(|| value.as_f64().map(Value::from))
            .ok_or_else(|| "could not convert JSON number to Twig value".to_owned()),
        serde_json::Value::String(value) => Ok(Value::from(value)),
        serde_json::Value::Array(values) => values
            .into_iter()
            .map(to_twig_value)
            .collect::<Result<Vec<_>, _>>()
            .map(Value::list),
        serde_json::Value::Object(values) => {
            let mut array = Array::with_capacity(values.len());
            for (key, value) in values {
                array.insert_str(&key, to_twig_value(value)?);
            }
            Ok(Value::array(array))
        }
    }
}

fn twig_context<T: Serialize>(data: &T) -> Result<Array, String> {
    let value = serde_json::to_value(data).map_err(|error| error.to_string())?;
    match to_twig_value(value)? {
        Value::Array(array) => Ok(array.as_ref().clone()),
        _ => Err("benchmark context must serialize to an object".to_owned()),
    }
}

fn median_us(mut render: impl FnMut() -> Result<String, String>) -> Result<f64, String> {
    for _ in 0..WARMUP {
        black_box(render()?);
    }

    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let started = Instant::now();
        let output = render()?;
        black_box(output);
        samples.push(started.elapsed().as_nanos());
    }
    samples.sort_unstable();
    let middle = samples.len() / 2;
    Ok((samples[middle - 1] as f64 + samples[middle] as f64) / 2_000.0)
}

fn run_case<T: Serialize>(
    label: &str,
    templates: &[(&str, &str)],
    entry: &str,
    data: &T,
) -> Result<(), String> {
    let twig_ctx = twig_context(data)?;
    let mut twig_env = TwigEnvironment::new();
    twig_env.set_loader(ArrayLoader::with_templates(templates.iter().copied()));
    let twig_template = twig_env.load(entry).map_err(|error| error.to_string())?;

    let mut mini_env = MiniEnvironment::new();
    mini_env.set_auto_escape_callback(|name| {
        if name.ends_with(".html") {
            AutoEscape::Html
        } else {
            AutoEscape::None
        }
    });
    for (name, source) in templates {
        mini_env
            .add_template(name, source)
            .map_err(|error| error.to_string())?;
    }
    let mini_template = mini_env
        .get_template(entry)
        .map_err(|error| error.to_string())?;

    let mut tera_env = Tera::default();
    tera_env.autoescape_on(vec![".html"]);
    for (name, source) in templates {
        tera_env
            .add_raw_template(name, source)
            .map_err(|error| error.to_string())?;
    }
    let mini_context = MiniValue::from(Serde(data));
    let tera_context = Context::from_serialize(data).map_err(|error| error.to_string())?;

    let twig_output = twig_template
        .render(black_box(&twig_ctx))
        .map_err(|error| error.to_string())?;
    let mini_output = mini_template
        .render(black_box(mini_context.clone()))
        .map_err(|error| error.to_string())?;
    let tera_output = tera_env
        .render(entry, black_box(&tera_context))
        .map_err(|error| error.to_string())?;
    if twig_output.as_bytes() != mini_output.as_bytes()
        || twig_output.as_bytes() != tera_output.as_bytes()
    {
        return Err(format!(
            "{label}: rendered HTML differs across engines (twig-rs {} bytes, minijinja {} bytes, tera {} bytes)",
            twig_output.len(),
            mini_output.len(),
            tera_output.len()
        ));
    }

    let twig_us = median_us(|| {
        twig_template
            .render(black_box(&twig_ctx))
            .map_err(|error| error.to_string())
    })?;
    let mini_us = median_us(|| {
        mini_template
            .render(black_box(mini_context.clone()))
            .map_err(|error| error.to_string())
    })?;
    let tera_us = median_us(|| {
        tera_env
            .render(entry, black_box(&tera_context))
            .map_err(|error| error.to_string())
    })?;

    println!(
        "| {label} | {twig_us:.2} | {mini_us:.2} | {tera_us:.2} | {:.2}x | {:.2}x |",
        twig_us / mini_us,
        twig_us / tera_us
    );
    Ok(())
}

pub(super) fn run() -> Result<(), String> {
    println!(
        "| Workload | twig-rs median (µs) | minijinja median (µs) | tera median (µs) | vs minijinja | vs tera |"
    );
    println!("| --- | ---: | ---: | ---: | ---: | ---: |");

    let page = SimplePage {
        title: "<Launch> & Learn",
        author: "Ada & Co",
        show_notice: true,
        notice: "Research & craft",
    };
    run_case(
        "Simple page",
        &[("simple.html", SIMPLE_TEMPLATE)],
        "simple.html",
        &page,
    )?;

    let products = make_products(200);
    let product_list = ProductList { items: &products };
    run_case(
        "Table / 200 items",
        &[("table.html", TABLE_TEMPLATE)],
        "table.html",
        &product_list,
    )?;
    run_case(
        "Inheritance + loop / 50 items",
        &[
            ("base.html", BASE_TEMPLATE),
            ("middle.html", MIDDLE_TEMPLATE),
            ("child.html", CHILD_TEMPLATE),
        ],
        "child.html",
        &ProductList {
            items: &products[..50],
        },
    )?;
    Ok(())
}
