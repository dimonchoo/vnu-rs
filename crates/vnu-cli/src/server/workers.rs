use super::dispatch::handle_connection;
use std::net::TcpStream;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use vnu_parser::ValidatorEngine;

pub const PER_WORKER_QUEUE_CAPACITY: usize = 128;

/// Spawns `worker_count` workers that pull connections from one shared queue,
/// so a connection never waits behind a slow page while another worker is idle.
pub fn spawn_worker_pool(worker_count: usize) -> SyncSender<TcpStream> {
    let (tx, rx) = sync_channel::<TcpStream>(PER_WORKER_QUEUE_CAPACITY * worker_count);
    let rx = Arc::new(Mutex::new(rx));

    for worker_id in 0..worker_count {
        let rx = Arc::clone(&rx);
        thread::spawn(move || {
            let mut engine = ValidatorEngine::default();
            let mut line_buf = String::with_capacity(1024);
            let mut body_buf = Vec::with_capacity(16 * 1024);
            let mut resp_buf = Vec::with_capacity(16 * 1024);

            loop {
                // A plain `let` drops the lock guard before the connection is
                // handled (a `while let` would hold it for the whole body).
                let next = rx.lock().unwrap_or_else(PoisonError::into_inner).recv();
                let Ok(stream) = next else { break };
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    handle_connection(
                        stream,
                        &mut engine,
                        &mut line_buf,
                        &mut body_buf,
                        &mut resp_buf,
                    );
                }));
                if res.is_err() {
                    eprintln!(
                        "Worker {} recovered from panic, resetting engine",
                        worker_id
                    );
                    engine = ValidatorEngine::default();
                }
            }
            eprintln!("Worker {} terminating", worker_id);
        });
    }

    tx
}
