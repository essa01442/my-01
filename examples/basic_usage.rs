/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
use rewarded_ads_engine::{
    AdEvent, AdInfo, AdMode, EngineConfig, EngineEvent, EngineEventListener, InMemoryStorage,
    RewardedAdsEngine,
};
use std::sync::Arc;

struct MyListener;
impl EngineEventListener for MyListener {
    fn on_event(&self, event: EngineEvent) {
        match event {
            EngineEvent::AdEvent(AdEvent::RewardGranted { ad_id, .. }) => {
                println!("💰 تم منح المكافأة للإعلان: {}", ad_id);
            }
            _ => {}
        }
    }
}

fn main() {
    let config = EngineConfig::test_config();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);

    engine.set_event_listener(Arc::new(MyListener));

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));

    engine.init().unwrap();

    engine.add_ads(vec![AdInfo::new("p1", "ad_1", 30, 10.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo)]);

    if engine.can_show_ad(AdMode::Optional) {
        if let Ok(decision) = engine.select_ad(AdMode::Optional) {
            println!("🎯 تم اختيار إعلان: {}", decision.ad.id);
            let _ = engine.on_ad_started();
            let _ = engine.on_ad_completed();
        }
    }
}
