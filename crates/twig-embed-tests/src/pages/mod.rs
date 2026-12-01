//! Derived templates: `home.twig` and `badge.twig` live next to this file.

use twig_rs::{Template, ToValue};

#[derive(ToValue)]
pub struct Post {
    pub title: String,
    pub author: &'static str,
}

/// `path` is resolved next to this source file (`src/pages/home.twig`); `extends` and `include`
/// go through the environment's loader.
#[derive(Template)]
#[template(path = "home.twig")]
pub struct Home {
    pub title: String,
    pub posts: Vec<Post>,
    pub badge: &'static str,
    #[twig(skip)]
    pub internal: u32,
}

/// Found below `<crate>/templates/` because there is no `derived/card.twig` next to this file.
#[derive(Template)]
#[template(path = "derived/card.twig")]
pub struct Card<'a> {
    pub heading: &'a str,
}

/// Registered as `partials/badge.twig` for includes from other templates.
#[derive(Template)]
#[template(path = "badge.twig", name = "partials/badge.twig")]
pub struct Badge {
    pub label: String,
}

#[derive(Template)]
#[template(source = "{{ a }}+{{ b }}={{ a + b }}\n{{ \"tab\\there\" }}")]
pub struct Sum<T> {
    pub a: T,
    pub b: T,
}

#[derive(Template)]
#[template(source = "{% if %}", name = "broken.twig")]
pub struct Broken {}

#[derive(Template)]
#[template(source = "{{ missing }}")]
pub struct Typo {}
