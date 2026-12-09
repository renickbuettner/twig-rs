use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use twig_rs::loader::FilesystemLoader;
use twig_rs::{Environment, Error, ToValue};

#[derive(ToValue)]
struct PageContext {
    title: String,
    items: Vec<String>,
}

struct TwigHtml(String);

impl IntoResponse for TwigHtml {
    fn into_response(self) -> Response {
        Html(self.0).into_response()
    }
}

fn build_environment() -> Result<Environment, Error> {
    let templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let loader = FilesystemLoader::from_dir(templates)?;
    Environment::builder()
        .loader(loader)
        .auto_reload(cfg!(debug_assertions))
        .build()
}

async fn index(State(env): State<Arc<Environment>>) -> Result<TwigHtml, StatusCode> {
    let rendered = tokio::task::spawn_blocking(move || {
        let context = PageContext {
            title: "Welcome to <Twig>".to_owned(),
            items: vec!["Fast".to_owned(), "Safe & simple".to_owned()],
        };
        env.render("index.twig", context.to_array())
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(TwigHtml(rendered))
}

fn app(env: Arc<Environment>) -> Router {
    Router::new().route("/", get(index)).with_state(env)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = Arc::new(build_environment()?);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app(env)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn index_renders_escaped_html() {
        let response = index(State(Arc::new(build_environment().expect("environment"))))
            .await
            .expect("rendering");
        let response = response.into_response();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8(body.to_vec()).expect("UTF-8 response");
        assert!(body.contains("Welcome to &lt;Twig&gt;"));
        assert!(body.contains("Safe &amp; simple"));
    }
}
