/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! محرك إعلانات الفيديو المكافأة (Phase 2 Clean)
//! Rewarded Video Ads Engine

pub mod country;
pub mod engine;
pub mod ffi;
pub mod providers;
pub mod storage;
pub mod types;

pub use country::{CountryDataSource, CountryDetector};
pub use engine::{EngineError, EngineEventListener, RewardedAdsEngine};

/// إنشاء محرك اختبار بسرعة
pub fn create_test_engine() -> RewardedAdsEngine {
    let config = EngineConfig::test_config();
    let storage = std::sync::Arc::new(InMemoryStorage::new());
    RewardedAdsEngine::new(config, storage)
}
pub const VERSION: &str = "2.0.0";

pub use country::MockCountryDataSource;
pub use storage::{sqlite::SqliteStorage, InMemoryStorage, Storage};
pub use types::config::EngineConfig;
pub use types::{
    AdDecision, AdErrorCode, AdEvent, AdInfo, AdLifecycleState, AdMode, AgeRating, CountryResult,
    CountrySource, EngineEvent, EngineMode,
};
