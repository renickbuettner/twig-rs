# rust-http

The server use case with `std::net::TcpListener` only (no web framework, no extra dependency).
One `Environment` is built at start-up, wrapped in an `Arc` and shared by four worker threads that
accept on clones of the same listener. `Environment` is `Send + Sync`, so no locking is needed.
`GET /` renders `templates/index.twig`; everything else is a 404. Render errors are logged and
answered with a generic 500.

This is a demo of the sharing pattern, not a hardened HTTP server (no timeouts, one request per
connection, request line only).

## Run

```sh
cd examples/rust-http
cargo run                       # listens on 127.0.0.1:8080, or: cargo run -- 127.0.0.1:9000
curl -i http://127.0.0.1:8080/
cargo test                      # smoke test: 8 concurrent clients + a 404, on a random port
```

Expected response body (the title is escaped by Twig; the counter grows per request):

```html
<!doctype html>
<title>Hello from &lt;Twig&gt;</title>
<h1>Hello from &lt;Twig&gt;</h1>
<p>Requests served so far: 1</p>
```
