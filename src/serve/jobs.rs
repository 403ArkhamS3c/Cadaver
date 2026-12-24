//! In-memory analysis jobs: upload → background pipeline → event buffer.
//!
//! A job owns the [`crate::loader::sink::EventSink`] output of one real
//! `analyze_with_events` run. Events are buffered so late/reconnecting SSE
//! clients get the full stage history; a `tokio::sync::watch` notifies
//! subscribers of new events without polling.

use crate::serve::sse::WireEvent;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

/// Serialized report document (identical shape to `cadaver report --format json`).
pub type ReportJson = serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Running,
    Done,
    Error,
}

/// Public view of a job (never exposes server paths — §10).
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct JobView {
    pub id: String,
    pub filename: String,
    pub status: JobStatus,
    pub error: Option<String>,
}

struct JobInner {
    filename: String,
    status: JobStatus,
    events: VecDeque<WireEvent>,
    report: Option<ReportJson>,
    error: Option<String>,
}

/// One analysis run. Cheap to clone; state is shared.
#[derive(Clone)]
pub struct Job {
    id: String,
    inner: Arc<Mutex<JobInner>>,
    version: Arc<watch::Sender<u64>>,
    counter: Arc<AtomicU64>,
}

impl Job {
    pub fn new(id: String, filename: String) -> Self {
        let (tx, _rx) = watch::channel(0u64);
        Self {
            id,
            inner: Arc::new(Mutex::new(JobInner {
                filename,
                status: JobStatus::Running,
                events: VecDeque::new(),
                report: None,
                error: None,
            })),
            version: Arc::new(tx),
            counter: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Append one pipeline event and wake SSE subscribers.
    pub fn push_event(&self, event: WireEvent) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.events.push_back(event);
            self.counter.fetch_add(1, Ordering::Relaxed);
            self.version.send_modify(|v| *v += 1);
        }
    }

    /// Mark the job finished with the final report document.
    pub fn finish(&self, report: ReportJson) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.status = JobStatus::Done;
            inner.report = Some(report);
            self.version.send_modify(|v| *v += 1);
        }
    }

    /// Mark the job failed with a user-safe message (already sanitized by
    /// the caller — never a server path).
    pub fn fail(&self, message: String) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.status = JobStatus::Error;
            inner.error = Some(message);
            self.version.send_modify(|v| *v += 1);
        }
    }

    pub fn view(&self) -> JobView {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        JobView {
            id: self.id.clone(),
            filename: inner.filename.clone(),
            status: inner.status,
            error: inner.error.clone(),
        }
    }

    pub fn status(&self) -> JobStatus {
        self.inner
            .lock()
            .map(|i| i.status)
            .unwrap_or(JobStatus::Error)
    }

    pub fn report(&self) -> Option<ReportJson> {
        self.inner
            .lock()
            .ok()
            .and_then(|i| i.report.clone())
    }

    /// Snapshot of buffered events as of now (for SSE replay on connect).
    pub fn replay(&self) -> Vec<WireEvent> {
        self.inner
            .lock()
            .map(|i| i.events.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Receiver for change notifications; current value must be compared
    /// against a local cursor to know *what* is new.
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.version.subscribe()
    }

    /// Monotonic event count — SSE clients keep this as their cursor.
    pub fn event_count(&self) -> u64 {
        self.counter.load(Ordering::Relaxed)
    }
}

/// Thread-safe registry of live jobs (bounded — oldest finished jobs are
/// evicted so a long-lived server cannot grow without limit).
pub struct JobStore {
    jobs: Mutex<std::collections::HashMap<String, Job>>,
}

const MAX_JOBS: usize = 64;

impl JobStore {
    pub fn new() -> Self {
        Self {
            jobs: Mutex::new(std::collections::HashMap::new()),
        }
    }

    pub fn insert(&self, job: Job) {
        if let Ok(mut jobs) = self.jobs.lock() {
            if jobs.len() >= MAX_JOBS {
                // Evict finished jobs first (running jobs must survive).
                let finished: Vec<String> = jobs
                    .iter()
                    .filter(|(_, j)| j.status() != JobStatus::Running)
                    .map(|(k, _)| k.clone())
                    .collect();
                for key in finished {
                    jobs.remove(&key);
                }
                // Still full? Drop oldest insertion order is not tracked —
                // as a last resort clear everything not running.
                if jobs.len() >= MAX_JOBS {
                    jobs.retain(|_, j| j.status() == JobStatus::Running);
                }
            }
            jobs.insert(job.id().to_string(), job);
        }
    }

    pub fn get(&self, id: &str) -> Option<Job> {
        self.jobs.lock().ok()?.get(id).cloned()
    }
}

impl Default for JobStore {
    fn default() -> Self {
        Self::new()
    }
}
