//! A tiny HTTP server: one `Environment` shared by worker threads through `Arc`.
//! No web framework, only `std::net`. Not hardened for production use.
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use twig_rs::loader::FilesystemLoader;
use twig_rs::{Array, Environment, Value};

static HITS: AtomicU64 = AtomicU64::new(0);

fn build_environment() -> Result<Environment, twig_rs::Error> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let mut env = Environment::new();
    env.set_loader(FilesystemLoader::new([dir.to_string_lossy()], None)?);
    Ok(env)
}

/// Maps a request line to (status line, body).
fn route(env: &Environment, request_line: &str) -> (&'static str, String) {
    let mut parts = request_line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let path = target.split('?').next().unwrap_or("");
    if method != "GET" || path != "/" {
        return ("404 Not Found", "not found\n".to_owned());
    }
    let mut ctx = Array::new();
    ctx.insert_str("title", Value::str("Hello from <Twig>"));
    ctx.insert_str("hits", Value::from(HITS.fetch_add(1, Ordering::Relaxed) as i64 + 1));
    match env.render("index.twig", &ctx) {
        Ok(html) => ("200 OK", html),
        Err(e) => {
            eprintln!("render error: {e}"); // log details, do not leak them to the client
            ("500 Internal Server Error", "internal error\n".to_owned())
        }
    }
}

fn handle(env: &Environment, mut stream: TcpStream) -> std::io::Result<()> {
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line)?;
    let (status, body) = route(env, line.trim_end());
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// Starts `workers` threads that accept on the same listener and share `env`.
fn serve(listener: &TcpListener, env: Arc<Environment>, workers: usize) -> std::io::Result<()> {
    for _ in 0..workers {
        let listener = listener.try_clone()?;
        let env = Arc::clone(&env);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Err(e) = handle(&env, stream) {
                    eprintln!("connection error: {e}");
                }
            }
        });
    }
    Ok(())
}

fn main() {
    let env = match build_environment() {
        Ok(env) => Arc::new(env),
        Err(e) => return eprintln!("cannot load templates: {e}"),
    };
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:8080".to_owned());
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => return eprintln!("cannot bind {addr}: {e}"),
    };
    println!("listening on http://{addr}/");
    if let Err(e) = serve(&listener, env, 4) {
        return eprintln!("cannot start workers: {e}");
    }
    loop {
        thread::park(); // workers do the work; keep the process alive
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn get(addr: std::net::SocketAddr, path: &str) -> String {
        let mut s = TcpStream::connect(addr).expect("connect");
        write!(s, "GET {path} HTTP/1.1\r\nhost: x\r\n\r\n").expect("write");
        let mut out = String::new();
        s.read_to_string(&mut out).expect("read");
        out
    }

    #[test]
    fn serves_index_concurrently_and_404s() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        serve(&listener, Arc::new(build_environment().expect("env")), 4).expect("serve");
        let clients: Vec<_> = (0..8).map(|_| thread::spawn(move || get(addr, "/"))).collect();
        for c in clients {
            let res = c.join().expect("client");
            assert!(res.starts_with("HTTP/1.1 200 OK"), "{res}");
            assert!(res.contains("<h1>Hello from &lt;Twig&gt;</h1>"), "{res}");
        }
        assert!(get(addr, "/nope").starts_with("HTTP/1.1 404"));
    }
}
