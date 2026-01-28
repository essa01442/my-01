use rewarded_ads_engine::{AdEngine, AdMode, EngineConfig, InMemoryStorage, AdInfo, AdType, providers::mock::MockProvider};
use std::sync::Arc;

fn create_test_engine() -> AdEngine {
    let storage = Arc::new(InMemoryStorage::new());
    let config = EngineConfig::test_config();
    let mut engine = AdEngine::new(config, storage);

    // Setup Mock AdMob (RewardedVideo)
    let mut admob_mock = MockProvider::new("admob");
    admob_mock.set_next_ad_type(AdType::RewardedVideo);
    engine.add_provider(Box::new(admob_mock.initialized_for_test()));

    // Setup Mock AppLovin (Banner)
    let mut applovin_mock = MockProvider::new("applovin");
    applovin_mock.set_next_ad_type(AdType::Banner);
    engine.add_provider(Box::new(applovin_mock.initialized_for_test()));

    // Add Ads to catalog
    engine.add_ads(vec![
        AdInfo::new("admob", "unit_admob", 30, 15.0).with_type(AdType::RewardedVideo),
        AdInfo::new("applovin", "unit_applovin", 10, 5.0).with_type(AdType::Banner),
    ]);

    engine.init().unwrap();
    engine
}

#[test]
fn test_full_workflow() {
    let engine = create_test_engine();

    // 1. Check availability
    assert!(engine.can_show(AdMode::Optional));

    // 2. Select Ad
    engine.select_ad(AdMode::Optional).expect("Should select an ad");

    // 3. Start Ad
    engine.on_ad_started().expect("Should start ad");

    // 4. Complete Ad
    engine.on_ad_completed().expect("Should complete ad");

    // 5. Verify Reward Count
    assert_eq!(engine.daily_rewarded_count(), 1);

    // 6. Verify Suppression
    assert!(engine.is_suppressed());
    assert!(!engine.can_show(AdMode::Optional));
}
