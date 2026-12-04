use super::dispatch::handle_connection;
use std::collections::VecDeque;
use std::net::TcpStream;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;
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
    /// once it is idle. With `on_idle`, the worker calls it once when it has been
    /// idle that long. It stays idle meanwhile: a connection handed to it then
    /// waits until the call returns.
    fn next(&self, worker: usize, mut on_idle: Option<(Duration, &mut dyn FnMut())>) -> TcpStream {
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
            if let Some((after, call)) = on_idle.take() {
                let (guard, waited) = self.handed[worker]
                    .wait_timeout_while(state, after, |s| s.slots[worker].is_none())
                    .unwrap_or_else(PoisonError::into_inner);
                state = guard;
                if waited.timed_out() {
                    drop(state);
                    call();
                    state = self.lock();
                }
                continue;
            }
            state = self.handed[worker]
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// How long a worker waits idle before it drops its engine's caches:
/// `VNU_IDLE_RESET_SECS`, 30 by default; 0 keeps them.
fn idle_reset_after() -> Option<Duration> {
    let secs = match std::env::var("VNU_IDLE_RESET_SECS") {
        Ok(value) => value.trim().parse().unwrap_or_else(|_| {
            eprintln!(
                "Ignoring VNU_IDLE_RESET_SECS={:?}: not a whole number",
                value
            );
            DEFAULT_IDLE_RESET_SECS
        }),
        Err(_) => DEFAULT_IDLE_RESET_SECS,
    };
    (secs > 0).then(|| Duration::from_secs(secs))
}

const DEFAULT_IDLE_RESET_SECS: u64 = 30;

/// Gives the memory the calling thread freed back to the OS.
fn return_freed_memory() {
    // SAFETY: mi_collect takes no pointers; it only frees mimalloc's own unused memory.
    unsafe { libmimalloc_sys::mi_collect(true) }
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

    let idle_reset = idle_reset_after();
    for worker_id in 0..worker_count {
        let pool = Arc::clone(&pool);
        thread::spawn(move || {
            let mut engine = ValidatorEngine::default();
            let mut line_buf = String::with_capacity(1024);
            let mut body_buf = Vec::with_capacity(16 * 1024);
            let mut resp_buf = Vec::with_capacity(16 * 1024);

            loop {
                // Idle: drop the schema memos and the buffers a big page grew.
                let mut release = || {
                    engine = ValidatorEngine::default();
                    line_buf = String::with_capacity(1024);
                    body_buf = Vec::with_capacity(16 * 1024);
                    resp_buf = Vec::with_capacity(16 * 1024);
                    return_freed_memory();
                };
                let on_idle = idle_reset.map(|after| (after, &mut release as &mut dyn FnMut()));
                let stream = pool.next(worker_id, on_idle);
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
    fn idle_worker_calls_on_idle_once_and_still_gets_connections() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let pool = Arc::new(WorkerPool {
            state: Mutex::new(PoolState {
                queue: VecDeque::new(),
                idle: Vec::new(),
                slots: vec![None],
            }),
            handed: vec![Condvar::new()],
            room: Condvar::new(),
            capacity: 1,
        });
        let submitter = Arc::clone(&pool);
        let client = thread::spawn(move || {
            thread::sleep(std::time::Duration::from_millis(200));
            let _client = TcpStream::connect(addr).unwrap();
            let (stream, _) = listener.accept().unwrap();
            submitter.submit(stream);
        });
        let mut calls = 0;
        let mut on_idle = || calls += 1;
        pool.next(0, Some((Duration::from_millis(20), &mut on_idle)));
        client.join().unwrap();
        assert_eq!(calls, 1);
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
