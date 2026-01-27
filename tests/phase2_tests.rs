use rewarded_ads_engine::{
    AdEvent, AdInfo, EngineConfig, EngineEvent, EngineEventListener, RewardedAdsEngine,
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
fn test_phase2_event_flow() {
    let mut config = EngineConfig::test_config();
    config.max_daily_ads = 5;
    let mut engine = RewardedAdsEngine::new(config);

    let events = Arc::new(Mutex::new(Vec::new()));
    let listener = Arc::new(TestListener {
        events: events.clone(),
    });
    engine.set_event_listener(listener);

    engine.init().unwrap();

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));

    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)]);

    // 1. اختيار إعلان -> Loaded
    let _ = engine.select_ad().unwrap();
    {
        let evs = events.lock().unwrap();
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0], AdEvent::Loaded);
    }

    // 2. بدء الإعلان -> Started
    let _ = engine.on_ad_started();
    {
        let evs = events.lock().unwrap();
        assert_eq!(evs.len(), 2);
        assert_eq!(evs[1], AdEvent::Started);
    }

    // 3. اكتمال الإعلان -> Completed & RewardGranted
    let _ = engine.on_ad_completed();
    {
        let evs = events.lock().unwrap();
        assert_eq!(evs.len(), 4);
        assert_eq!(evs[2], AdEvent::Completed);
        assert_eq!(evs[3], AdEvent::RewardGranted);
    }
}

#[test]
fn test_frequency_capping_logic() {
    let mut config = EngineConfig::test_config();
    config.ad_cooldown_seconds = 60;
    let mut engine = RewardedAdsEngine::new(config);
    engine.init().unwrap();

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));

    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)]);

    // أول مشاهدة
    let _ = engine.select_ad().unwrap();
    let _ = engine.on_ad_started();
    let _ = engine.on_ad_completed();

    // محاولة مشاهدة نفس الإعلان فوراً
    let result = engine.select_ad();
    assert!(result.is_err(), "يجب أن يفشل بسبب الـ Cooldown");
}

#[test]
fn test_fallback_logic() {
    let config = EngineConfig::test_config();
    let mut engine = RewardedAdsEngine::new(config);
    engine.init().unwrap();

    let p1 = rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    let p2 = rewarded_ads_engine::providers::mock::MockProvider::new("p2").initialized_for_test();
    engine.add_provider(Box::new(p1));
    engine.add_provider(Box::new(p2));

    // إعلان عالي الـ eCPM ولكنه يستهدف US فقط
    let mut ad1 = AdInfo::new("p1", "ad_us", 30, 100.0);
    ad1.target_countries = vec!["US".to_string()];

    // إعلان احتياطي عالمي
    let ad2 = AdInfo::new("p2", "ad_global", 30, 10.0);

    engine.add_ads(vec![ad1, ad2]);

    // إذا كنا في دولة غير US (مثلاً GLOBAL افتراضياً)
    let decision = engine.select_ad().unwrap();
    assert_eq!(
        decision.ad.provider_ad_id, "ad_global",
        "يجب اختيار الإعلان العالمي كاحتياطي"
    );
}

#[test]
fn test_lifecycle_state_machine() {
    let config = EngineConfig::test_config();
    let mut engine = RewardedAdsEngine::new(config);
    engine.init().unwrap();

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));
    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)]);

    // 1. لا يمكن البدء قبل الاختيار
    assert!(engine.on_ad_started().is_err());

    // 2. الاختيار بنجاح -> Loaded
    let _ = engine.select_ad().unwrap();

    // 3. لا يمكن الاختيار مرة أخرى وهو Loaded
    let result = engine.select_ad();
    assert!(result.is_err());

    // 4. البدء -> Started
    let _ = engine.on_ad_started();

    // 5. الإكمال -> Completed -> RewardGranted -> Idle
    let _ = engine.on_ad_completed();

    // 6. الآن يمكن الاختيار مرة أخرى (Idle)
    let _ = engine.select_ad().unwrap();
}
