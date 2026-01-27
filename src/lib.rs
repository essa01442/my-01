/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! # محرك إعلانات الفيديو المكافأة
//! # Rewarded Video Ads Engine
//!
//! محرك Rust لإدارة إعلانات الفيديو المكافأة.
//! المحرك منطق وجدولة وتحكم فقط - لا عرض UI.
//!
//! ## الميزات الرئيسية
//!
//! - حد أقصى 3 إعلانات يومياً (قابل للتخصيص)
//! - تحديد الدولة تلقائياً
//! - Frequency capping
//! - دعم تعدد المزودين
//! - Offline-first
//! - متوافق مع GDPR و COPPA
//!
//! ## مثال الاستخدام
//!
//! ```rust
//! use rewarded_ads_engine::{RewardedAdsEngine, EngineConfig};
//!
//! // إنشاء المحرك
//! let config = EngineConfig::default();
//! let mut engine = RewardedAdsEngine::new(config);
//!
//! // التهيئة
//! engine.init().unwrap();
//!
//! // التحقق من إمكانية العرض
//! if engine.can_show_ad() {
//!     // اختيار إعلان
//!     match engine.select_ad() {
//!         Ok(decision) => {
//!             println!("تم اختيار: {}", decision.ad.id);
//!             // عرض الإعلان من طبقة المنصة
//!             engine.on_ad_started();
//!             // بعد الاكتمال
//!             engine.on_ad_completed();
//!         }
//!         Err(e) => println!("خطأ: {}", e),
//!     }
//! }
//! ```

pub mod country;
pub mod engine;
pub mod ffi;
pub mod providers;
pub mod storage;
pub mod types;

// إعادة تصدير الأنواع الرئيسية
pub use engine::{EngineEventListener, RewardedAdsEngine};
pub use types::config::{EngineConfig, ProviderConfig};
pub use types::{
    AdCategory, AdDecision, AdErrorCode, AdEvent, AdInfo, AgeRating, CountryResult, CountrySource,
    DailyCounter, EngineEvent, EngineMode, FrequencyState, SelectionReason, VersionInfo,
};

// إعادة تصدير المزودين
pub use providers::{AdProvider, ProviderError, ProviderManager};

// إعادة تصدير التخزين
pub use storage::{InMemoryStorage, Storage, StorageError};

#[cfg(feature = "sqlite-storage")]
pub use storage::sqlite::SqliteStorage;

// إعادة تصدير تحديد الدولة
pub use country::{CountryDataSource, CountryDetector};

/// معلومات الإصدار
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// إنشاء محرك بالإعدادات الافتراضية
pub fn create_engine() -> RewardedAdsEngine {
    RewardedAdsEngine::new(EngineConfig::default())
}

/// إنشاء محرك للاختبار
pub fn create_test_engine() -> RewardedAdsEngine {
    RewardedAdsEngine::new(EngineConfig::test_config())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_engine() {
        let mut engine = create_engine();
        assert!(!engine.is_initialized());

        engine.init().unwrap();
        assert!(engine.is_initialized());
    }

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_full_workflow() {
        let mut engine = create_test_engine();
        engine.init().unwrap();

        // إضافة مزود
        let provider = crate::providers::mock::MockProvider::new("test").initialized_for_test();
        engine.add_provider(Box::new(provider));

        // إضافة إعلانات
        let ads = vec![
            AdInfo::new("test", "ad1", 30, 5.0),
            AdInfo::new("test", "ad2", 30, 10.0),
        ];
        engine.add_ads(ads);

        // التحقق من الإمكانية
        assert!(engine.can_show_ad());

        // اختيار
        let decision = engine.select_ad().unwrap();
        assert_eq!(decision.ad.provider_ad_id, "ad2"); // الأعلى eCPM

        // محاكاة العرض
        let _ = engine.on_ad_started();
        let _ = engine.on_ad_completed();

        assert_eq!(engine.daily_count(), 1);
    }
}
