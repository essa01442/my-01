/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! التخزين المحلي للمحرك
//! Local storage for the engine

use crate::types::{AdErrorCode, CountryResult, DailyCounter, FrequencyState};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// واجهة التخزين
pub trait Storage: Send + Sync {
    /// حفظ العداد اليومي
    fn save_daily_counter(&self, counter: &DailyCounter) -> Result<(), StorageError>;

    /// تحميل العداد اليومي
    fn load_daily_counter(&self) -> Result<Option<DailyCounter>, StorageError>;

    /// حفظ نتيجة الدولة
    fn save_country_result(&self, result: &CountryResult) -> Result<(), StorageError>;

    /// تحميل نتيجة الدولة
    fn load_country_result(&self) -> Result<Option<CountryResult>, StorageError>;

    /// حفظ حالة التكرار
    fn save_frequency_state(&self, state: &FrequencyState) -> Result<(), StorageError>;

    /// تحميل حالة التكرار
    fn load_frequency_state(&self) -> Result<Option<FrequencyState>, StorageError>;

    /// مسح جميع البيانات
    fn clear_all(&self) -> Result<(), StorageError>;
}

/// أخطاء التخزين
#[derive(Debug, Clone, thiserror::Error)]
pub enum StorageError {
    #[error("خطأ في الكتابة: {0}")]
    WriteError(String),

    #[error("خطأ في القراءة: {0}")]
    ReadError(String),

    #[error("خطأ في التسلسل: {0}")]
    SerializationError(String),

    #[error("المسار غير صالح")]
    InvalidPath,

    #[error("التخزين غير متاح")]
    Unavailable,
}

impl From<StorageError> for AdErrorCode {
    fn from(_: StorageError) -> Self {
        AdErrorCode::StorageError
    }
}

/// بيانات التخزين المجمعة
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct StorageData {
    daily_counter: Option<DailyCounter>,
    country_result: Option<CountryResult>,
    frequency_state: Option<FrequencyState>,
    #[serde(default)]
    version: u32,
}

/// تخزين في الذاكرة (للاختبار)
#[derive(Debug, Default)]
pub struct InMemoryStorage {
    data: std::sync::RwLock<StorageData>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Storage for InMemoryStorage {
    fn save_daily_counter(&self, counter: &DailyCounter) -> Result<(), StorageError> {
        let mut data = self
            .data
            .write()
            .map_err(|e| StorageError::WriteError(e.to_string()))?;
        data.daily_counter = Some(counter.clone());
        Ok(())
    }

    fn load_daily_counter(&self) -> Result<Option<DailyCounter>, StorageError> {
        let data = self
            .data
            .read()
            .map_err(|e| StorageError::ReadError(e.to_string()))?;
        Ok(data.daily_counter.clone())
    }

    fn save_country_result(&self, result: &CountryResult) -> Result<(), StorageError> {
        let mut data = self
            .data
            .write()
            .map_err(|e| StorageError::WriteError(e.to_string()))?;
        data.country_result = Some(result.clone());
        Ok(())
    }

    fn load_country_result(&self) -> Result<Option<CountryResult>, StorageError> {
        let data = self
            .data
            .read()
            .map_err(|e| StorageError::ReadError(e.to_string()))?;
        Ok(data.country_result.clone())
    }

    fn save_frequency_state(&self, state: &FrequencyState) -> Result<(), StorageError> {
        let mut data = self
            .data
            .write()
            .map_err(|e| StorageError::WriteError(e.to_string()))?;
        data.frequency_state = Some(state.clone());
        Ok(())
    }

    fn load_frequency_state(&self) -> Result<Option<FrequencyState>, StorageError> {
        let data = self
            .data
            .read()
            .map_err(|e| StorageError::ReadError(e.to_string()))?;
        Ok(data.frequency_state.clone())
    }

    fn clear_all(&self) -> Result<(), StorageError> {
        let mut data = self
            .data
            .write()
            .map_err(|e| StorageError::WriteError(e.to_string()))?;
        *data = StorageData::default();
        Ok(())
    }
}

/// تخزين في ملف JSON
pub struct FileStorage {
    path: std::path::PathBuf,
}

impl FileStorage {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = path.as_ref().to_path_buf();

        // إنشاء المجلد إذا لم يكن موجوداً
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| StorageError::WriteError(e.to_string()))?;
        }

        Ok(Self { path })
    }

    fn read_data(&self) -> Result<StorageData, StorageError> {
        if !self.path.exists() {
            return Ok(StorageData::default());
        }

        let content =
            std::fs::read_to_string(&self.path).map_err(|e| StorageError::ReadError(e.to_string()))?;

        // فك التشفير البسيط (Base64)
        let decoded = base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            content.trim(),
        )
        .map_err(|e| StorageError::SerializationError(e.to_string()))?;

        let json = String::from_utf8(decoded)
            .map_err(|e| StorageError::SerializationError(e.to_string()))?;

        serde_json::from_str(&json).map_err(|e| StorageError::SerializationError(e.to_string()))
    }

    fn write_data(&self, data: &StorageData) -> Result<(), StorageError> {
        let json =
            serde_json::to_string(data).map_err(|e| StorageError::SerializationError(e.to_string()))?;

        // تشفير بسيط (Base64)
        let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, json);

        std::fs::write(&self.path, encoded).map_err(|e| StorageError::WriteError(e.to_string()))
    }
}

impl Storage for FileStorage {
    fn save_daily_counter(&self, counter: &DailyCounter) -> Result<(), StorageError> {
        let mut data = self.read_data()?;
        data.daily_counter = Some(counter.clone());
        self.write_data(&data)
    }

    fn load_daily_counter(&self) -> Result<Option<DailyCounter>, StorageError> {
        Ok(self.read_data()?.daily_counter)
    }

    fn save_country_result(&self, result: &CountryResult) -> Result<(), StorageError> {
        let mut data = self.read_data()?;
        data.country_result = Some(result.clone());
        self.write_data(&data)
    }

    fn load_country_result(&self) -> Result<Option<CountryResult>, StorageError> {
        Ok(self.read_data()?.country_result)
    }

    fn save_frequency_state(&self, state: &FrequencyState) -> Result<(), StorageError> {
        let mut data = self.read_data()?;
        data.frequency_state = Some(state.clone());
        self.write_data(&data)
    }

    fn load_frequency_state(&self) -> Result<Option<FrequencyState>, StorageError> {
        Ok(self.read_data()?.frequency_state)
    }

    fn clear_all(&self) -> Result<(), StorageError> {
        if self.path.exists() {
            std::fs::remove_file(&self.path).map_err(|e| StorageError::WriteError(e.to_string()))?;
        }
        Ok(())
    }
}

#[cfg(feature = "sqlite-storage")]
pub mod sqlite;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_memory_storage() {
        let storage = InMemoryStorage::new();

        let counter = DailyCounter::default();
        storage.save_daily_counter(&counter).unwrap();

        let loaded = storage.load_daily_counter().unwrap();
        assert!(loaded.is_some());
        assert_eq!(loaded.unwrap().count, 0);
    }

    #[test]
    fn test_in_memory_storage_clear() {
        let storage = InMemoryStorage::new();

        let mut counter = DailyCounter::default();
        counter.increment();
        storage.save_daily_counter(&counter).unwrap();

        storage.clear_all().unwrap();

        let loaded = storage.load_daily_counter().unwrap();
        assert!(loaded.is_none());
    }
}
