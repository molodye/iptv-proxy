use rusqlite::Connection;
use std::sync::Mutex;

pub static DB: Mutex<Option<Connection>> = Mutex::new(None);

pub fn init() -> anyhow::Result<()> {
    let conn = Connection::open("/data/history.db")?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS usage_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            url TEXT NOT NULL,
            status TEXT NOT NULL,
            timestamp INTEGER NOT NULL
        );",
    )?;
    *DB.lock().unwrap() = Some(conn);
    Ok(())
}

pub fn record(url: &str, status: &str) {
    if let Some(conn) = DB.lock().unwrap().as_ref() {
        let _ = conn.execute(
            "INSERT INTO usage_history (url, status, timestamp) VALUES (?1, ?2, ?3)",
            rusqlite::params![url, status, chrono::Utc::now().timestamp()],
        );
    }
}

#[derive(serde::Serialize)]
pub struct HistoryItem {
    pub id: i64,
    pub url: String,
    pub status: String,
    pub timestamp: String,
}

pub fn list_history() -> Vec<HistoryItem> {
    let mut out = Vec::new();
    if let Some(conn) = DB.lock().unwrap().as_ref() {
        let mut stmt = conn
            .prepare("SELECT id,url,status,timestamp FROM usage_history ORDER BY id DESC LIMIT 200")
            .ok();
        if let Some(ref mut stmt) = stmt {
            let rows = stmt.query_map([], |r| {
                Ok(HistoryItem {
                    id: r.get(0)?,
                    url: r.get(1)?,
                    status: r.get(2)?,
                    timestamp: chrono::DateTime::<chrono::Utc>::from_timestamp(r.get::<_, i64>(3)?, 0)
                        .map(|d| d.with_timezone(&chrono::Local).format("%F %T").to_string())
                        .unwrap_or_default(),
                })
            });
            if let Ok(rows) = rows {
                for row in rows.flatten() { out.push(row); }
            }
        }
    }
    out
}
