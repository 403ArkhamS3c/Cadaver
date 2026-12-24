//! SQLite-backed analysis history.
//!
//! Stores one row per completed analysis: the original filename (never a
//! server path), file facts, and both report renderings (JSON + HTML)
//! captured at completion time, so history entries can be re-opened and
//! re-downloaded without re-analyzing or re-rendering.

use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

pub struct HistoryEntry {
    pub id: String,
    pub filename: String,
    pub sha256: String,
    pub size: u64,
    pub format: String,
    pub created_at: String,
    pub report_json: String,
    pub report_html: String,
}

/// Everything persisted for one completed analysis. Grouped so [`Db::insert`]
/// stays within clippy's argument budget.
pub struct NewEntry<'a> {
    pub id: &'a str,
    pub filename: &'a str,
    pub sha256: &'a str,
    pub size: u64,
    pub format: &'a str,
    pub report_json: &'a str,
    pub report_html: &'a str,
}

pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create db directory: {e}"))?;
        }
        let conn = Connection::open(path).map_err(|e| format!("cannot open db: {e}"))?;
        Self::init(conn)
    }

    /// In-memory database for tests.
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| format!("cannot open db: {e}"))?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, String> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS analyses (
                id          TEXT PRIMARY KEY,
                filename    TEXT NOT NULL,
                sha256      TEXT NOT NULL,
                size        INTEGER NOT NULL,
                format      TEXT NOT NULL,
                created_at  TEXT NOT NULL,
                report_json TEXT NOT NULL,
                report_html TEXT NOT NULL
            );",
        )
        .map_err(|e| format!("cannot init schema: {e}"))?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Persist a completed analysis. `report_json`/`report_html` are the
    /// exact documents `cadaver report --format json|html` renders.
    pub fn insert(&self, e: NewEntry<'_>) -> Result<(), String> {
        let created_at = chrono_lite_now();
        let conn = self.conn.lock().unwrap_or_else(|x| x.into_inner());
        conn.execute(
            "INSERT OR REPLACE INTO analyses
             (id, filename, sha256, size, format, created_at, report_json, report_html)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                e.id,
                e.filename,
                e.sha256,
                e.size as i64,
                e.format,
                created_at,
                e.report_json,
                e.report_html
            ],
        )
        .map_err(|e| format!("insert failed: {e}"))?;
        Ok(())
    }

    /// List entries newest-first, without the bulky report payload.
    pub fn list(&self, limit: i64) -> Result<Vec<HistorySummary>, String> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn
            .prepare(
                "SELECT id, filename, sha256, size, format, created_at
                 FROM analyses ORDER BY created_at DESC, rowid DESC LIMIT ?1",
            )
            .map_err(|e| format!("query failed: {e}"))?;
        let rows = stmt
            .query_map(params![limit], |row| {
                Ok(HistorySummary {
                    id: row.get(0)?,
                    filename: row.get(1)?,
                    sha256: row.get(2)?,
                    size: row.get::<_, i64>(3)?.max(0) as u64,
                    format: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })
            .map_err(|e| format!("query failed: {e}"))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("row failed: {e}"))
    }

    /// Fetch one full entry (report JSON included).
    pub fn get(&self, id: &str) -> Result<Option<HistoryEntry>, String> {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn
            .prepare(
                "SELECT id, filename, sha256, size, format, created_at, report_json, report_html
                 FROM analyses WHERE id = ?1",
            )
            .map_err(|e| format!("query failed: {e}"))?;
        let mut rows = stmt
            .query_map(params![id], |row| {
                Ok(HistoryEntry {
                    id: row.get(0)?,
                    filename: row.get(1)?,
                    sha256: row.get(2)?,
                    size: row.get::<_, i64>(3)?.max(0) as u64,
                    format: row.get(4)?,
                    created_at: row.get(5)?,
                    report_json: row.get(6)?,
                    report_html: row.get(7)?,
                })
            })
            .map_err(|e| format!("query failed: {e}"))?;
        match rows.next() {
            Some(row) => row.map(Some).map_err(|e| format!("row failed: {e}")),
            None => Ok(None),
        }
    }
}

#[derive(Debug, serde::Serialize)]
pub struct HistorySummary {
    pub id: String,
    pub filename: String,
    pub sha256: String,
    pub size: u64,
    pub format: String,
    pub created_at: String,
}

/// UTC timestamp without pulling a date crate: `YYYY-MM-DD HH:MM:SS`.
fn chrono_lite_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Civil-from-days algorithm (Howard Hinnant), enough for sorting and
    // display; no timezone dependency.
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mon = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mon <= 2 { y + 1 } else { y };
    format!("{y:04}-{mon:02}-{d:02} {h:02}:{m:02}:{s:02}")
}
