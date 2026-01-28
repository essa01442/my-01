use rewarded_ads_engine::{AdEngine, AdMode, EngineConfig, InMemoryStorage, AdInfo, AdType, providers::mock::MockProvider};
use std::sync::Arc;

fn main() {
    // 1. Setup
    let storage = Arc::new(InMemoryStorage::new());
    let config = EngineConfig::test_config();
    let mut engine = AdEngine::new(config, storage);

    // 2. Add some mock providers and ads (In a real app, this comes from config)
    let mut admob_mock = MockProvider::new("admob");
    admob_mock.set_next_ad_type(AdType::RewardedVideo);
    engine.add_provider(Box::new(admob_mock.initialized_for_test()));

    engine.add_ads(vec![
        AdInfo::new("admob", "unit_admob", 30, 15.0).with_type(AdType::RewardedVideo),
    ]);

    // 3. Initialize
    engine.init().expect("Failed to initialize engine");

    println!("Engine initialized.");

    // 4. Check if we can show an optional ad
    if engine.can_show(AdMode::Optional) {
        println!("Optional ad is available.");

        // 5. Select an ad
        match engine.select_ad(AdMode::Optional) {
            Ok(_) => {
                let ad = engine.get_current_ad_result().unwrap();
                println!("Selected Ad from {}: {}", ad.provider_id, ad.ad_id);

                // 6. Simulate lifecycle
                engine.on_ad_started().unwrap();
                println!("Ad started...");

                engine.on_ad_completed().unwrap();
                println!("Ad completed! Reward granted.");
            }
            Err(e) => println!("Failed to select ad: {:?}", e),
        }
    } else {
        println!("Ad is suppressed. Remaining: {:?}", engine.suppression_remaining());
    }

    println!("Daily rewarded count: {}", engine.daily_rewarded_count());
}
