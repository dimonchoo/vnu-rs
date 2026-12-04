pub mod assets;
pub mod dispatch;
pub mod fetch;
mod fetch_guard;
pub mod parse;
pub mod workers;

use std::net::TcpListener;
use std::thread;
use vnu_parser::{PATTERN_BYTES, set_max_patterns};
use workers::spawn_worker_pool;

pub fn run_server(port: u16) {
    let bind_addr = std::env::var("VNU_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1".to_string());
    let listener = TcpListener::bind((bind_addr.as_str(), port))
        .unwrap_or_else(|e| panic!("failed to bind to {}:{}: {}", bind_addr, port, e));
    const MAX_WORKERS: usize = 32;
    let worker_count = env_usize("VNU_SERVER_WORKERS")
        .map(|n| n.clamp(1, MAX_WORKERS))
        .unwrap_or_else(|| {
            thread::available_parallelism()
                .map(|n| n.get().clamp(4, MAX_WORKERS))
                .unwrap_or(8)
        });
    // The budget of all the workers' RELAX NG memo caches, as a pattern cap per worker.
    let cache_mb = env_usize("VNU_CACHE_MB").unwrap_or(DEFAULT_CACHE_MB);
    let max_patterns = cache_mb.saturating_mul(1 << 20) / worker_count / PATTERN_BYTES;
    set_max_patterns(max_patterns);
    println!(
        "vnu-rs server listening on http://{}:{} ({} workers, {} MB cache: {} patterns each)",
        bind_addr, port, worker_count, cache_mb, max_patterns
    );

    let pool = spawn_worker_pool(worker_count);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => pool.submit(stream),
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }
}

const DEFAULT_CACHE_MB: usize = 100;

/// A whole number from the environment; unset or not a number is `None`.
fn env_usize(name: &str) -> Option<usize> {
    let value = std::env::var(name).ok()?;
    let parsed = value.trim().parse().ok();
    if parsed.is_none() {
        eprintln!("Ignoring {}={:?}: not a whole number", name, value);
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::parse::*;
    use std::io::Cursor;

    #[test]
    fn test_parse_request_head_browser_html() {
        let req = "GET / HTTP/1.1\r\nHost: localhost:8888\r\nAccept: text/html,application/xhtml+xml\r\n\r\n";
        let mut cursor = Cursor::new(req);
        let mut line_buf = String::new();
        let head = parse_request_head(&mut cursor, &mut line_buf).unwrap();
        assert!(matches!(head.method, HttpMethod::Get));
        assert_eq!(head.path, "/");
        assert!(head.accept_html);
    }

    #[test]
    fn test_parse_request_head_curl_plain() {
        let req = "GET / HTTP/1.1\r\nHost: localhost:8888\r\nUser-Agent: curl/8.7.1\r\nAccept: */*\r\n\r\n";
        let mut cursor = Cursor::new(req);
        let mut line_buf = String::new();
        let head = parse_request_head(&mut cursor, &mut line_buf).unwrap();
        assert!(matches!(head.method, HttpMethod::Get));
        assert_eq!(head.path, "/");
        assert!(!head.accept_html);
    }
}
