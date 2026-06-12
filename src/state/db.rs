use std::path::PathBuf;

use anyhow::Result;
use chrono::{DateTime, Utc};

use crate::github::events::GhEvent;

pub struct Database {
    conn: rusqlite::Connection,
}

impl Database {
    pub fn db_path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("gh-monitor2")
            .join("events.db")
    }

    pub fn open_default() -> Result<Self> {
        let path = Self::db_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let db = Self::open(path.to_str().unwrap_or("."))?;
        db.init()?;
        Ok(db)
    }

    pub fn open(path: &str) -> Result<Self> {
        let conn = rusqlite::Connection::open(path)?;
        Ok(Self { conn })
    }

    pub fn init(&self) -> Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY,
                event_type TEXT NOT NULL,
                repo TEXT NOT NULL,
                actor TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                url TEXT,
                raw_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS seen_event_ids (
                id INTEGER PRIMARY KEY,
                github_event_id TEXT UNIQUE NOT NULL
            );
            CREATE TABLE IF NOT EXISTS config (
                key TEXT PRIMARY KEY,
                value TEXT
            );",
        )?;
        Ok(())
    }

    pub fn save_event(&self, event: &GhEvent) -> Result<()> {
        let event_type = format!("{:?}", event.event_type);
        let timestamp = event.timestamp.to_rfc3339();
        let raw_json = serde_json::to_string(event)?;
        self.conn.execute(
            "INSERT INTO events (event_type, repo, actor, timestamp, url, raw_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![event_type, event.repo, event.actor, timestamp, event.url, raw_json],
        )?;
        Ok(())
    }

    pub fn save_events(&self, events: &[GhEvent]) -> Result<()> {
        for event in events {
            self.save_event(event)?;
        }
        Ok(())
    }

    pub fn load_recent_events(&self, since: DateTime<Utc>) -> Result<Vec<GhEvent>> {
        let since_str = since.to_rfc3339();
        let mut stmt = self
            .conn
            .prepare("SELECT raw_json FROM events WHERE timestamp >= ?1 ORDER BY timestamp DESC")?;
        let rows = stmt.query_map([since_str], |row| {
            let raw: String = row.get(0)?;
            Ok(raw)
        })?;
        let mut events = Vec::new();
        for row in rows {
            let raw = row?;
            if let Ok(ev) = serde_json::from_str::<GhEvent>(&raw) {
                events.push(ev);
            }
        }
        Ok(events)
    }

    pub fn has_seen_event(&self, github_event_id: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM seen_event_ids WHERE github_event_id = ?1",
            [github_event_id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn mark_event_seen(&self, github_event_id: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO seen_event_ids (github_event_id) VALUES (?1)",
            [github_event_id],
        )?;
        Ok(())
    }

    pub fn prune_old_events(&self, before: DateTime<Utc>) -> Result<usize> {
        let before_str = before.to_rfc3339();
        let count = self
            .conn
            .execute("DELETE FROM events WHERE timestamp < ?1", [before_str])?;
        Ok(count)
    }

    pub fn save_config(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO config (key, value) VALUES (?1, ?2)",
            rusqlite::params![key, value],
        )?;
        Ok(())
    }

    pub fn load_config(&self, key: &str) -> Result<Option<String>> {
        let result = self
            .conn
            .query_row("SELECT value FROM config WHERE key = ?1", [key], |row| {
                row.get::<_, String>(0)
            });
        match result {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}
