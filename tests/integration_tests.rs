/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
use rewarded_ads_engine::{
    create_test_engine, AdInfo, AdMode, AgeRating, CountrySource, EngineConfig, EngineMode,
    InMemoryStorage, RewardedAdsEngine,
};
use std::sync::Arc;

fn add_mock_provider(engine: &RewardedAdsEngine, id: &str) {
    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new(id).initialized_for_test();
    engine.add_provider(Box::new(provider));
}

#[test]
fn test_full_engine_lifecycle() {
    let mut engine = create_test_engine();
    add_mock_provider(&engine, "provider1");
    add_mock_provider(&engine, "provider2");
    engine.init().unwrap();

    let ads = vec![
        AdInfo::new("provider1", "ad1", 30, 5.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
        AdInfo::new("provider2", "ad2", 15, 10.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
    ];
    engine.add_ads(ads);

    assert!(engine.can_show_ad(AdMode::Optional));
    assert_eq!(engine.daily_count(), 0);

    let decision = engine.select_ad(AdMode::Optional).unwrap();
    assert_eq!(decision.ad.provider_id, "provider2");

    let _ = engine.on_ad_started();
    let _ = engine.on_ad_completed();

    assert_eq!(engine.daily_count(), 1);
}

#[test]
fn test_daily_limit_enforcement() {
    let mut config = EngineConfig::test_config();
    config.max_daily_ads = 2;

    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    add_mock_provider(&engine, "test");
    engine.init().unwrap();

    let ads: Vec<_> = (0..5)
        .map(|i| {
            AdInfo::new("test", format!("ad{}", i), 30, 5.0)
                .with_type(rewarded_ads_engine::types::AdType::RewardedVideo)
        })
        .collect();
    engine.add_ads(ads);

    for _ in 0..2 {
        assert!(engine.can_show_ad(AdMode::Optional));
        let _ = engine.select_ad(AdMode::Optional).unwrap();
        let _ = engine.on_ad_started();
        let _ = engine.on_ad_completed();
        // التجاوز لتتمكن من المشاهدة التالية (لأن المشاهدة الأولى تُفعل الـ suppression)
        engine.clear_suppression_for_test();
    }

    assert!(!engine.can_show_ad(AdMode::Optional));
    assert!(engine.select_ad(AdMode::Optional).is_err());
}

#[test]
fn test_frequency_capping() {
    let mut config = EngineConfig::test_config();
    config.ad_cooldown_seconds = 3600;

    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    add_mock_provider(&engine, "test");
    engine.init().unwrap();

    engine.add_ads(vec![AdInfo::new("test", "mock_ad_1", 30, 5.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo)]);

    let _ = engine.select_ad(AdMode::Optional).unwrap();
    let _ = engine.on_ad_started();
    let _ = engine.on_ad_completed();

    let result = engine.select_ad(AdMode::Optional);
    assert!(result.is_err());
}

#[test]
fn test_ecpm_based_selection() {
    let mut engine = create_test_engine();
    add_mock_provider(&engine, "low");
    add_mock_provider(&engine, "high");
    add_mock_provider(&engine, "med");
    engine.init().unwrap();

    let ads = vec![
        AdInfo::new("low", "low_ecpm", 30, 1.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
        AdInfo::new("high", "high_ecpm", 30, 10.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
        AdInfo::new("med", "med_ecpm", 30, 5.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
    ];
    engine.add_ads(ads);

    let decision = engine.select_ad(AdMode::Optional).unwrap();
    assert_eq!(decision.ad.provider_id, "high");
}

#[test]
fn test_age_rating_filter() {
    let mut config = EngineConfig::test_config();
    config.max_age_rating = AgeRating::Everyone;

    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    add_mock_provider(&engine, "test");
    engine.init().unwrap();

    let mut mature_ad = AdInfo::new("test", "mature", 30, 100.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo);
    mature_ad.age_rating = AgeRating::Age18Plus;

    let mut safe_ad = AdInfo::new("test", "safe", 30, 1.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo);
    safe_ad.age_rating = AgeRating::Everyone;

    engine.add_ads(vec![mature_ad, safe_ad]);

    let decision = engine.select_ad(AdMode::Optional).unwrap();
    assert_eq!(decision.ad.provider_ad_id, "mock_ad_1");
}

#[test]
fn test_local_vs_global_ads() {
    let mut engine = create_test_engine();
    add_mock_provider(&engine, "local");
    add_mock_provider(&engine, "global");
    engine.init().unwrap();

    engine.set_country_manual("SA").unwrap();

    let mut local_ad = AdInfo::new("local", "local_ad", 30, 5.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo);
    local_ad.target_countries = vec!["SA".to_string()];

    let global_ad = AdInfo::new("global", "global_ad", 30, 10.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo);

    engine.add_ads(vec![local_ad, global_ad]);

    let decision = engine.select_ad(AdMode::Optional).unwrap();
    assert_eq!(decision.ad.provider_id, "local");
    assert!(!decision.is_fallback);
}

#[test]
fn test_disabled_mode() {
    let mut config = EngineConfig::default();
    config.mode = EngineMode::Disabled;

    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    engine.init().unwrap();

    assert!(!engine.can_show_ad(AdMode::Optional));
}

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
