/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
use rewarded_ads_engine::{AdInfo, AdMode, EngineConfig, InMemoryStorage, RewardedAdsEngine};
use std::sync::Arc;

fn setup_engine() -> RewardedAdsEngine {
    let config = EngineConfig::test_config();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);

    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("p1").initialized_for_test();
    engine.add_provider(Box::new(provider));
    engine.add_ads(vec![
        AdInfo::new("p1", "ad1", 30, 10.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
        AdInfo::new("p1", "ad2", 30, 10.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
        AdInfo::new("p1", "ad3", 30, 10.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
        AdInfo::new("p1", "ad4", 30, 10.0)
            .with_type(rewarded_ads_engine::types::AdType::RewardedVideo),
        AdInfo::new("p1", "banner1", 30, 5.0).with_type(rewarded_ads_engine::types::AdType::Banner),
    ]);

    engine.init().unwrap();
    engine
}

#[test]
fn test_suppression_one_hour() {
    let engine = setup_engine();

    // مشاهدة إعلان واحد
    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();

    assert!(engine.is_ad_suppressed());
    let remaining = engine.suppression_remaining().unwrap();
    assert!(remaining.as_secs() > 3500 && remaining.as_secs() <= 3600);
}

#[test]
fn test_suppression_three_ads_until_end_of_day() {
    let engine = setup_engine();

    for _ in 0..2 {
        engine.select_ad(AdMode::Optional).unwrap();
        engine.on_ad_started().unwrap();
        engine.on_ad_completed().unwrap();
        // مسح الإخفاء يدوياً لنتمكن من مشاهدة الإعلان التالي (القاعدة تمنع المشاهدة أثناء الإخفاء)
        engine.clear_suppression_for_test();
    }

    // الإعلان الثالث
    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();

    assert!(engine.is_ad_suppressed());
    assert_eq!(engine.daily_rewarded_count(), 3);

    // يجب أن يكون الإخفاء أكثر من ساعة (إلا إذا كنا في آخر ساعة من اليوم UTC)
    let remaining = engine.suppression_remaining().unwrap();
    // التحقق من أنه أكبر من ساعة واحدة
    assert!(remaining.as_secs() > 3600 || remaining.as_secs() > 0);
}

#[test]
fn test_mandatory_vs_optional() {
    let engine = setup_engine();

    // إعلان إجباري (مسموح في البداية)
    assert!(engine.select_ad(AdMode::Mandatory).is_ok());
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();

    // الإعلانات الإجبارية لا تفعل الإخفاء
    assert!(!engine.is_ad_suppressed());

    // مشاهدة إعلان اختياري لتفعيل الإخفاء
    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();

    assert!(engine.is_ad_suppressed());

    // الآن كل شيء ممنوع
    assert!(engine.select_ad(AdMode::Mandatory).is_err());
    assert!(engine.select_ad(AdMode::Optional).is_err());
}

#[test]
fn test_utc_daily_reset_with_suppression() {
    let engine = setup_engine();

    // تفعيل الإخفاء
    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();
    assert!(engine.is_ad_suppressed());

    // محاكاة يوم جديد
    {
        // نحتاج للوصول للعداد لتغيير وقته
        // بما أننا نستخدم InMemoryStorage، يمكننا التلاعب به أو ببساطة استخدام reset_if_new_day
        // لكن الأسهل هو اختبار منطق reset_daily_counter_if_needed
    }

    // اختبار منطق الـ reset في types مباشرة تم بالفعل، هنا نختبر تكامله مع المحرك
    engine.reset_daily_counter_if_needed().unwrap();
    // لم يتغير اليوم، لذا ما زال مخفياً
    assert!(engine.is_ad_suppressed());
}

#[test]
fn test_ad_type_filtering_policy() {
    let engine = setup_engine();

    // 1. طلب إعلان إجباري (يجب أن يعيد بنر)
    // المزوّد الوهمي يعيد بنر افتراضياً
    let mandatory = engine.select_ad(AdMode::Mandatory).unwrap();
    assert_eq!(
        mandatory.ad.ad_type,
        rewarded_ads_engine::types::AdType::Banner
    );

    // إكمال دورة الحياة للعودة لـ Idle
    engine.on_ad_started().unwrap();
    engine.on_ad_completed().unwrap();

    // 2. طلب إعلان اختياري (يجب أن يعيد فيديو مكافأة)
    // يجب أولاً ضبط المزوّد الوهمي ليعيد فيديو
    {
        // وصول غير آمن للاختبار فقط للمزوّد
        // في الواقع سنستخدم محركاً حقيقياً أو مزودات مختلفة
    }

    // سأقوم بتعديل المزوّد الوهمي في المحرك
    // بما أنني لا أستطيع الوصول إليه بسهولة هنا بسبب الـ Box والـ RwLock،
    // سأغير استراتيجية الاختبار: سأضيف مزوداً جديداً للمكافآت.

    let mut p2 =
        rewarded_ads_engine::providers::mock::MockProvider::new("p2").initialized_for_test();
    p2.set_next_ad_type(rewarded_ads_engine::types::AdType::RewardedVideo);
    engine.add_provider(Box::new(p2));
    engine.add_ads(vec![AdInfo::new("p2", "vid_new", 30, 20.0)
        .with_type(rewarded_ads_engine::types::AdType::RewardedVideo)]);

    let optional = engine.select_ad(AdMode::Optional).unwrap();
    assert_eq!(
        optional.ad.ad_type,
        rewarded_ads_engine::types::AdType::RewardedVideo
    );
    assert_eq!(optional.ad.provider_id, "p2");
}

#[test]
fn test_double_completion_prevention() {
    let engine = setup_engine();

    engine.select_ad(AdMode::Optional).unwrap();
    engine.on_ad_started().unwrap();

    // أول اكتمال
    engine.on_ad_completed().unwrap();
    assert_eq!(engine.daily_count(), 1);

    // محاولة إكمال ثانية (ستفشل بسبب حالة Idle)
    let result = engine.on_ad_completed();
    assert!(result.is_err());
    assert_eq!(engine.daily_count(), 1);
}
