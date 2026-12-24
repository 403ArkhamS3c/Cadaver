//! HTTP handlers for `cadaver serve`.
//!
//! Every response is built from real engine output: the SSE stream carries
//! [`AnalysisEvent`]s emitted by `analyze_with_events`, and the report
//! document is the same structure `cadaver report --format json` renders.
//! Server paths never leave this process (§10): the API only ever echoes
//! the original client filename.

use crate::commands::analyze::{analyze_with_events, AnalyzeOptions};
use crate::pe::PeFile;
use crate::reporting::{self, FileMetadata, Report};
use crate::serve::db::{Db, HistorySummary, NewEntry};
use crate::serve::jobs::{Job, JobStatus, JobStore, JobView};
use crate::serve::sse::{ChannelSink, WireEvent};
use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::stream::Stream;
use serde::Deserialize;
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::watch;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

/// Hard cap on uploaded sample size (§11.3: bounded resource use).
pub const MAX_UPLOAD_BYTES: u64 = 50 * 1024 * 1024;

/// Shared server state. Cheap to clone; everything behind Arc/Mutex.
#[derive(Clone)]
pub struct AppState {
    pub jobs: Arc<JobStore>,
    pub db: Arc<Db>,
    pub temp_dir: PathBuf,
}

pub fn router(state: AppState, web_root: PathBuf) -> Router {
    let serve_dir = ServeDir::new(&web_root).fallback(ServeFile::new(web_root.join("index.html")));
    Router::new()
        .route("/api/health", get(get_health))
        .route("/api/analyses", post(post_analysis))
        .route("/api/analyses/{id}", get(get_analysis))
        .route("/api/analyses/{id}/events", get(get_events))
        .route("/api/history", get(get_history))
        .route("/api/history/{id}", get(get_history_entry))
        .route("/api/history/{id}/report", get(get_history_report))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES as usize))
        .layer(CorsLayer::permissive())
        .fallback_service(serve_dir)
        .with_state(state)
}

// --- health -----------------------------------------------------------------

async fn get_health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "name": "cadaver",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

// --- upload + analysis -------------------------------------------------------

#[derive(Deserialize, serde::Serialize)]
struct AnalysisView {
    #[serde(flatten)]
    view: JobView,
    report: Option<serde_json::Value>,
}

async fn post_analysis(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<AnalysisView>), (StatusCode, Json<serde_json::Value>)> {
    // Pull the first file field out of the multipart body.
    let mut uploaded: Option<(String, Vec<u8>)> = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() != Some("file") {
            continue;
        }
        let original = field
            .file_name()
            .map(sanitize_filename)
            .unwrap_or_else(|| "sample.bin".to_string());
        let mut buf: Vec<u8> = Vec::new();
        let mut field = field;
        while let Some(chunk) = field
            .chunk()
            .await
            .map_err(|e| bad_request(format!("upload failed: {e}")))?
        {
            if buf.len() as u64 + chunk.len() as u64 > MAX_UPLOAD_BYTES {
                return Err((
                    StatusCode::PAYLOAD_TOO_LARGE,
                    Json(serde_json::json!({
                        "error": format!("file exceeds {} MB limit",
                                          MAX_UPLOAD_BYTES / (1024 * 1024))
                    })),
                ));
            }
            buf.extend_from_slice(&chunk);
        }
        uploaded = Some((original, buf));
        break;
    }

    let (filename, buf) = uploaded.ok_or_else(|| {
        bad_request("missing \"file\" field in multipart body".to_string())
    })?;
    if buf.is_empty() {
        return Err(bad_request("uploaded file is empty".to_string()));
    }

    // Job id doubles as the temp filename and the history key.
    let id = new_id(&filename, buf.len());
    let temp_path = state.temp_dir.join(format!("{id}.bin"));
    tokio::fs::write(&temp_path, &buf)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": format!("cannot store upload: {e}") }))))?;

    let job = Job::new(id.clone(), filename.clone());
    let view = AnalysisView {
        view: job.view(),
        report: None,
    };
    state.jobs.insert(job.clone());

    let worker_state = state.clone();
    let worker_path = temp_path.clone();
    tokio::task::spawn_blocking(move || run_analysis(worker_state, job, worker_path, filename));

    Ok((StatusCode::ACCEPTED, Json(view)))
}

/// Blocking worker: run the real pipeline, assemble the report, persist
/// history, then clean up the temp file. Never blocks the async runtime.
fn run_analysis(state: AppState, job: Job, temp_path: PathBuf, filename: String) {
    let opts = AnalyzeOptions {
        include_sections: true, // dashboard shows the entropy table
        ..AnalyzeOptions::default()
    };
    let mut sink = ChannelSink::new(job.clone());
    let result = analyze_with_events(&temp_path, &opts, &mut sink);

    let outcome = result.and_then(|analysis| assemble_report(&temp_path, &filename, analysis));

    // Always remove the sample — success or failure.
    let _ = std::fs::remove_file(&temp_path);

    match outcome {
        Ok((report, json_str, sha256, size, format)) => {
            // Render HTML once at completion; downloads serve it verbatim.
            let mut html = Vec::new();
            let html_str = match reporting::render(
                &report,
                crate::cli::OutputFormat::Html,
                &mut html,
            ) {
                Ok(()) => String::from_utf8_lossy(&html).into_owned(),
                Err(e) => {
                    tracing::warn!("html report render failed: {e}");
                    String::new()
                }
            };
            if let Err(e) = state.db.insert(NewEntry {
                id: job.id(),
                filename: &filename,
                sha256: &sha256,
                size,
                format: &format,
                report_json: &json_str,
                report_html: &html_str,
            }) {
                tracing::warn!("history insert failed: {e}");
            }
            job.finish(
                serde_json::from_str(&json_str)
                    .unwrap_or_else(|_| serde_json::json!({ "error": "report serialize" })),
            );
        }
        Err(msg) => {
            // The engine's error strings may quote the temp path — swap it
            // for the client's filename so no server path leaks (§10).
            let safe = msg
                .replace(&temp_path.display().to_string(), &filename)
                .replace(
                    &state.temp_dir.display().to_string(),
                    "",
                );
            job.fail(safe);
        }
    }
}

/// Build the full report document from a completed pipeline run. Mirrors
/// `run_with_options`: the pipeline's correlated findings win over a second
/// analysis pass; file facts come from one fresh read + parse.
fn assemble_report(
    temp_path: &std::path::Path,
    filename: &str,
    analysis: crate::analysis::indicators::AnalysisReport,
) -> Result<(Report, String, String, u64, String), String> {
    let buf = std::fs::read(temp_path).map_err(|e| format!("cannot re-read sample: {e}"))?;
    let sha256 = crate::sha256_hex(&buf);
    let size = buf.len() as u64;
    let pe = PeFile::parse(&buf).map_err(|e| format!("parse failed: {e}"))?;
    let format = pe.format_name().to_string();
    let report = Report {
        tool: "Cadaver".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        file: FileMetadata {
            // Filename only — never the temp path (§10).
            path: filename.to_string(),
            size: size as usize,
            sha256: sha256.clone(),
            format: format.clone(),
            machine: pe.coff.machine_name().to_string(),
            sections: pe.sections.len(),
            entry_point: format!("{:#010x}", pe.optional.address_of_entry_point),
        },
        analysis,
    };
    let json = serde_json::to_string_pretty(&report)
        .map_err(|e| format!("report serialize failed: {e}"))?;
    Ok((report, json, sha256, size, format))
}

fn bad_request(error: String) -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": error })))
}

/// Strip any directory component and control characters from a client-supplied name.
fn sanitize_filename(name: &str) -> String {
    let base = std::path::Path::new(name)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "sample.bin".to_string());
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && *c != '"' && *c != '/')
        .take(128)
        .collect();
    if cleaned.trim().is_empty() {
        "sample.bin".to_string()
    } else {
        cleaned
    }
}

/// Deterministic-per-upload id: sha256(nanos + name + size), first 32 hex chars.
fn new_id(filename: &str, size: usize) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    crate::sha256_hex(format!("{nanos}:{filename}:{size}").as_bytes())[..32].to_string()
}

// --- job inspection -----------------------------------------------------------

async fn get_analysis(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<AnalysisView>, StatusCode> {
    let job = state.jobs.get(&id).ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(AnalysisView {
        view: job.view(),
        report: job.report(),
    }))
}

// --- SSE event stream ----------------------------------------------------------

async fn get_events(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    let job = state.jobs.get(&id).ok_or(StatusCode::NOT_FOUND)?;
    let stream = job_event_stream(job);
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

/// Replays buffered pipeline events, then follows the job to completion and
/// terminates with a `report` (or `error`) event plus a final `done`.
fn job_event_stream(
    job: Job,
) -> impl Stream<Item = Result<Event, Infallible>> {
    let rx = job.subscribe();
    futures::stream::unfold(
        StreamState {
            job,
            rx,
            cursor: 0,
            phase: Phase::Replay,
        },
        |mut st| async move {
            loop {
                match st.phase {
                    Phase::Replay => {
                        let events = st.job.replay();
                        if st.cursor < events.len() {
                            let ev = events[st.cursor].clone();
                            st.cursor += 1;
                            return Some((Ok(wire_event(&ev)), st));
                        }
                        // Buffer drained — wait for more or completion.
                        st.phase = Phase::Following;
                    }
                    Phase::Following => match st.job.status() {
                        JobStatus::Running => {
                            if st.rx.changed().await.is_err() {
                                // Sender dropped without finishing — end cleanly.
                                return Some((Ok(done_event()), st));
                            }
                            st.phase = Phase::Replay;
                        }
                        JobStatus::Done => {
                            st.phase = Phase::Finishing;
                        }
                        JobStatus::Error => {
                            st.phase = Phase::Failed;
                        }
                    },
                    Phase::Finishing => {
                        st.phase = Phase::EmitDone;
                        let data = st
                            .job
                            .report()
                            .map(|r| r.to_string())
                            .unwrap_or_else(|| "{}".to_string());
                        return Some((Ok(Event::default().event("report").data(data)), st));
                    }
                    Phase::Failed => {
                        st.phase = Phase::EmitDone;
                        let msg = st
                            .job
                            .view()
                            .error
                            .unwrap_or_else(|| "analysis failed".to_string());
                        let data = serde_json::json!({ "error": msg }).to_string();
                        return Some((Ok(Event::default().event("error").data(data)), st));
                    }
                    Phase::EmitDone => {
                        st.phase = Phase::End;
                        return Some((Ok(done_event()), st));
                    }
                    Phase::End => {
                        // Stream complete — terminate.
                        return None;
                    }
                }
            }
        },
    )
}

enum Phase {
    Replay,
    Following,
    Finishing,
    Failed,
    EmitDone,
    End,
}

struct StreamState {
    job: Job,
    rx: watch::Receiver<u64>,
    cursor: usize,
    phase: Phase,
}

fn wire_event(ev: &WireEvent) -> Event {
    let data = serde_json::to_string(ev).unwrap_or_else(|_| "{}".to_string());
    Event::default().event(ev.event_name()).data(data)
}

fn done_event() -> Event {
    Event::default().event("done").data("{}")
}

// --- history -------------------------------------------------------------------

#[derive(Deserialize)]
struct HistoryQuery {
    limit: Option<i64>,
}

async fn get_history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> Result<Json<Vec<HistorySummary>>, (StatusCode, Json<serde_json::Value>)> {
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    state
        .db
        .list(limit)
        .map(Json)
        .map_err(db_error)
}

async fn get_history_entry(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let entry = state.db.get(&id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let entry = entry.ok_or(StatusCode::NOT_FOUND)?;
    let report: serde_json::Value =
        serde_json::from_str(&entry.report_json).unwrap_or(serde_json::Value::Null);
    Ok(Json(serde_json::json!({
        "id": entry.id,
        "filename": entry.filename,
        "sha256": entry.sha256,
        "size": entry.size,
        "format": entry.format,
        "created_at": entry.created_at,
        "report": report,
    })))
}

#[derive(Deserialize)]
struct ReportQuery {
    /// `json` (default) or `html`
    format: Option<String>,
}

async fn get_history_report(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<ReportQuery>,
    headers: HeaderMap,
) -> Result<(HeaderMap, Vec<u8>), StatusCode> {
    let entry = state
        .db
        .get(&id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let want_html = q.format.as_deref() == Some("html");
    let mut out = HeaderMap::new();
    let ext = if want_html { "html" } else { "json" };
    let mime = if want_html { "text/html" } else { "application/json" };
    out.insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_str(mime).unwrap(),
    );
    // Only offer as attachment when the client did not ask to navigate.
    let sec_fetch_dest = axum::http::HeaderName::from_static("sec-fetch-dest");
    let inline = headers
        .get(sec_fetch_dest)
        .and_then(|v| v.to_str().ok())
        .map(|v| v == "document")
        .unwrap_or(false);
    if !inline {
        let safe = sanitize_filename(&entry.filename);
        let value = format!("attachment; filename=\"{safe}.{ext}\"");
        if let Ok(hv) = header::HeaderValue::from_str(&value) {
            out.insert(header::CONTENT_DISPOSITION, hv);
        }
    }

    if want_html {
        // HTML captured at completion time — served verbatim.
        if entry.report_html.is_empty() {
            return Err(StatusCode::NOT_FOUND);
        }
        Ok((out, entry.report_html.into_bytes()))
    } else {
        Ok((out, entry.report_json.into_bytes()))
    }
}

fn db_error(e: String) -> (StatusCode, Json<serde_json::Value>) {
    tracing::warn!("db error: {e}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(serde_json::json!({ "error": "history unavailable" })),
    )
}
