/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! الأنواع والهياكل الأساسية للمحرك
//! Types and core structures for the engine

pub mod config;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// وضع تشغيل المحرك
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum EngineMode {
    /// وضع الإنتاج
    #[default]
    Production,
    /// وضع الاختبار
    Test,
    /// معطل
    Disabled,
}

/// تصنيف عمري للإعلان
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum AgeRating {
    /// مناسب للجميع
    #[default]
    Everyone,
    /// 7 سنوات فأكثر
    Age7Plus,
    /// 12 سنة فأكثر
    Age12Plus,
    /// 16 سنة فأكثر
    Age16Plus,
    /// 18 سنة فأكثر
    Age18Plus,
}

/// فئة محتوى الإعلان
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum AdCategory {
    /// ألعاب
    Games,
    /// تعليم
    Education,
    /// ترفيه
    Entertainment,
    /// تسوق
    Shopping,
    /// أدوات
    Utilities,
    /// صحة ولياقة
    HealthFitness,
    /// سفر
    Travel,
    /// طعام
    FoodDrink,
    /// أخرى
    Other(String),
}

impl Default for AdCategory {
    fn default() -> Self {
        AdCategory::Other("general".to_string())
    }
}

/// معلومات الإعلان
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdInfo {
    /// معرف فريد للإعلان
    pub id: String,
    /// معرف المزود
    pub provider_id: String,
    /// معرف الإعلان لدى المزود
    pub provider_ad_id: String,
    /// مدة الإعلان بالثواني
    pub duration_seconds: u32,
    /// قيمة eCPM التقديرية
    pub ecpm: f32,
    /// التصنيف العمري
    pub age_rating: AgeRating,
    /// فئة المحتوى
    pub category: AdCategory,
    /// الدول المستهدفة (فارغ = عالمي)
    pub target_countries: Vec<String>,
    /// بيانات إضافية من المزود
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    /// تاريخ انتهاء الصلاحية
    pub expires_at: Option<DateTime<Utc>>,
}

impl AdInfo {
    /// إنشاء إعلان جديد
    pub fn new(
        provider_id: impl Into<String>,
        provider_ad_id: impl Into<String>,
        duration_seconds: u32,
        ecpm: f32,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            provider_id: provider_id.into(),
            provider_ad_id: provider_ad_id.into(),
            duration_seconds,
            ecpm,
            age_rating: AgeRating::default(),
            category: AdCategory::default(),
            target_countries: Vec::new(),
            metadata: HashMap::new(),
            expires_at: None,
        }
    }

    /// هل الإعلان عالمي؟
    pub fn is_global(&self) -> bool {
        self.target_countries.is_empty()
    }

    /// هل الإعلان مستهدف لدولة معينة؟
    pub fn targets_country(&self, country_code: &str) -> bool {
        self.is_global()
            || self
                .target_countries
                .iter()
                .any(|c| c.eq_ignore_ascii_case(country_code))
    }

    /// هل الإعلان منتهي الصلاحية؟
    pub fn is_expired(&self) -> bool {
        self.expires_at.map(|exp| exp < Utc::now()).unwrap_or(false)
    }
}

/// قرار اختيار الإعلان
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdDecision {
    /// الإعلان المختار
    pub ad: AdInfo,
    /// سبب الاختيار
    pub reason: SelectionReason,
    /// هل هو إعلان احتياطي؟
    pub is_fallback: bool,
    /// وقت اتخاذ القرار
    pub decided_at: DateTime<Utc>,
}

/// سبب اختيار الإعلان
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionReason {
    /// أعلى eCPM
    HighestEcpm,
    /// أقصر مدة
    ShortestDuration,
    /// تطابق الدولة
    CountryMatch,
    /// احتياطي عالمي
    GlobalFallback,
    /// عشوائي
    Random,
}

/// نتيجة تحديد الدولة
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CountryResult {
    /// رمز الدولة ISO
    pub country_code: String,
    /// مصدر التحديد
    pub source: CountrySource,
    /// مستوى الثقة (0-100)
    pub confidence: u8,
    /// وقت التحديد
    pub detected_at: DateTime<Utc>,
}

impl CountryResult {
    /// إنشاء نتيجة عالمية افتراضية
    pub fn global() -> Self {
        Self {
            country_code: "GLOBAL".to_string(),
            source: CountrySource::None,
            confidence: 0,
            detected_at: Utc::now(),
        }
    }

    /// إنشاء نتيجة من مصدر معين
    pub fn from_source(country_code: impl Into<String>, source: CountrySource) -> Self {
        let confidence = source.confidence_score();
        Self {
            country_code: country_code.into(),
            source,
            confidence,
            detected_at: Utc::now(),
        }
    }
}

/// مصدر تحديد الدولة
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum CountrySource {
    /// شريحة SIM
    SimCountry = 5,
    /// شبكة الهاتف
    NetworkCountry = 4,
    /// إعدادات الجهاز
    DeviceRegion = 3,
    /// لغة النظام
    LanguageRegion = 2,
    /// المنطقة الزمنية
    Timezone = 1,
    /// تحديد يدوي
    Manual = 6,
    /// لا يوجد
    None = 0,
}

impl CountrySource {
    /// درجة الثقة للمصدر
    pub fn confidence_score(&self) -> u8 {
        match self {
            CountrySource::SimCountry => 95,
            CountrySource::NetworkCountry => 85,
            CountrySource::DeviceRegion => 70,
            CountrySource::LanguageRegion => 50,
            CountrySource::Timezone => 30,
            CountrySource::Manual => 100,
            CountrySource::None => 0,
        }
    }

    /// أولوية المصدر (الأعلى أفضل)
    pub fn priority(&self) -> u8 {
        match self {
            CountrySource::Manual => 6,
            CountrySource::SimCountry => 5,
            CountrySource::NetworkCountry => 4,
            CountrySource::DeviceRegion => 3,
            CountrySource::LanguageRegion => 2,
            CountrySource::Timezone => 1,
            CountrySource::None => 0,
        }
    }
}

/// حالة العداد اليومي
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyCounter {
    /// عدد الإعلانات المعروضة اليوم
    pub count: u32,
    /// وقت آخر إعادة تعيين (Unix Timestamp UTC)
    pub last_reset_timestamp: i64,
}

impl Default for DailyCounter {
    fn default() -> Self {
        Self {
            count: 0,
            last_reset_timestamp: Utc::now().timestamp(),
        }
    }
}

impl DailyCounter {
    /// إنشاء عداد جديد
    pub fn new() -> Self {
        Self::default()
    }

    /// زيادة العداد
    pub fn increment(&mut self) {
        self.count += 1;
    }

    /// إعادة تعيين العداد إذا تغير اليوم (UTC)
    pub fn reset_if_new_day(&mut self) -> bool {
        let now = Utc::now();
        let last_reset =
            DateTime::from_timestamp(self.last_reset_timestamp, 0).unwrap_or_else(Utc::now);

        if now.date_naive() > last_reset.date_naive() {
            self.count = 0;
            self.last_reset_timestamp = now.timestamp();
            true
        } else {
            false
        }
    }

    /// هل وصل العداد للحد الأقصى؟
    pub fn is_at_limit(&self, max_daily: u32) -> bool {
        self.count >= max_daily
    }
}

/// حالة تكرار الإعلان
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FrequencyState {
    /// آخر وقت عرض لكل إعلان
    pub last_shown: HashMap<String, DateTime<Utc>>,
}

impl FrequencyState {
    /// تسجيل عرض إعلان
    pub fn record_show(&mut self, ad_id: &str) {
        self.last_shown.insert(ad_id.to_string(), Utc::now());
    }

    /// هل يمكن عرض الإعلان؟
    pub fn can_show(&self, ad_id: &str, cooldown_seconds: u64) -> bool {
        match self.last_shown.get(ad_id) {
            Some(last) => {
                let elapsed = Utc::now().signed_duration_since(*last);
                elapsed.num_seconds() >= cooldown_seconds as i64
            }
            None => true,
        }
    }

    /// تنظيف السجلات القديمة
    pub fn cleanup(&mut self, max_age_seconds: u64) {
        let cutoff = Utc::now() - chrono::Duration::seconds(max_age_seconds as i64);
        self.last_shown.retain(|_, time| *time > cutoff);
    }
}

/// رمز خطأ الإعلان
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum AdErrorCode {
    /// لا يوجد إعلان متاح
    NoAdAvailable = 1,
    /// وصل للحد اليومي
    DailyLimitReached = 2,
    /// المحرك معطل
    EngineDisabled = 3,
    /// خطأ في التخزين
    StorageError = 4,
    /// خطأ من المزود
    ProviderError = 5,
    /// خطأ في التهيئة
    ConfigError = 6,
    /// الإعلان منتهي
    AdExpired = 7,
    /// تكرار ممنوع
    FrequencyLimited = 8,
    /// خطأ غير معروف
    Unknown = 99,
}

/// حدث من المحرك
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EngineEvent {
    /// بدء تحميل إعلان
    AdLoadStarted { provider_id: String },
    /// اكتمال تحميل إعلان
    AdLoadCompleted { ad_id: String },
    /// فشل تحميل إعلان
    AdLoadFailed { error: AdErrorCode },
    /// بدء عرض إعلان
    AdShowStarted { ad_id: String },
    /// اكتمال عرض إعلان
    AdShowCompleted { ad_id: String, watched_seconds: u32 },
    /// فشل عرض إعلان
    AdShowFailed { ad_id: String, error: AdErrorCode },
    /// تمت إعادة تعيين العداد اليومي
    DailyCounterReset,
    /// تغير رمز الدولة
    CountryChanged { old: String, new: String },
    /// حدث إعلان (للمرحلة الثانية)
    AdEvent(AdEvent),
}

/// حالة دورة حياة الإعلان
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AdLifecycleState {
    /// لا يوجد إعلان حالي
    #[default]
    Idle,
    /// تم اختيار وتحميل الإعلان
    Loaded,
    /// بدأ عرض الإعلان
    Started,
    /// اكتمل عرض الإعلان
    Completed,
    /// تم منح المكافأة
    RewardGranted,
    /// فشل الإعلان
    Failed,
}

/// أحداث الإعلان الموحدة للمنصات
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdEvent {
    /// تم تحميل الإعلان وجاهز للعرض
    Loaded,
    /// بدأ عرض الإعلان
    Started,
    /// اكتمل عرض الإعلان
    Completed,
    /// تم منح المكافأة للمستخدم
    RewardGranted,
    /// فشل في تحميل أو عرض الإعلان
    Failed(AdErrorCode),
}

/// معلومات الإصدار
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    /// إصدار المحرك
    pub engine_version: String,
    /// إصدار التكوين
    pub config_version: String,
}

impl Default for VersionInfo {
    fn default() -> Self {
        Self {
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            config_version: "1.0".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_daily_counter_reset() {
        let mut counter = DailyCounter::new();
        counter.increment();
        assert_eq!(counter.count, 1);
        assert!(!counter.is_at_limit(3));

        counter.increment();
        counter.increment();
        assert!(counter.is_at_limit(3));
    }

    #[test]
    fn test_country_source_priority() {
        assert!(CountrySource::SimCountry.priority() > CountrySource::Timezone.priority());
        assert!(CountrySource::Manual.priority() > CountrySource::SimCountry.priority());
    }

    #[test]
    fn test_ad_info_targeting() {
        let mut ad = AdInfo::new("test", "ad1", 30, 5.0);
        assert!(ad.is_global());
        assert!(ad.targets_country("US"));

        ad.target_countries = vec!["US".to_string(), "UK".to_string()];
        assert!(!ad.is_global());
        assert!(ad.targets_country("us"));
        assert!(!ad.targets_country("FR"));
    }

    #[test]
    fn test_frequency_state() {
        let mut state = FrequencyState::default();
        assert!(state.can_show("ad1", 60));

        state.record_show("ad1");
        assert!(!state.can_show("ad1", 60));
        assert!(state.can_show("ad2", 60));
    }
}
