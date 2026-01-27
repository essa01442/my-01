/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! تنفيذ التخزين باستخدام SQLite (Phase 2)
//! SQLite storage implementation

use crate::storage::Storage;
use crate::types::{AdSuppressionState, CountryResult, DailyCounter, FrequencyState};
use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex};

pub struct SqliteStorage {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStorage {
    pub fn new(path: &str) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        storage.init_tables()?;
        Ok(storage)
    }

    fn init_tables(&self) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value TEXT)",
            [],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn set(&self, key: &str, value: String) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO kv (key, value) VALUES (?1, ?2)",
            params![key, value],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT value FROM kv WHERE key = ?1")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query(params![key]).map_err(|e| e.to_string())?;

        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            Ok(Some(row.get(0).map_err(|e| e.to_string())?))
        } else {
            Ok(None)
        }
    }
}

impl Storage for SqliteStorage {
    fn save_daily_counter(&self, counter: &DailyCounter) -> Result<(), String> {
        let json = serde_json::to_string(counter).map_err(|e| e.to_string())?;
        self.set("daily_counter", json)
    }

    fn load_daily_counter(&self) -> Result<Option<DailyCounter>, String> {
        match self.get("daily_counter")? {
            Some(json) => Ok(Some(
                serde_json::from_str(&json).map_err(|e| e.to_string())?,
            )),
            None => Ok(None),
        }
    }

    fn save_frequency_state(&self, state: &FrequencyState) -> Result<(), String> {
        let json = serde_json::to_string(state).map_err(|e| e.to_string())?;
        self.set("frequency_state", json)
    }

    fn load_frequency_state(&self) -> Result<Option<FrequencyState>, String> {
        match self.get("frequency_state")? {
            Some(json) => Ok(Some(
                serde_json::from_str(&json).map_err(|e| e.to_string())?,
            )),
            None => Ok(None),
        }
    }

    fn save_country_result(&self, result: &CountryResult) -> Result<(), String> {
        let json = serde_json::to_string(result).map_err(|e| e.to_string())?;
        self.set("country_result", json)
    }

    fn load_country_result(&self) -> Result<Option<CountryResult>, String> {
        match self.get("country_result")? {
            Some(json) => Ok(Some(
                serde_json::from_str(&json).map_err(|e| e.to_string())?,
            )),
            None => Ok(None),
        }
    }

    fn save_suppression_state(&self, state: &AdSuppressionState) -> Result<(), String> {
        let json = serde_json::to_string(state).map_err(|e| e.to_string())?;
        self.set("suppression_state", json)
    }

    fn load_suppression_state(&self) -> Result<Option<AdSuppressionState>, String> {
        match self.get("suppression_state")? {
            Some(json) => Ok(Some(
                serde_json::from_str(&json).map_err(|e| e.to_string())?,
            )),
            None => Ok(None),
        }
    }

    fn clear_all(&self) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM kv", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
