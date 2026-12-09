# rust-http

The server use case with `std::net::TcpListener` only (no web framework, no extra dependency).
A demo of the sharing pattern, not a hardened HTTP server (no timeouts, one request per connection,
request line only).

```mermaid
flowchart LR
    env["Environment in Arc"] --> w1["worker 1"]
    env --> w2["worker 2"]
    env --> w3["worker 3"]
    env --> w4["worker 4"]
    lis["TcpListener clones"] --> w1
    lis --> w2
    lis --> w3
    lis --> w4
```

| Topic | Detail |
| --- | --- |
| sharing | one `Environment` built at start-up, in an `Arc`, shared by four worker threads that accept on clones of the same listener; `Send + Sync`, so no locking |
| routes | `GET /` renders `templates/index.twig`; everything else is 404 |
| errors | render errors are logged and answered with a generic 500 |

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
