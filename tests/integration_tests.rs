//! اختبارات التكامل
//! Integration tests

use rewarded_ads_engine::{
    create_test_engine, AdInfo, AgeRating, CountrySource, EngineConfig, EngineMode,
    InMemoryStorage, RewardedAdsEngine, Storage,
};
use std::sync::Arc;

fn add_mock_provider(engine: &RewardedAdsEngine, id: &str) {
    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new(id).initialized_for_test();
    engine.add_provider(Box::new(provider));
}

/// اختبار دورة حياة كاملة للمحرك
#[test]
fn test_full_engine_lifecycle() {
    let mut engine = create_test_engine();
    engine.init().unwrap();

    add_mock_provider(&engine, "provider1");
    add_mock_provider(&engine, "provider2");

    // إضافة إعلانات
    let ads = vec![
        AdInfo::new("provider1", "ad1", 30, 5.0),
        AdInfo::new("provider2", "ad2", 15, 10.0),
    ];
    engine.add_ads(ads);

    // التحقق من الحالة الأولية
    assert!(engine.is_initialized());
    assert!(engine.can_show_ad());
    assert_eq!(engine.daily_count(), 0);

    // اختيار وعرض إعلان
    let decision = engine.select_ad().unwrap();
    assert_eq!(decision.ad.provider_ad_id, "ad2"); // الأعلى eCPM

    let _ = engine.on_ad_started();
    let _ = engine.on_ad_completed();

    assert_eq!(engine.daily_count(), 1);
}

/// اختبار الحد اليومي
#[test]
fn test_daily_limit_enforcement() {
    let mut config = EngineConfig::test_config();
    config.max_daily_ads = 2;

    let mut engine = RewardedAdsEngine::new(config);
    engine.init().unwrap();

    // إضافة مزود
    add_mock_provider(&engine, "test");

    // إضافة إعلانات كافية
    let ads: Vec<_> = (0..5)
        .map(|i| AdInfo::new("test", format!("ad{}", i), 30, 5.0))
        .collect();
    engine.add_ads(ads);

    // عرض حتى الحد
    for _ in 0..2 {
        assert!(engine.can_show_ad());
        let _ = engine.select_ad().unwrap();
        let _ = engine.on_ad_started();
        let _ = engine.on_ad_completed();
    }

    // التحقق من الوصول للحد
    assert!(!engine.can_show_ad());
    assert!(engine.select_ad().is_err());
}

/// اختبار Frequency Capping
#[test]
fn test_frequency_capping() {
    let mut config = EngineConfig::test_config();
    config.ad_cooldown_seconds = 3600; // ساعة

    let mut engine = RewardedAdsEngine::new(config);
    engine.init().unwrap();

    // إعلان واحد فقط
    add_mock_provider(&engine, "test");
    engine.add_ads(vec![AdInfo::new("test", "single_ad", 30, 5.0)]);

    // العرض الأول
    let _decision1 = engine.select_ad().unwrap();
    let _ = engine.on_ad_started();
    let _ = engine.on_ad_completed();

    // العرض الثاني يجب أن يفشل (نفس الإعلان في فترة الانتظار)
    let result = engine.select_ad();
    assert!(result.is_err());
}

/// اختبار اختيار الإعلان حسب eCPM
#[test]
fn test_ecpm_based_selection() {
    let mut engine = create_test_engine();
    engine.init().unwrap();

    add_mock_provider(&engine, "low");
    add_mock_provider(&engine, "high");
    add_mock_provider(&engine, "med");

    let ads = vec![
        AdInfo::new("low", "low_ecpm", 30, 1.0),
        AdInfo::new("high", "high_ecpm", 30, 10.0),
        AdInfo::new("med", "med_ecpm", 30, 5.0),
    ];
    engine.add_ads(ads);

    let decision = engine.select_ad().unwrap();
    assert_eq!(decision.ad.provider_ad_id, "high_ecpm");
}

/// اختبار اختيار الإعلان حسب المدة
#[test]
fn test_duration_based_selection_on_equal_ecpm() {
    let mut engine = create_test_engine();
    engine.init().unwrap();

    add_mock_provider(&engine, "long");
    add_mock_provider(&engine, "short");
    add_mock_provider(&engine, "med");

    let ads = vec![
        AdInfo::new("long", "long_ad", 60, 5.0),
        AdInfo::new("short", "short_ad", 15, 5.0),
        AdInfo::new("med", "med_ad", 30, 5.0),
    ];
    engine.add_ads(ads);

    let decision = engine.select_ad().unwrap();
    assert_eq!(decision.ad.provider_ad_id, "short_ad");
}

/// اختبار فلترة التصنيف العمري
#[test]
fn test_age_rating_filter() {
    let mut config = EngineConfig::test_config();
    config.max_age_rating = AgeRating::Everyone;

    let mut engine = RewardedAdsEngine::new(config);
    engine.init().unwrap();

    add_mock_provider(&engine, "test");

    let mut mature_ad = AdInfo::new("test", "mature", 30, 100.0);
    mature_ad.age_rating = AgeRating::Age18Plus;

    let mut safe_ad = AdInfo::new("test", "safe", 30, 1.0);
    safe_ad.age_rating = AgeRating::Everyone;

    engine.add_ads(vec![mature_ad, safe_ad]);

    let decision = engine.select_ad().unwrap();
    assert_eq!(decision.ad.provider_ad_id, "safe");
}

/// اختبار الإعلانات المحلية مقابل العالمية
#[test]
fn test_local_vs_global_ads() {
    let mut engine = create_test_engine();
    engine.init().unwrap();

    // تعيين دولة يدوياً
    engine.set_country_manual("SA").unwrap();

    add_mock_provider(&engine, "local");
    add_mock_provider(&engine, "global");

    let mut local_ad = AdInfo::new("local", "local_ad", 30, 5.0);
    local_ad.target_countries = vec!["SA".to_string()];

    let global_ad = AdInfo::new("global", "global_ad", 30, 10.0);

    engine.add_ads(vec![local_ad, global_ad]);

    let decision = engine.select_ad().unwrap();
    // يجب اختيار المحلي رغم أن العالمي له eCPM أعلى
    assert_eq!(decision.ad.provider_ad_id, "local_ad");
    assert!(!decision.is_fallback);
}

/// اختبار Fallback للعالمي
#[test]
fn test_global_fallback() {
    let mut engine = create_test_engine();
    engine.init().unwrap();

    engine.set_country_manual("SA").unwrap();

    add_mock_provider(&engine, "other");
    add_mock_provider(&engine, "global");

    let mut other_local = AdInfo::new("other", "other_local", 30, 10.0);
    other_local.target_countries = vec!["US".to_string()];

    let global_ad = AdInfo::new("global", "global_ad", 30, 5.0);

    engine.add_ads(vec![other_local, global_ad]);

    let decision = engine.select_ad().unwrap();
    assert_eq!(decision.ad.provider_ad_id, "global_ad");
    assert!(decision.is_fallback);
}

/// اختبار وضع التعطيل
#[test]
fn test_disabled_mode() {
    let mut config = EngineConfig::default();
    config.mode = EngineMode::Disabled;

    let mut engine = RewardedAdsEngine::new(config);
    engine.init().unwrap();

    assert!(!engine.can_show_ad());
}

/// اختبار التخزين المخصص
#[test]
fn test_custom_storage() {
    let storage = Arc::new(InMemoryStorage::new());

    let config = EngineConfig::test_config();
    let mut engine = RewardedAdsEngine::new(config).with_storage(storage.clone());
    engine.init().unwrap();

    add_mock_provider(&engine, "test");
    engine.add_ads(vec![AdInfo::new("test", "ad1", 30, 5.0)]);

    let _ = engine.select_ad();
    let _ = engine.on_ad_started();
    let _ = engine.on_ad_completed();

    // التحقق من حفظ العداد
    let counter = storage.load_daily_counter().unwrap().unwrap();
    assert_eq!(counter.count, 1);
}

/// اختبار مسح البيانات
#[test]
fn test_clear_data() {
    let mut engine = create_test_engine();
    engine.init().unwrap();

    add_mock_provider(&engine, "test");
    engine.add_ads(vec![AdInfo::new("test", "ad1", 30, 5.0)]);

    let _ = engine.select_ad();
    let _ = engine.on_ad_started();
    let _ = engine.on_ad_completed();

    assert_eq!(engine.daily_count(), 1);

    engine.clear_all_data().unwrap();

    assert_eq!(engine.daily_count(), 0);
}

/// اختبار معلومات الإصدار
#[test]
fn test_version_info() {
    let mut engine = create_test_engine();
    engine.init().unwrap();

    let version = engine.version_info();
    assert!(!version.engine_version.is_empty());
    assert_eq!(version.engine_version, env!("CARGO_PKG_VERSION"));
}

/// اختبار تعيين الدولة يدوياً
#[test]
fn test_manual_country_override() {
    let mut engine = create_test_engine();
    engine.init().unwrap();

    engine.set_country_manual("EG").unwrap();

    let country = engine.detect_country();
    assert_eq!(country.country_code, "EG");
    assert_eq!(country.source, CountrySource::Manual);
    assert_eq!(country.confidence, 100);
}

/// اختبار رفض التعيين اليدوي عند التعطيل
#[test]
fn test_manual_override_disabled() {
    let mut config = EngineConfig::test_config();
    config.country_detection.allow_manual_override = false;

    let mut engine = RewardedAdsEngine::new(config);
    engine.init().unwrap();

    let result = engine.set_country_manual("EG");
    assert!(result.is_err());
}
