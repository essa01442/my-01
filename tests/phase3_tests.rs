/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
use chrono::Timelike;
use rewarded_ads_engine::{AdInfo, AdMode, EngineConfig, InMemoryStorage, RewardedAdsEngine};
use std::sync::Arc;

#[test]
fn test_suppression_one_hour() {
    let config = EngineConfig::test_config();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);

    engine.init().unwrap();
    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));
    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)]);

    // 1. لا يوجد إخفاء حالياً
    assert!(!engine.is_ad_suppressed());

    // 2. مشاهدة إعلان اختياري واحد
    let _ = engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();

    // 3. يجب أن يكون الإخفاء مفعلاً (لمدة ساعة)
    assert!(engine.is_ad_suppressed());
    assert!(engine.daily_rewarded_count() == 1);

    let remaining = engine.suppression_remaining().unwrap();
    assert!(remaining.as_secs() > 3500 && remaining.as_secs() <= 3600);

    // 4. محاولة طلب إعلان إجباري أثناء الإخفاء (يجب أن يفشل)
    let result = engine.select_ad(AdMode::Mandatory);
    assert!(result.is_err());
}

#[test]
fn test_suppression_three_ads_until_end_of_day() {
    let config = EngineConfig::test_config();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    engine.init().unwrap();

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));
    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)]);

    // مشاهدة 3 إعلانات
    for i in 0..3 {
        let _ = engine.select_ad(AdMode::Optional).unwrap();
        engine.on_ad_started().unwrap();
        engine.on_ad_completed().unwrap();
        // محاكاة مرور الوقت بمسح الإخفاء لنتمكن من مشاهدة الإعلان التالي (إلا الأخير)
        if i < 2 {
            engine.clear_suppression_for_test();
        }
    }

    assert!(engine.daily_rewarded_count() == 3);
    assert!(engine.is_ad_suppressed());

    // التأكد أن الوقت المتبقي أكبر من ساعة (بافتراض أن اليوم لم ينتهِ فجأة)
    let remaining = engine.suppression_remaining().unwrap();
    // إذا كان التوقيت الآن قبل 23:00 UTC، فالمتبقي أكثر من ساعة
    // للتبسيط، سنتحقق أنه موجود فقط.
    assert!(remaining.as_secs() > 3600 || chrono::Utc::now().hour() == 23);
}

#[test]
fn test_mandatory_vs_optional() {
    let mut config = EngineConfig::test_config();
    config.max_daily_ads = 1; // حد المزوّد للمكافأة
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);
    engine.init().unwrap();

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));
    engine.add_ads(vec![AdInfo::new("p1", "ad1", 30, 10.0)]);

    // الإعلان الإجباري لا ينقص من العداد اليومي (حسب Phase 3: بدون حد عددي)
    // ولكن الـ daily_count في Phase 2 كان عاماً.
    // قمت بتعديل المحرك في الخطوة السابقة ليكون الـ daily_count فقط للـ Optional.

    for _ in 0..10 {
        let _ = engine.select_ad(AdMode::Mandatory).unwrap();
        engine.on_ad_started().unwrap();
        engine.on_ad_completed().unwrap();
    }

    assert_eq!(engine.daily_count(), 0); // لم يتأثر
    assert!(!engine.is_ad_suppressed());

    // الآن مشاهدة اختياري
    let _ = engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();

    assert_eq!(engine.daily_count(), 1);
    assert!(engine.is_ad_suppressed());
}
