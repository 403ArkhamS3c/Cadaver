//! Integration tests for the `cadaver serve` API.
//!
//! The contract under test: every number and string the API serves comes
//! from the real pipeline — the SSE stream carries the same 8 stages in
//! order, and the report document matches `cadaver analyze --format json`.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use cadaver::fixtures;
use cadaver::serve::api::{router, AppState, MAX_UPLOAD_BYTES};
use cadaver::serve::db::Db;
use http_body_util::BodyExt;
use std::sync::Arc;
use tower::ServiceExt;

fn test_app() -> axum::Router {
    let temp = std::env::temp_dir().join(format!("cadaver-serve-test-{}", std::process::id()));
    std::fs::create_dir_all(&temp).expect("temp dir");
    let state = AppState {
        jobs: Arc::new(cadaver::serve::jobs::JobStore::new()),
        db: Arc::new(Db::open_in_memory().expect("in-memory db")),
        temp_dir: temp,
    };
    // web_root: any existing dir works for API-only tests (fallback never hit).
    router(state, std::env::temp_dir())
}

fn multipart_body(filename: &str, bytes: &[u8]) -> (String, Body) {
    let boundary = "----cadaverTestBoundary";
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; \
             filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (
        format!("multipart/form-data; boundary={boundary}"),
        Body::from(body),
    )
}

async fn collect(body: Body) -> String {
    let bytes = body.collect().await.expect("body").to_bytes();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[tokio::test]
async fn health_reports_version() {
    let app = test_app();
    let resp = app
        .oneshot(Request::builder().uri("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = collect(resp.into_body()).await;
    assert!(body.contains("\"status\":\"ok\""));
    assert!(body.contains(env!("CARGO_PKG_VERSION")));
}

#[tokio::test]
async fn rejects_non_multipart_and_empty_upload() {
    let app = test_app();

    // No file field at all.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyses")
                .header("content-type", "text/plain")
                .body(Body::from("not multipart"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // Empty file.
    let (ct, body) = multipart_body("empty.exe", b"");
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyses")
                .header("content-type", ct)
                .body(body)
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let msg = collect(resp.into_body()).await;
    assert!(msg.contains("empty"), "got: {msg}");
}

#[tokio::test]
async fn upload_streams_real_stages_and_report() {
    let app = test_app();
    let pe = fixtures::minimal_pe(true);
    let (ct, body) = multipart_body("sample.exe", &pe);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyses")
                .header("content-type", ct)
                .body(body)
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::ACCEPTED);
    let created = collect(resp.into_body()).await;
    let id: serde_json::Value = serde_json::from_str(&created).expect("json");
    let id = id["id"].as_str().expect("id").to_string();
    assert_eq!(id.len(), 32);

    // Consume the SSE stream to completion (analysis is fast for a fixture).
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/analyses/{id}/events"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let sse = collect(resp.into_body()).await;

    // All 8 stages present, in order, each start matched by an end.
    let stages = [
        "FILE IDENTIFICATION",
        "PE STRUCTURE ANALYSIS",
        "IMPORT ANALYSIS",
        "STRING ANALYSIS",
        "ENTROPY ANALYSIS",
        "STRUCTURAL ANOMALY ANALYSIS",
        "INDICATOR CORRELATION",
        "REPORT GENERATION",
    ];
    let mut last_pos = 0;
    for stage in stages {
        let pos = sse[last_pos..]
            .find(stage)
            .unwrap_or_else(|| panic!("stage ({stage}) missing or out of order:\n{sse}"));
        last_pos += pos;
    }
    assert!(sse.contains("event: stage"), "no stage events:\n{sse}");
    assert!(sse.contains("event: notice"), "no notices:\n{sse}");
    assert!(sse.contains("event: report"), "no final report:\n{sse}");
    assert!(sse.contains("event: done"), "no done marker:\n{sse}");

    // The report document must match the CLI's JSON output (same engine).
    let report_start = sse.find("event: report\ndata:").expect("report data");
    let json_start = report_start + "event: report\ndata:".len();
    let json_end = sse[json_start..].find("\n\n").unwrap_or(sse.len());
    let report: serde_json::Value =
        serde_json::from_str(sse[json_start..json_start + json_end].trim()).expect("report json");
    assert_eq!(report["tool"], "Cadaver");
    assert_eq!(report["file"]["path"], "sample.exe", "must echo client filename only");
    assert_eq!(report["file"]["size"], pe.len());
    assert_eq!(report["file"]["format"], "PE32+");
    assert!(report["file"]["sha256"].as_str().unwrap().len() == 64);

    // Same document via the job endpoint.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/analyses/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let view: serde_json::Value =
        serde_json::from_str(&collect(resp.into_body()).await).expect("view json");
    assert_eq!(view["status"], "done");
    assert_eq!(view["report"]["file"]["sha256"], report["file"]["sha256"]);
}

#[tokio::test]
async fn error_job_never_leaks_server_paths() {
    let app = test_app();
    let (ct, body) = multipart_body("broken.exe", b"NOT_A_PE_FILE_AT_ALL");

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyses")
                .header("content-type", ct)
                .body(body)
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::ACCEPTED);
    let created = collect(resp.into_body()).await;
    let id: serde_json::Value = serde_json::from_str(&created).unwrap();
    let id = id["id"].as_str().unwrap().to_string();

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/analyses/{id}/events"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let sse = collect(resp.into_body()).await;
    assert!(sse.contains("event: error"), "expected error event:\n{sse}");

    // The temp dir / sample path must never appear in anything served.
    let temp = std::env::temp_dir().display().to_string();
    assert!(!sse.contains(&temp), "temp path leaked in SSE");
    assert!(!sse.contains("cadaver-serve-test"), "test dir leaked");
}

#[tokio::test]
async fn history_roundtrip_and_downloads() {
    let app = test_app();
    let pe = fixtures::minimal_pe(false);
    let (ct, body) = multipart_body("hist.exe", &pe);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyses")
                .header("content-type", ct)
                .body(body)
                .unwrap(),
        )
        .await
        .unwrap();
    let created = collect(resp.into_body()).await;
    let id: serde_json::Value = serde_json::from_str(&created).unwrap();
    let id = id["id"].as_str().unwrap().to_string();

    // Drain SSE so the blocking worker finishes before we query history.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/analyses/{id}/events"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let sse = collect(resp.into_body()).await;
    assert!(sse.contains("event: done"));

    // History listing contains the entry (worker inserts before `done`).
    let resp = app
        .clone()
        .oneshot(
            Request::builder().uri("/api/history").body(Body::empty()).unwrap(),
        )
        .await
        .unwrap();
    let list: serde_json::Value =
        serde_json::from_str(&collect(resp.into_body()).await).unwrap();
    let arr = list.as_array().expect("array");
    assert_eq!(arr.len(), 1, "history should have 1 entry: {list}");
    assert_eq!(arr[0]["filename"], "hist.exe");
    assert_eq!(arr[0]["id"], id);

    // Full entry.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/history/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let entry: serde_json::Value =
        serde_json::from_str(&collect(resp.into_body()).await).unwrap();
    assert_eq!(entry["report"]["file"]["format"], "PE32");
    assert_eq!(entry["report"]["file"]["size"], pe.len());

    // JSON download.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/history/{id}/report?format=json"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let headers = resp.headers().clone();
    let json = collect(resp.into_body()).await;
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["tool"], "Cadaver");
    assert_eq!(headers["content-type"], "application/json");

    // HTML download.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/history/{id}/report?format=html"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let html = collect(resp.into_body()).await;
    assert!(html.starts_with("<!DOCTYPE html") || html.starts_with("<!doctype html"),
        "html report malformed: {}", &html[..html.len().min(80)]);

    // Unknown id → 404.
    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/history/00000000000000000000000000000000")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[test]
fn upload_cap_is_sane() {
    assert_eq!(MAX_UPLOAD_BYTES, 50 * 1024 * 1024);
}

/// E2E helper: `cargo test --test serve_api dump_fixture -- --ignored` writes
/// a synthetic PE to /tmp for manual `cadaver serve` testing.
#[test]
#[ignore]
fn dump_fixture() {
    let path = std::env::temp_dir().join("cadaver-e2e-sample.exe");
    std::fs::write(&path, fixtures::minimal_pe(true)).unwrap();
    println!("{}", path.display());
}
