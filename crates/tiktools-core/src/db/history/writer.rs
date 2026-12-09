//! Async owner for live history writes: one bounded channel, one
//! dedicated worker thread, one SQLite connection.
//!
//! This mirrors the analytics writer's shape (tokio `mpsc` consumed
//! from a `std` thread, batch transactions, atomic counters,
//! flush/shutdown lifecycle) but is deliberately simpler: history is
//! best-effort diagnostics, so a failed batch is counted and dropped
//! instead of journaled for crash recovery, and a full channel drops
//! (and counts) the record instead of applying backpressure.
//!
//! The tokio `mpsc::Receiver` has no blocking-with-timeout receive
//! usable from a plain thread, so — like the analytics writer — the
//! worker polls `try_recv` with short sleeps. Batch collection waits
//! at most [`BATCH_DEADLINE`] after the first record of a batch.

use std::collections::BTreeSet;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};

use tokio::sync::{mpsc, watch};

use super::{ensure_history_schema, write, HistoryEventRecord, WriterDiagnostics};
use crate::db::DatabaseManager;

const CAPACITY: usize = 2048;
const BATCH_SIZE: usize = 128;
const BATCH_DEADLINE: Duration = Duration::from_millis(100);
const JOIN_DEADLINE: Duration = Duration::from_secs(15);
const JOIN_POLL: Duration = Duration::from_millis(5);
const IDLE_POLL: Duration = Duration::from_millis(5);
const BATCH_POLL: Duration = Duration::from_millis(5);
const FLUSH_POLL: Duration = Duration::from_millis(10);

#[derive(Default)]
struct Counters {
    /// Accepted records not yet written or failed.
    pending: AtomicU64,
    /// Total rows actually inserted (duplicates excluded).
    written: AtomicU64,
    batches: AtomicU64,
    failures: AtomicU64,
    dropped: AtomicU64,
    ready: AtomicBool,
}

/// Bounded live-history writer. Cloning-free (`&self` submission) so it
/// can live behind an `Arc` in the database layer; the worker thread
/// owns the only SQLite connection and retains no `DatabaseManager`
/// after opening it.
pub struct LiveHistoryWriter {
    sender: mpsc::Sender<HistoryEventRecord>,
    ready: watch::Receiver<bool>,
    stop: Arc<AtomicBool>,
    counters: Arc<Counters>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl LiveHistoryWriter {
    /// Spawns the `tiktools-live-history` worker thread. The worker
    /// opens (creating if needed) the database at
    /// `db.live_history_path()` and applies the history schema. If
    /// opening fails the worker sets `ready` to false and exits;
    /// submissions then fail with `"live history writer unavailable"`
    /// instead of panicking the constructor.
    pub(crate) fn new(db: Arc<DatabaseManager>) -> Self {
        let (sender, receiver) = mpsc::channel(CAPACITY);
        let (ready_tx, ready) = watch::channel(false);
        let stop = Arc::new(AtomicBool::new(false));
        let counters = Arc::new(Counters::default());
        let worker_stop = Arc::clone(&stop);
        let worker_counters = Arc::clone(&counters);
        let spawned = std::thread::Builder::new()
            .name("tiktools-live-history".into())
            .spawn(move || {
                run_writer(db, receiver, ready_tx, worker_stop, worker_counters);
            });
        let worker = match spawned {
            Ok(handle) => Some(handle),
            Err(_) => {
                counters.failures.fetch_add(1, Ordering::Relaxed);
                None
            }
        };
        Self {
            sender,
            ready,
            stop,
            counters,
            worker: Mutex::new(worker),
        }
    }

    /// Point-in-time counters; see [`WriterDiagnostics`].
    pub fn diagnostics(&self) -> WriterDiagnostics {
        WriterDiagnostics {
            queued: self.counters.pending.load(Ordering::Acquire),
            written: self.counters.written.load(Ordering::Acquire),
            batches: self.counters.batches.load(Ordering::Acquire),
            failures: self.counters.failures.load(Ordering::Acquire),
            dropped: self.counters.dropped.load(Ordering::Relaxed),
            ready: self.counters.ready.load(Ordering::Acquire),
        }
    }

    /// Synchronous non-blocking submission for the serialized event
    /// publication path, which cannot await. Unlike [`Self::submit`]
    /// it does not wait for readiness: the channel itself is the
    /// startup buffer. A full channel drops and counts the record;
    /// a closed one (worker gone) is an error.
    pub(crate) fn try_submit(&self, record: HistoryEventRecord) -> Result<(), String> {
        if self.stop.load(Ordering::Acquire) {
            return Err("live history writer stopped".into());
        }
        self.counters.pending.fetch_add(1, Ordering::AcqRel);
        match self.sender.try_send(record) {
            Ok(()) => Ok(()),
            Err(mpsc::error::TrySendError::Full(_)) => {
                self.counters.pending.fetch_sub(1, Ordering::AcqRel);
                self.counters.dropped.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            Err(mpsc::error::TrySendError::Closed(_)) => {
                self.counters.pending.fetch_sub(1, Ordering::AcqRel);
                self.counters.dropped.fetch_add(1, Ordering::Relaxed);
                if self.stop.load(Ordering::Acquire) {
                    Err("live history writer stopped".into())
                } else {
                    Err("live history writer unavailable".into())
                }
            }
        }
    }

    /// Offers one record to the worker without blocking on a full
    /// channel: when the channel is full the record is dropped,
    /// `dropped` is incremented, and `Ok(())` is returned — history is
    /// best-effort diagnostics, so loss is counted, never fatal. Once
    /// the writer is stopped this returns `Err`; if the worker could
    /// not open its database it returns
    /// `Err("live history writer unavailable")`.
    #[allow(dead_code)]
    pub async fn submit(&self, record: HistoryEventRecord) -> Result<(), String> {
        if self.stop.load(Ordering::Acquire) {
            return Err("live history writer stopped".into());
        }
        let mut ready = self.ready.clone();
        while !*ready.borrow_and_update() {
            ready
                .changed()
                .await
                .map_err(|_| "live history writer unavailable".to_owned())?;
        }
        if self.stop.load(Ordering::Acquire) {
            return Err("live history writer stopped".into());
        }
        // Increment before sending: the worker decrements per record
        // it processes, and `flush` must never observe zero while an
        // accepted record is still in flight.
        self.counters.pending.fetch_add(1, Ordering::AcqRel);
        match self.sender.try_send(record) {
            Ok(()) => Ok(()),
            Err(mpsc::error::TrySendError::Full(_)) => {
                self.counters.pending.fetch_sub(1, Ordering::AcqRel);
                self.counters.dropped.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            Err(mpsc::error::TrySendError::Closed(_)) => {
                self.counters.pending.fetch_sub(1, Ordering::AcqRel);
                if self.stop.load(Ordering::Acquire) {
                    Err("live history writer stopped".into())
                } else {
                    Err("live history writer unavailable".into())
                }
            }
        }
    }

    /// Waits until every accepted record has been written (or failed)
    /// or `deadline` elapses, in which case an `Err` is returned and
    /// the writer retains its pending records.
    pub async fn flush(&self, deadline: Duration) -> Result<(), String> {
        let start = Instant::now();
        while self.counters.pending.load(Ordering::Acquire) != 0 {
            if start.elapsed() >= deadline {
                return Err(
                    "live history flush deadline exceeded; writer retains pending records".into(),
                );
            }
            tokio::time::sleep(FLUSH_POLL).await;
        }
        Ok(())
    }

    /// Sets the stop flag and joins the worker with a 15-second
    /// deadline. The worker closes the receiver and drains every
    /// queued record before exiting, so a `true` return means all
    /// accepted records were processed. Returns `false` if the join
    /// deadline expired or the worker panicked; unprocessed records
    /// may then remain only in memory (never journaled).
    pub async fn shutdown(&self) -> bool {
        self.stop.store(true, Ordering::Release);
        let worker = take_worker(&self.worker);
        let Some(worker) = worker else {
            return true;
        };
        match tokio::task::spawn_blocking(move || {
            let started = Instant::now();
            while !worker.is_finished() {
                if started.elapsed() >= JOIN_DEADLINE {
                    return Err("join deadline expired");
                }
                std::thread::sleep(JOIN_POLL);
            }
            worker.join().map_err(|_| "worker panicked")
        })
        .await
        {
            Ok(Ok(())) => true,
            Ok(Err(_)) => false,
            Err(_) => false,
        }
    }
}

impl Drop for LiveHistoryWriter {
    /// Signals the worker to drain and exit. Dropping detaches the
    /// thread: the worker observes the stop flag, closes the
    /// receiver, writes whatever is still queued, and then exits.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

/// Takes the worker handle out of its mutex, recovering the slot if a
/// previous holder panicked while holding it.
fn take_worker(
    worker: &Mutex<Option<std::thread::JoinHandle<()>>>,
) -> Option<std::thread::JoinHandle<()>> {
    match worker.lock() {
        Ok(mut guard) => guard.take(),
        Err(poisoned) => poisoned.into_inner().take(),
    }
}

/// Opens the history database and applies the (idempotent) schema, so
/// fresh, empty, and existing files all end up ready to insert. WAL
/// lets `live.history` readers observe committed rows while a batch
/// transaction is in flight instead of blocking on the writer.
fn open_connection(db: &DatabaseManager) -> Result<rusqlite::Connection, rusqlite::Error> {
    let connection = rusqlite::Connection::open(db.live_history_path())?;
    connection.busy_timeout(Duration::from_secs(2))?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    ensure_history_schema(&connection)?;
    Ok(connection)
}

/// Commits one batch: insert all records, then enforce retention for
/// the distinct `(creator, kind)` pairs present in the batch.
/// Returns the number of rows actually inserted.
fn process_batch(
    connection: &mut rusqlite::Connection,
    records: &[HistoryEventRecord],
) -> Result<usize, rusqlite::Error> {
    let touched: Vec<(String, String)> = records
        .iter()
        .map(|record| (record.creator.clone(), record.kind.clone()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let transaction = connection.transaction()?;
    let inserted = write::insert_batch(&transaction, records)?;
    write::enforce_retention(&transaction, &touched)?;
    transaction.commit()?;
    Ok(inserted)
}

fn run_writer(
    db: Arc<DatabaseManager>,
    mut receiver: mpsc::Receiver<HistoryEventRecord>,
    ready: watch::Sender<bool>,
    stop: Arc<AtomicBool>,
    counters: Arc<Counters>,
) {
    let mut connection = match open_connection(&db) {
        Ok(connection) => connection,
        Err(_) => {
            // Graceful degradation: ready stays false, the watch
            // sender drops with this frame, and submissions fail
            // with "live history writer unavailable".
            counters.failures.fetch_add(1, Ordering::Relaxed);
            counters.ready.store(false, Ordering::Release);
            return;
        }
    };
    counters.ready.store(true, Ordering::Release);
    let _ = ready.send(true);

    let mut stopping = false;
    loop {
        if stop.load(Ordering::Acquire) && !stopping {
            // Closing the receiver rejects new sends while leaving
            // already-queued records receivable, so the drain below
            // cannot lose a record accepted before the stop.
            receiver.close();
            stopping = true;
        }
        let first = loop {
            match receiver.try_recv() {
                Ok(record) => break record,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    counters.ready.store(false, Ordering::Release);
                    return;
                }
                Err(mpsc::error::TryRecvError::Empty) => {
                    if stopping {
                        counters.ready.store(false, Ordering::Release);
                        return;
                    }
                    if stop.load(Ordering::Acquire) {
                        receiver.close();
                        stopping = true;
                        continue;
                    }
                    std::thread::sleep(IDLE_POLL);
                }
            }
        };

        // Collect up to BATCH_SIZE records, waiting no longer than
        // BATCH_DEADLINE measured from the first record. While
        // stopping we never wait: anything still queued is picked up
        // by the next outer iteration instead.
        let mut records = vec![first];
        let batch_started = Instant::now();
        while records.len() < BATCH_SIZE {
            match receiver.try_recv() {
                Ok(record) => records.push(record),
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    stopping = true;
                    break;
                }
                Err(mpsc::error::TryRecvError::Empty) => {
                    if stopping {
                        break;
                    }
                    if stop.load(Ordering::Acquire) {
                        receiver.close();
                        stopping = true;
                        break;
                    }
                    let elapsed = batch_started.elapsed();
                    if elapsed >= BATCH_DEADLINE {
                        break;
                    }
                    std::thread::sleep(BATCH_POLL.min(BATCH_DEADLINE.saturating_sub(elapsed)));
                }
            }
        }

        let batch_len = records.len() as u64;
        match process_batch(&mut connection, &records) {
            Ok(inserted) => {
                counters
                    .written
                    .fetch_add(inserted as u64, Ordering::Relaxed);
                counters.batches.fetch_add(1, Ordering::Relaxed);
            }
            Err(_) => {
                // No journal by design: a failed batch is counted
                // and dropped rather than retried forever. The
                // busy_timeout absorbs ordinary lock contention.
                counters.failures.fetch_add(1, Ordering::Relaxed);
            }
        }
        counters.pending.fetch_sub(batch_len, Ordering::AcqRel);
    }
}
