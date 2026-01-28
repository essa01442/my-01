use rewarded_ads_engine::{AdEngine, AdMode, EngineConfig, InMemoryStorage, AdType, AdInfo, AdErrorCode, providers::mock::MockProvider};
use std::sync::Arc;

fn create_test_engine() -> AdEngine {
    let storage = Arc::new(InMemoryStorage::new());
    let config = EngineConfig::test_config();
    let mut engine = AdEngine::new(config, storage);

    let mut admob_mock = MockProvider::new("admob");
    admob_mock.set_next_ad_type(AdType::RewardedVideo);
    engine.add_provider(Box::new(admob_mock.initialized_for_test()));

    let mut applovin_mock = MockProvider::new("applovin");
    applovin_mock.set_next_ad_type(AdType::Banner);
    engine.add_provider(Box::new(applovin_mock.initialized_for_test()));

    engine.add_ads(vec![
        AdInfo::new("admob", "unit_admob", 30, 15.0).with_type(AdType::RewardedVideo),
        AdInfo::new("applovin", "unit_applovin", 10, 5.0).with_type(AdType::Banner),
    ]);

    engine.init().unwrap();
    engine
}

#[test]
fn test_mandatory_vs_optional_filtering() {
    let engine = create_test_engine();

    // 1. Mandatory mode should ONLY return Banners
    engine.select_ad(AdMode::Mandatory).unwrap();
    let result = engine.get_current_ad_result().unwrap();
    assert_eq!(result.provider_id, "applovin");
    assert_eq!(result.ad_type, AdType::Banner);

    // Reset for next selection
    engine.on_ad_failed(AdErrorCode::Unknown);

    // 2. Optional mode should ONLY return RewardedVideo
    engine.select_ad(AdMode::Optional).unwrap();
    let result = engine.get_current_ad_result().unwrap();
    assert_eq!(result.provider_id, "admob");
    assert_eq!(result.ad_type, AdType::RewardedVideo);
}

#[test]
fn test_suppression_logic() {
    let engine = create_test_engine();

    // 1st ad
    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();
    assert!(engine.is_suppressed(), "Should be suppressed after 1st ad");

    assert_eq!(engine.daily_rewarded_count(), 1);
}
