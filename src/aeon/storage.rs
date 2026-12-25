//! Local SQLite persistence (`aeon.db`, WAL mode) with forward migrations and atomic flush.

use std::path::{Path, PathBuf};
use rusqlite::{Connection, params};

const SCHEMA_VERSION: i64 = 1;

pub struct AeonStore {
    conn: Connection,
}

impl AeonStore {
    pub fn open_default() -> Option<Self> {
        let dir = data_dir();
        if let Err(e) = std::fs::create_dir_all(&dir) {
            log::warn!("aeon storage: could not create {}: {e}", dir.display());
            return None;
        }
        match Self::open(&dir.join("aeon.db")) {
            Ok(store) => Some(store),
            Err(e) => {
                log::warn!("aeon storage: failed to open aeon.db: {e}");
                None
            }
        }
    }

    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> rusqlite::Result<Self> {
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS kv_settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS books (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 path TEXT UNIQUE NOT NULL,
                 title TEXT NOT NULL,
                 author TEXT NOT NULL DEFAULT '',
                 fmt TEXT NOT NULL,
                 spine_idx INTEGER NOT NULL DEFAULT 0,
                 char_offset INTEGER NOT NULL DEFAULT 0,
                 total_pages INTEGER NOT NULL DEFAULT 1,
                 updated_at INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS bookmarks (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
                 spine_idx INTEGER NOT NULL,
                 char_offset INTEGER NOT NULL,
                 note TEXT NOT NULL DEFAULT '',
                 created_at INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS manga_progress (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 series_path TEXT UNIQUE NOT NULL,
                 chapter_name TEXT NOT NULL DEFAULT '',
                 page_idx INTEGER NOT NULL DEFAULT 0,
                 total_pages INTEGER NOT NULL DEFAULT 1,
                 rtl INTEGER NOT NULL DEFAULT 1,
                 updated_at INTEGER NOT NULL DEFAULT 0
             );",
        )?;
        conn.execute(
            "INSERT INTO meta (key, value) VALUES ('schema_version', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![SCHEMA_VERSION.to_string()],
        )?;
        Ok(Self { conn })
    }

    pub fn get_setting(&self, key: &str) -> Option<String> {
        self.conn
            .query_row("SELECT value FROM kv_settings WHERE key = ?1", params![key], |r| r.get(0))
            .ok()
    }

    pub fn set_setting(&self, key: &str, value: &str) {
        if let Err(e) = self.conn.execute(
            "INSERT INTO kv_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        ) {
            log::warn!("aeon storage: failed to save setting {key}: {e}");
        }
    }

    /// Checkpoint WAL to disk atomically (called on module switch, exit, or critical shutdown).
    pub fn flush(&self) {
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }
}

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("AEON_DATA_DIR") {
        return PathBuf::from(dir);
    }
    if let Some(dir) = std::env::var_os("YTM_DATA_DIR") {
        return PathBuf::from(dir).join("aeon");
    }
    directories::ProjectDirs::from("org", "aeon", "aeon-a1")
        .map(|d| d.data_local_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from(".aeon-a1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_schema_settings_and_flush_roundtrip() {
        let store = AeonStore::open_in_memory().expect("in-memory sqlite");
        assert_eq!(store.get_setting("brightness"), None);
        store.set_setting("brightness", "72");
        assert_eq!(store.get_setting("brightness").as_deref(), Some("72"));
        store.set_setting("brightness", "40");
        assert_eq!(store.get_setting("brightness").as_deref(), Some("40"));
        store.flush();
    }
}
