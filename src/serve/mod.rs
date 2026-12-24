//! `cadaver serve` — local web dashboard for the analysis engine.
//!
//! Binds to **127.0.0.1 only**: this is a personal inspection tool, not a
//! network service. The dashboard presents real pipeline output — events
//! come from `analyze_with_events` via [`sse::ChannelSink`], reports are
//! the same documents `cadaver report` renders. Nothing is simulated.
//!
//! Static assets are served from `site/dist` on disk (build the landing
//! page/site first: `cd site && npm run build`).

pub mod api;
pub mod db;
pub mod jobs;
pub mod sse;

use axum::Router;
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ServeOptions {
    pub port: u16,
    pub db_path: PathBuf,
    pub web_root: PathBuf,
}

impl Default for ServeOptions {
    fn default() -> Self {
        Self {
            port: 7331,
            db_path: default_db_path(),
            web_root: PathBuf::from("site/dist"),
        }
    }
}

/// `$XDG_DATA_HOME/cadaver/history.db`, falling back to the platform data
/// dir, then the temp dir — never relative to the analyzed sample.
pub fn default_db_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("cadaver/history.db");
        }
    }
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(appdata).join("cadaver/history.db");
        }
    }
    std::env::temp_dir().join("cadaver-history.db")
}

/// Run the dashboard server until Ctrl-C.
pub async fn run(opts: ServeOptions) -> Result<(), String> {
    if !opts.web_root.join("index.html").exists() {
        return Err(format!(
            "web assets not found at {} — build them first: cd site && npm run build \
             (or pass --web-root <path>)",
            opts.web_root.display()
        ));
    }

    let db = db::Db::open(&opts.db_path)?;
    std::fs::create_dir_all(&opts.web_root)
        .map_err(|e| format!("cannot use web root: {e}"))?;
    let temp_dir = std::env::temp_dir().join("cadaver-serve");
    std::fs::create_dir_all(&temp_dir).map_err(|e| format!("cannot create temp dir: {e}"))?;

    let state = api::AppState {
        jobs: std::sync::Arc::new(jobs::JobStore::new()),
        db: std::sync::Arc::new(db),
        temp_dir,
    };
    let app: Router = api::router(state, opts.web_root.clone());

    // Loopback only — no flag to expose this beyond localhost (§10).
    let addr = SocketAddr::from(([127, 0, 0, 1], opts.port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("cannot bind {addr}: {e}"))?;

    eprintln!("cadaver serve → http://{addr}/dashboard.html");
    eprintln!("  history db : {}", opts.db_path.display());
    eprintln!("  web root   : {}", opts.web_root.display());
    eprintln!("  press Ctrl-C to stop");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| format!("server error: {e}"))
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
