/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
use rewarded_ads_engine::{
    AdEvent, AdInfo, AdMode, CountrySource, EngineConfig, EngineEvent, EngineEventListener,
    InMemoryStorage, MockCountryDataSource, RewardedAdsEngine,
};
use std::sync::{Arc, Mutex};

struct TestListener {
    events: Arc<Mutex<Vec<AdEvent>>>,
}

impl EngineEventListener for TestListener {
    fn on_event(&self, event: EngineEvent) {
        if let EngineEvent::AdEvent(ad_event) = event {
            self.events.lock().unwrap().push(ad_event);
        }
    }
}

#[test]
fn test_lifecycle_transitions() {
    let config = EngineConfig::test_config();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);

    let events = Arc::new(Mutex::new(Vec::new()));
    engine.set_event_listener(Arc::new(TestListener {
        events: events.clone(),
    }));
    engine.init().unwrap();

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));
    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo)]);

    // 1. Idle -> Loaded
    let decision = engine.select_ad(AdMode::Optional).unwrap();
    assert_eq!(decision.ad.provider_ad_id, "mock_ad_1");

    // 2. Loaded -> Started
    engine.on_ad_started().unwrap();

    // 3. Started -> Completed -> RewardGranted -> Idle
    engine.on_ad_completed().unwrap();

    let evs = events.lock().unwrap();
    assert_eq!(evs.len(), 4);
    matches!(evs[0], AdEvent::AdLoaded { .. });
    matches!(evs[1], AdEvent::AdStarted { .. });
    matches!(evs[2], AdEvent::AdCompleted { .. });
    matches!(evs[3], AdEvent::RewardGranted { .. });
}

#[test]
fn test_invalid_transitions() {
    let config = EngineConfig::test_config();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    engine.init().unwrap();

    // محاولة البدء بدون تحميل
    let result = engine.on_ad_started();
    assert!(result.is_err());

    // محاولة الإكمال بدون بدء
    let result = engine.on_ad_completed();
    assert!(result.is_err());

    // محاولة الإكمال في حالة Loaded
    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));
    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo)]);

    engine.select_ad(AdMode::Optional).unwrap(); // حالة Loaded
    let result = engine.on_ad_completed();
    assert!(result.is_err());
}

#[test]
fn test_state_failed_recovery() {
    let config = EngineConfig::test_config();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    engine.init().unwrap();

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));
    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo)]);

    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_failed(rewarded_ads_engine::AdErrorCode::Unknown);

    // التأكد من العودة لحالة Idle وإمكانية البدء من جديد
    assert!(matches!(
        engine.get_lifecycle_state(),
        rewarded_ads_engine::AdLifecycleState::Idle
    ));
    assert!(engine.select_ad(AdMode::Optional).is_ok());
}

#[test]
fn test_country_priority_logic() {
    let mut config = EngineConfig::test_config();
    config.country_detection.use_sim = true;
    config.country_detection.use_network = true;

    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);

    let mut ds = MockCountryDataSource::default();
    ds.sim = Some("SA".into());
    ds.network = Some("US".into());

    engine.set_country_source(Box::new(ds));

    let result = engine.detect_country();
    assert_eq!(result.country_code, "SA");
    assert_eq!(result.source, CountrySource::SimCountry);
}

#[test]
fn test_provider_fallback_logic() {
    let config = EngineConfig::test_config();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    engine.init().unwrap();

    // مزود يفشل في التحميل
    let p1 = rewarded_ads_engine::providers::mock::MockProvider::new("p1")
        .initialized_for_test()
        .with_failing_load();

    // مزود يعمل بنجاح
    let p2 = rewarded_ads_engine::providers::mock::MockProvider::new("p2").initialized_for_test();

    engine.add_provider(Box::new(p1));
    engine.add_provider(Box::new(p2));

    engine.add_ads(vec![
        AdInfo::new("p1", "ad_fail", 30, 100.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo), // eCPM أعلى ولكنه سيفشل
        AdInfo::new("p2", "ad_ok", 30, 10.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
    ]);

    let decision = engine.select_ad(AdMode::Optional).unwrap();
    assert_eq!(decision.ad.provider_id, "p2");
    assert_eq!(decision.ad.provider_ad_id, "mock_ad_1");
}

#[test]
fn test_utc_daily_reset() {
    use chrono::Utc;
    use rewarded_ads_engine::types::DailyCounter;

    let mut counter = DailyCounter::default();
    // ضبط تاريخ الأمس
    let yesterday = Utc::now() - chrono::Duration::days(1);
    counter.last_reset_timestamp = yesterday.timestamp();
    counter.count = 5;

    assert!(counter.reset_if_new_day());
    assert_eq!(counter.count, 0);
    assert!(counter.last_reset_timestamp > yesterday.timestamp());
}
