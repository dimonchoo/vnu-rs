use super::dispatch::handle_connection;
use std::collections::VecDeque;
use std::net::TcpStream;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use vnu_parser::ValidatorEngine;

pub const PER_WORKER_QUEUE_CAPACITY: usize = 128;

/// The connections and the idle workers. A connection goes to the worker that
/// became idle last: each worker keeps its engine, whose schema memos are a
/// cache, so light traffic stays on a few warm workers instead of spreading
/// over all of them. When no worker is idle the connection waits in one shared
/// queue, so it never waits behind a slow page while another worker is free.
pub struct WorkerPool {
    state: Mutex<PoolState>,
    /// One per worker: signalled when a connection is handed to it.
    handed: Vec<Condvar>,
    /// Signalled when the queue has room again.
    room: Condvar,
    capacity: usize,
}

struct PoolState {
    queue: VecDeque<TcpStream>,
    /// Idle workers, the one that became idle last on top.
    idle: Vec<usize>,
    /// The connection handed to each idle worker.
    slots: Vec<Option<TcpStream>>,
}

impl WorkerPool {
    fn lock(&self) -> MutexGuard<'_, PoolState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Hands `stream` to the worker that became idle last, or queues it,
    /// waiting while the queue is full.
    pub fn submit(&self, stream: TcpStream) {
        let mut state = self.lock();
        if let Some(worker) = state.idle.pop() {
            state.slots[worker] = Some(stream);
            self.handed[worker].notify_one();
            return;
        }
        while state.queue.len() >= self.capacity {
            state = self
                .room
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        state.queue.push_back(stream);
    }

    /// The next connection for `worker`: a queued one, or else one handed to it
    /// once it is idle.
    fn next(&self, worker: usize) -> TcpStream {
        let mut state = self.lock();
        if let Some(stream) = state.queue.pop_front() {
            self.room.notify_one();
            return stream;
        }
        state.idle.push(worker);
        loop {
            if let Some(stream) = state.slots[worker].take() {
                return stream;
            }
            state = self.handed[worker]
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Spawns `worker_count` workers and returns the pool to submit connections to.
pub fn spawn_worker_pool(worker_count: usize) -> Arc<WorkerPool> {
    let pool = Arc::new(WorkerPool {
        state: Mutex::new(PoolState {
            queue: VecDeque::new(),
            idle: Vec::with_capacity(worker_count),
            slots: (0..worker_count).map(|_| None).collect(),
        }),
        handed: (0..worker_count).map(|_| Condvar::new()).collect(),
        room: Condvar::new(),
        capacity: PER_WORKER_QUEUE_CAPACITY * worker_count,
    });

    for worker_id in 0..worker_count {
        let pool = Arc::clone(&pool);
        thread::spawn(move || {
            let mut engine = ValidatorEngine::default();
            let mut line_buf = String::with_capacity(1024);
            let mut body_buf = Vec::with_capacity(16 * 1024);
            let mut resp_buf = Vec::with_capacity(16 * 1024);

            loop {
                let stream = pool.next(worker_id);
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
        });
    }

    pool
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn get(addr: std::net::SocketAddr) -> String {
        let mut client = TcpStream::connect(addr).unwrap();
        client
            .write_all(b"GET /healthz HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .unwrap();
        let mut out = String::new();
        client.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn answers_sequential_and_concurrent_connections() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let pool = spawn_worker_pool(2);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                pool.submit(stream);
            }
        });
        for _ in 0..3 {
            assert!(get(addr).ends_with("vnu-rs is running"));
        }
        let clients: Vec<_> = (0..8).map(|_| thread::spawn(move || get(addr))).collect();
        for c in clients {
            assert!(c.join().unwrap().ends_with("vnu-rs is running"));
        }
    }
}
