/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! تخزين SQLite
//! SQLite storage implementation

use super::{Storage, StorageError};
use crate::types::{CountryResult, DailyCounter, FrequencyState};
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

/// تخزين SQLite
pub struct SqliteStorage {
    conn: Mutex<Connection>,
}

impl SqliteStorage {
    /// إنشاء تخزين SQLite جديد
    pub fn new(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let conn = Connection::open(path).map_err(|e| StorageError::WriteError(e.to_string()))?;

        let storage = Self {
            conn: Mutex::new(conn),
        };

        storage.init_tables()?;
        Ok(storage)
    }

    /// إنشاء تخزين في الذاكرة
    pub fn in_memory() -> Result<Self, StorageError> {
        let conn =
            Connection::open_in_memory().map_err(|e| StorageError::WriteError(e.to_string()))?;

        let storage = Self {
            conn: Mutex::new(conn),
        };

        storage.init_tables()?;
        Ok(storage)
    }

    fn init_tables(&self) -> Result<(), StorageError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| StorageError::WriteError(e.to_string()))?;

        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS kv_store (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );
            "#,
        )
        .map_err(|e| StorageError::WriteError(e.to_string()))?;

        Ok(())
    }

    fn get_value(&self, key: &str) -> Result<Option<String>, StorageError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| StorageError::ReadError(e.to_string()))?;

        let mut stmt = conn
            .prepare("SELECT value FROM kv_store WHERE key = ?1")
            .map_err(|e| StorageError::ReadError(e.to_string()))?;

        let result: Result<String, _> = stmt.query_row(params![key], |row| row.get(0));

        match result {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(StorageError::ReadError(e.to_string())),
        }
    }

    fn set_value(&self, key: &str, value: &str) -> Result<(), StorageError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| StorageError::WriteError(e.to_string()))?;

        let now = chrono::Utc::now().timestamp();

        conn.execute(
            "INSERT OR REPLACE INTO kv_store (key, value, updated_at) VALUES (?1, ?2, ?3)",
            params![key, value, now],
        )
        .map_err(|e| StorageError::WriteError(e.to_string()))?;

        Ok(())
    }

    fn delete_value(&self, key: &str) -> Result<(), StorageError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| StorageError::WriteError(e.to_string()))?;

        conn.execute("DELETE FROM kv_store WHERE key = ?1", params![key])
            .map_err(|e| StorageError::WriteError(e.to_string()))?;

        Ok(())
    }
}

impl Storage for SqliteStorage {
    fn save_daily_counter(&self, counter: &DailyCounter) -> Result<(), StorageError> {
        let json = serde_json::to_string(counter)
            .map_err(|e| StorageError::SerializationError(e.to_string()))?;
        self.set_value("daily_counter", &json)
    }

    fn load_daily_counter(&self) -> Result<Option<DailyCounter>, StorageError> {
        match self.get_value("daily_counter")? {
            Some(json) => {
                let counter = serde_json::from_str(&json)
                    .map_err(|e| StorageError::SerializationError(e.to_string()))?;
                Ok(Some(counter))
            }
            None => Ok(None),
        }
    }

    fn save_country_result(&self, result: &CountryResult) -> Result<(), StorageError> {
        let json = serde_json::to_string(result)
            .map_err(|e| StorageError::SerializationError(e.to_string()))?;
        self.set_value("country_result", &json)
    }

    fn load_country_result(&self) -> Result<Option<CountryResult>, StorageError> {
        match self.get_value("country_result")? {
            Some(json) => {
                let result = serde_json::from_str(&json)
                    .map_err(|e| StorageError::SerializationError(e.to_string()))?;
                Ok(Some(result))
            }
            None => Ok(None),
        }
    }

    fn save_frequency_state(&self, state: &FrequencyState) -> Result<(), StorageError> {
        let json = serde_json::to_string(state)
            .map_err(|e| StorageError::SerializationError(e.to_string()))?;
        self.set_value("frequency_state", &json)
    }

    fn load_frequency_state(&self) -> Result<Option<FrequencyState>, StorageError> {
        match self.get_value("frequency_state")? {
            Some(json) => {
                let state = serde_json::from_str(&json)
                    .map_err(|e| StorageError::SerializationError(e.to_string()))?;
                Ok(Some(state))
            }
            None => Ok(None),
        }
    }

    fn clear_all(&self) -> Result<(), StorageError> {
        self.delete_value("daily_counter")?;
        self.delete_value("country_result")?;
        self.delete_value("frequency_state")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_sqlite_storage_daily_counter() {
        let storage = SqliteStorage::in_memory().unwrap();

        let mut counter = DailyCounter::default();
        counter.increment();
        counter.increment();

        storage.save_daily_counter(&counter).unwrap();

        let loaded = storage.load_daily_counter().unwrap().unwrap();
        assert_eq!(loaded.count, 2);
    }

    #[test]
    fn test_sqlite_storage_country_result() {
        use crate::types::CountrySource;

        let storage = SqliteStorage::in_memory().unwrap();

        let result = CountryResult {
            country_code: "SA".to_string(),
            source: CountrySource::SimCountry,
            confidence: 95,
            detected_at: Utc::now(),
        };

        storage.save_country_result(&result).unwrap();

        let loaded = storage.load_country_result().unwrap().unwrap();
        assert_eq!(loaded.country_code, "SA");
        assert_eq!(loaded.source, CountrySource::SimCountry);
    }

    #[test]
    fn test_sqlite_storage_clear() {
        let storage = SqliteStorage::in_memory().unwrap();

        let counter = DailyCounter::default();
        storage.save_daily_counter(&counter).unwrap();

        storage.clear_all().unwrap();

        assert!(storage.load_daily_counter().unwrap().is_none());
    }
}
