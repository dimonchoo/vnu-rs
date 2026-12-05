pub mod assets;
pub mod dispatch;
pub mod fetch;
mod fetch_guard;
pub mod parse;
mod profile;
pub mod workers;

use profile::ServerSettings;
use std::net::TcpListener;
use std::thread;
use vnu_parser::{PATTERN_BYTES, set_max_patterns};
use workers::spawn_worker_pool;

pub fn run_server(port: u16) {
    let bind_addr = std::env::var("VNU_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1".to_string());
    let listener = TcpListener::bind((bind_addr.as_str(), port))
        .unwrap_or_else(|e| panic!("failed to bind to {}:{}: {}", bind_addr, port, e));
    let cpus = thread::available_parallelism().map_or(1, |n| n.get());
    let settings = ServerSettings::from_env(cpus);
    // The budget of all the workers' RELAX NG memo caches, as patterns they share.
    let max_patterns = settings.cache_mb.saturating_mul(1 << 20) / PATTERN_BYTES;
    set_max_patterns(max_patterns);
    println!(
        "vnu-rs server listening on http://{}:{} ({} profile: {} workers, {} MB cache: {} patterns, idle reset {})",
        bind_addr,
        port,
        settings.profile.name(),
        settings.workers,
        settings.cache_mb,
        max_patterns,
        settings
            .idle_reset
            .map_or("off".to_string(), |d| format!("{}s", d.as_secs()))
    );

    let pool = spawn_worker_pool(settings.workers, settings.idle_reset);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => pool.submit(stream),
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }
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
