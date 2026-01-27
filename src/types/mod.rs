/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! الأنواع والهياكل الأساسية للمحرك (Phase 2)
//! Core types and structures for the engine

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

/// نوع الإعلان
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AdType {
    /// بنر (للمحتوى الإجباري)
    #[default]
    Banner,
    /// فيديو مكافأة (للمحتوى الاختياري)
    RewardedVideo,
}

/// معلومات الإعلان
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdInfo {
    /// معرف فريد للإعلان (Engine ID)
    pub id: String,
    /// معرف المزود
    pub provider_id: String,
    /// معرف الإعلان لدى المزود (Placement ID)
    pub provider_ad_id: String,
    /// نوع الإعلان
    pub ad_type: AdType,
    /// مدة الإعلان بالثواني
    pub duration_seconds: u32,
    /// قيمة eCPM التقديرية
    pub ecpm: f32,
    /// التصنيف العمري
    pub age_rating: AgeRating,
    /// الدول المستهدفة (فارغ = عالمي)
    pub target_countries: Vec<String>,
    /// بيانات إضافية
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    /// تاريخ انتهاء الصلاحية
    pub expires_at: Option<DateTime<Utc>>,
}

impl AdInfo {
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
            ad_type: AdType::default(),
            duration_seconds,
            ecpm,
            age_rating: AgeRating::default(),
            target_countries: Vec::new(),
            metadata: HashMap::new(),
            expires_at: None,
        }
    }

    pub fn with_type(mut self, ad_type: AdType) -> Self {
        self.ad_type = ad_type;
        self
    }

    pub fn is_global(&self) -> bool {
        self.target_countries.is_empty()
    }

    pub fn targets_country(&self, country_code: &str) -> bool {
        self.is_global()
            || self
                .target_countries
                .iter()
                .any(|c| c.eq_ignore_ascii_case(country_code))
    }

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

/// نتيجة المزود (تُستخدم في FFI والدمج)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderResult {
    pub provider_id: String,
    pub ad_id: String,
    pub provider_ad_id: String,
    pub ad_type: AdType,
    pub ecpm: f32,
    pub metadata: HashMap<String, String>,
}

impl From<AdInfo> for ProviderResult {
    fn from(ad: AdInfo) -> Self {
        Self {
            provider_id: ad.provider_id,
            ad_id: ad.id,
            provider_ad_id: ad.provider_ad_id,
            ad_type: ad.ad_type,
            ecpm: ad.ecpm,
            metadata: ad.metadata,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionReason {
    CountryMatch,
    GlobalFallback,
}

/// نمط عرض الإعلان
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdMode {
    /// إعلان إجباري (عدد غير محدود، يختفي بالـ suppression)
    Mandatory,
    /// إعلان اختياري مكافأة (يُستخدم لإخفاء الإعلانات)
    Optional,
}

/// حالة إخفاء الإعلانات
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdSuppressionState {
    /// وقت انتهاء الإخفاء (Unix Timestamp UTC)
    pub suppressed_until_utc: Option<i64>,
    /// عدد الإعلانات الاختيارية المشاهدة اليوم
    pub daily_rewarded_count: u8,
}

impl AdSuppressionState {
    pub fn is_suppressed(&self) -> bool {
        match self.suppressed_until_utc {
            Some(until) => Utc::now().timestamp() < until,
            None => false,
        }
    }

    pub fn remaining_duration(&self) -> Option<std::time::Duration> {
        self.suppressed_until_utc.and_then(|until| {
            let now = Utc::now().timestamp();
            if until > now {
                Some(std::time::Duration::from_secs((until - now) as u64))
            } else {
                None
            }
        })
    }

    pub fn record_rewarded_view(&mut self) {
        self.daily_rewarded_count += 1;
        let now = Utc::now().timestamp();

        if self.daily_rewarded_count >= 3 {
            // إخفاء حتى نهاية اليوم UTC
            self.suppressed_until_utc = Some(get_end_of_day_utc());
        } else {
            // إخفاء لمدة ساعة
            let until = now + 3600;
            self.suppressed_until_utc = Some(until);
        }
    }

    pub fn reset(&mut self) {
        self.daily_rewarded_count = 0;
        self.suppressed_until_utc = None;
    }
}

/// الحصول على وقت نهاية اليوم بتوقيت UTC (Unix Timestamp)
pub fn get_end_of_day_utc() -> i64 {
    let now = Utc::now();
    now.date_naive()
        .and_hms_opt(23, 59, 59)
        .and_then(|t| t.and_local_timezone(Utc).single())
        .map(|t| t.timestamp())
        .unwrap_or_else(|| now.timestamp() + 86400) // احتياطي في حال فشل الحساب
}

/// نتيجة تحديد الدولة
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CountryResult {
    pub country_code: String,
    pub source: CountrySource,
    pub confidence: u8,
    pub detected_at: DateTime<Utc>,
}

impl CountryResult {
    pub fn global() -> Self {
        Self {
            country_code: "GLOBAL".to_string(),
            source: CountrySource::None,
            confidence: 0,
            detected_at: Utc::now(),
        }
    }

    pub fn from_source(country_code: impl Into<String>, source: CountrySource) -> Self {
        Self {
            country_code: country_code.into().to_uppercase(),
            confidence: source.confidence_score(),
            source,
            detected_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum CountrySource {
    SimCountry = 5,
    NetworkCountry = 4,
    DeviceRegion = 3,
    LanguageRegion = 2,
    Timezone = 1,
    Manual = 6,
    None = 0,
}

impl CountrySource {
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

    pub fn priority(&self) -> u8 {
        *self as u8
    }
}

/// حالة العداد اليومي (UTC)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyCounter {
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
    pub fn increment(&mut self) {
        self.count += 1;
    }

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

    pub fn is_at_limit(&self, limit: u32) -> bool {
        self.count >= limit
    }
}

/// حالة تكرار الإعلان
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FrequencyState {
    pub last_shown: HashMap<String, DateTime<Utc>>,
}

impl FrequencyState {
    pub fn record_show(&mut self, provider_ad_id: &str) {
        self.last_shown
            .insert(provider_ad_id.to_string(), Utc::now());
    }

    pub fn can_show(&self, provider_ad_id: &str, cooldown_seconds: u64) -> bool {
        match self.last_shown.get(provider_ad_id) {
            Some(last) => {
                let elapsed = Utc::now().signed_duration_since(*last);
                elapsed.num_seconds() >= cooldown_seconds as i64
            }
            None => true,
        }
    }
}

/// حالة دورة حياة الإعلان (State Machine)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AdLifecycleState {
    #[default]
    Idle,
    Loaded,
    Started,
    Completed,
    RewardGranted,
    Failed,
}

/// أحداث الإعلان الصريحة
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum AdEvent {
    AdLoaded {
        ad_id: String,
        provider_id: String,
    },
    AdStarted {
        ad_id: String,
        provider_id: String,
    },
    AdCompleted {
        ad_id: String,
        provider_id: String,
    },
    RewardGranted {
        ad_id: String,
        provider_id: String,
    },
    AdFailed {
        ad_id: Option<String>,
        provider_id: Option<String>,
        reason: AdErrorCode,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum AdErrorCode {
    NoAdAvailable = 1,
    DailyLimitReached = 2,
    EngineDisabled = 3,
    StorageError = 4,
    ProviderError = 5,
    ConfigError = 6,
    AdExpired = 7,
    FrequencyLimited = 8,
    InvalidTransition = 9,
    Unknown = 99,
}

/// حدث محرك عام
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EngineEvent {
    AdEvent(AdEvent),
    DailyCounterReset,
    CountryChanged { old: String, new: String },
}
