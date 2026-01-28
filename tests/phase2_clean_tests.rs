use rewarded_ads_engine::{AdEngine, AdMode, EngineConfig, InMemoryStorage, AdInfo, AdType, providers::mock::MockProvider};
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
fn test_clean_state_machine() {
    let engine = create_test_engine();

    // Verify initial state
    assert!(!engine.is_suppressed());
    assert!(engine.can_show(AdMode::Optional));

    // Select and start an ad
    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();

    // Complete the ad
    engine.on_ad_completed().unwrap();

    // Should be suppressed now (1 hour for first ad)
    assert!(engine.is_suppressed());
    assert!(!engine.can_show(AdMode::Optional));
}

#[test]
fn test_double_completion_protection() {
    let engine = create_test_engine();

    // Show 1st ad
    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();

    let count_after_first = engine.daily_rewarded_count();
    assert_eq!(count_after_first, 1);

    // Attempting to complete again should not increase count
    let _ = engine.on_ad_completed();
    assert_eq!(engine.daily_rewarded_count(), 1);
}
