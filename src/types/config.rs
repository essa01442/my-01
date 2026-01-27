/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! تكوين المحرك
//! Engine configuration

use super::{AgeRating, EngineMode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// التكوين الرئيسي للمحرك
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    /// وضع التشغيل
    #[serde(default)]
    pub mode: EngineMode,

    /// الحد الأقصى للإعلانات يومياً
    #[serde(default = "default_max_daily_ads")]
    pub max_daily_ads: u32,

    /// مدة الانتظار بين عرض نفس الإعلان (بالثواني)
    #[serde(default = "default_ad_cooldown")]
    pub ad_cooldown_seconds: u64,

    /// الحد الأقصى للتصنيف العمري المسموح
    #[serde(default)]
    pub max_age_rating: AgeRating,

    /// مسار التخزين المحلي
    pub storage_path: Option<PathBuf>,

    /// تكوين المزودين
    #[serde(default)]
    pub providers: HashMap<String, ProviderConfig>,

    /// تكوين تحديد الدولة
    #[serde(default)]
    pub country_detection: CountryDetectionConfig,

    /// تفعيل السجلات
    #[serde(default)]
    pub enable_debug_logging: bool,

    /// إصدار التكوين
    #[serde(default = "default_config_version")]
    pub config_version: String,
}

fn default_max_daily_ads() -> u32 {
    3
}

fn default_ad_cooldown() -> u64 {
    3600 // ساعة واحدة
}

fn default_config_version() -> String {
    "1.0".to_string()
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            mode: EngineMode::Production,
            max_daily_ads: default_max_daily_ads(),
            ad_cooldown_seconds: default_ad_cooldown(),
            max_age_rating: AgeRating::Everyone,
            storage_path: None,
            providers: HashMap::new(),
            country_detection: CountryDetectionConfig::default(),
            enable_debug_logging: false,
            config_version: default_config_version(),
        }
    }
}

impl EngineConfig {
    /// إنشاء تكوين جديد
    pub fn new() -> Self {
        Self::default()
    }

    /// تكوين للاختبار
    pub fn test_config() -> Self {
        Self {
            mode: EngineMode::Test,
            max_daily_ads: 100,
            ad_cooldown_seconds: 0,
            enable_debug_logging: true,
            ..Default::default()
        }
    }

    /// تعيين وضع التشغيل
    pub fn with_mode(mut self, mode: EngineMode) -> Self {
        self.mode = mode;
        self
    }

    /// تعيين مسار التخزين
    pub fn with_storage_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.storage_path = Some(path.into());
        self
    }

    /// إضافة مزود
    pub fn with_provider(mut self, id: impl Into<String>, config: ProviderConfig) -> Self {
        self.providers.insert(id.into(), config);
        self
    }

    /// تحميل التكوين من JSON
    pub fn from_json(json: &str) -> Result<Self, ConfigError> {
        serde_json::from_str(json).map_err(|e| ConfigError::ParseError(format!("JSON: {}", e)))
    }

    /// تحميل التكوين من TOML
    pub fn from_toml(toml_str: &str) -> Result<Self, ConfigError> {
        toml::from_str(toml_str).map_err(|e| ConfigError::ParseError(format!("TOML: {}", e)))
    }

    /// تحميل التكوين من ملف
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path)
            .map_err(|e| ConfigError::ParseError(format!("File read: {}", e)))?;

        match path.extension().and_then(|s| s.to_str()) {
            Some("json") => Self::from_json(&content),
            Some("toml") => Self::from_toml(&content),
            _ => {
                // محاولة كلا التنسيقين إذا لم يتضح الامتداد
                Self::from_toml(&content)
                    .or_else(|_| Self::from_json(&content))
                    .map_err(|_| ConfigError::ParseError("Unknown file format".to_string()))
            }
        }
    }

    /// التحقق من صحة التكوين
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.max_daily_ads == 0 {
            return Err(ConfigError::InvalidValue(
                "max_daily_ads must be > 0".to_string(),
            ));
        }

        if self.mode == EngineMode::Production && self.providers.is_empty() {
            return Err(ConfigError::MissingProvider);
        }

        Ok(())
    }
}

/// تكوين مزود الإعلانات
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// نوع المزود
    pub provider_type: String,

    /// هل المزود مفعل؟
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// الأولوية (الأعلى أولاً)
    #[serde(default = "default_priority")]
    pub priority: u32,

    /// معرف التطبيق لدى المزود
    pub app_id: Option<String>,

    /// معرف وحدة الإعلان
    pub ad_unit_id: Option<String>,

    /// إعدادات إضافية
    #[serde(default)]
    pub extra: HashMap<String, String>,
}

fn default_true() -> bool {
    true
}

fn default_priority() -> u32 {
    100
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            provider_type: "unknown".to_string(),
            enabled: true,
            priority: default_priority(),
            app_id: None,
            ad_unit_id: None,
            extra: HashMap::new(),
        }
    }
}

impl ProviderConfig {
    /// إنشاء تكوين AdMob
    pub fn admob(app_id: impl Into<String>, ad_unit_id: impl Into<String>) -> Self {
        Self {
            provider_type: "admob".to_string(),
            enabled: true,
            priority: 100,
            app_id: Some(app_id.into()),
            ad_unit_id: Some(ad_unit_id.into()),
            extra: HashMap::new(),
        }
    }

    /// إنشاء تكوين Unity Ads
    pub fn unity_ads(game_id: impl Into<String>, placement_id: impl Into<String>) -> Self {
        let mut extra = HashMap::new();
        extra.insert("placement_id".to_string(), placement_id.into());

        Self {
            provider_type: "unity_ads".to_string(),
            enabled: true,
            priority: 90,
            app_id: Some(game_id.into()),
            ad_unit_id: None,
            extra,
        }
    }

    /// إنشاء تكوين AppLovin
    pub fn applovin(sdk_key: impl Into<String>, ad_unit_id: impl Into<String>) -> Self {
        Self {
            provider_type: "applovin".to_string(),
            enabled: true,
            priority: 85,
            app_id: Some(sdk_key.into()),
            ad_unit_id: Some(ad_unit_id.into()),
            extra: HashMap::new(),
        }
    }
}

/// تكوين تحديد الدولة
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CountryDetectionConfig {
    /// استخدام شريحة SIM
    #[serde(default = "default_true")]
    pub use_sim: bool,

    /// استخدام الشبكة
    #[serde(default = "default_true")]
    pub use_network: bool,

    /// استخدام إعدادات الجهاز
    #[serde(default = "default_true")]
    pub use_device_region: bool,

    /// استخدام اللغة
    #[serde(default = "default_true")]
    pub use_language: bool,

    /// استخدام المنطقة الزمنية
    #[serde(default = "default_true")]
    pub use_timezone: bool,

    /// السماح بالتحديد اليدوي
    #[serde(default = "default_true")]
    pub allow_manual_override: bool,

    /// الدولة الافتراضية عند الفشل
    #[serde(default = "default_fallback_country")]
    pub fallback_country: String,

    /// مدة تخزين النتيجة (بالثواني)
    #[serde(default = "default_cache_duration")]
    pub cache_duration_seconds: u64,
}

fn default_fallback_country() -> String {
    "GLOBAL".to_string()
}

fn default_cache_duration() -> u64 {
    86400 // يوم واحد
}

impl Default for CountryDetectionConfig {
    fn default() -> Self {
        Self {
            use_sim: true,
            use_network: true,
            use_device_region: true,
            use_language: true,
            use_timezone: true,
            allow_manual_override: true,
            fallback_country: default_fallback_country(),
            cache_duration_seconds: default_cache_duration(),
        }
    }
}

/// أخطاء التكوين
#[derive(Debug, Clone, thiserror::Error)]
pub enum ConfigError {
    #[error("قيمة غير صالحة: {0}")]
    InvalidValue(String),

    #[error("مزود مطلوب في وضع الإنتاج")]
    MissingProvider,

    #[error("خطأ في قراءة التكوين: {0}")]
    ParseError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = EngineConfig::default();
        assert_eq!(config.max_daily_ads, 3);
        assert_eq!(config.mode, EngineMode::Production);
    }

    #[test]
    fn test_config_validation() {
        let mut config = EngineConfig::test_config();
        assert!(config.validate().is_ok());

        config.max_daily_ads = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_provider_config() {
        let admob = ProviderConfig::admob("ca-app-pub-xxx", "ca-app-pub-xxx/123");
        assert_eq!(admob.provider_type, "admob");
        assert!(admob.enabled);
    }

    #[test]
    fn test_config_builder() {
        let config = EngineConfig::new()
            .with_mode(EngineMode::Test)
            .with_storage_path("/tmp/ads")
            .with_provider("admob", ProviderConfig::admob("app", "unit"));

        assert_eq!(config.mode, EngineMode::Test);
        assert!(config.storage_path.is_some());
        assert!(config.providers.contains_key("admob"));
    }

    #[test]
    fn test_from_json() {
        let json = r#"{
            "mode": "test",
            "max_daily_ads": 10
        }"#;
        let config = EngineConfig::from_json(json).unwrap();
        assert_eq!(config.mode, EngineMode::Test);
        assert_eq!(config.max_daily_ads, 10);
    }

    #[test]
    fn test_from_toml() {
        let toml = r#"
            mode = "test"
            max_daily_ads = 15
        "#;
        let config = EngineConfig::from_toml(toml).unwrap();
        assert_eq!(config.mode, EngineMode::Test);
        assert_eq!(config.max_daily_ads, 15);
    }

    #[test]
    fn test_from_file() {
        let toml = r#"
            mode = "test"
            max_daily_ads = 20
        "#;
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("config.toml");
        std::fs::write(&file_path, toml).unwrap();

        let config = EngineConfig::from_file(file_path).unwrap();
        assert_eq!(config.mode, EngineMode::Test);
        assert_eq!(config.max_daily_ads, 20);
    }
}
