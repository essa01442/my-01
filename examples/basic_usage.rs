//! مثال الاستخدام الأساسي
//! Basic usage example
//!
//! شغّل بـ: cargo run --example basic_usage

use rewarded_ads_engine::{AdInfo, AgeRating, EngineConfig, EngineMode, RewardedAdsEngine};

fn main() {
    println!("=== مثال الاستخدام الأساسي ===\n");

    // 1. إنشاء التكوين
    println!("1. إنشاء التكوين...");
    let config = EngineConfig {
        mode: EngineMode::Test,
        max_daily_ads: 3,
        ad_cooldown_seconds: 60,
        max_age_rating: AgeRating::Everyone,
        enable_debug_logging: true,
        ..Default::default()
    };
    println!("   - الحد اليومي: {}", config.max_daily_ads);
    println!("   - فترة الانتظار: {} ثانية", config.ad_cooldown_seconds);

    // 2. إنشاء المحرك
    println!("\n2. إنشاء المحرك...");
    let mut engine = RewardedAdsEngine::new(config);

    // 3. التهيئة
    println!("\n3. تهيئة المحرك...");
    match engine.init() {
        Ok(_) => println!("   ✓ تم التهيئة بنجاح"),
        Err(e) => {
            println!("   ✗ فشل التهيئة: {}", e);
            return;
        }
    }

    // 4. تحديد الدولة
    println!("\n4. تحديد دولة المستخدم...");
    let country = engine.detect_country();
    println!("   - الدولة: {}", country.country_code);
    println!("   - المصدر: {:?}", country.source);

    // يمكن تعيين الدولة يدوياً
    println!("\n   تعيين الدولة يدوياً إلى SA...");
    engine.set_country_manual("SA").unwrap();

    // 5. إضافة إعلانات للكتالوج
    println!("\n5. إضافة إعلانات...");
    let ads = create_sample_ads();
    let count = ads.len();
    engine.add_ads(ads);
    println!("   ✓ تم إضافة {} إعلانات", count);

    // 6. عرض الإعلانات
    println!("\n6. محاكاة عرض الإعلانات...\n");

    while engine.can_show_ad() {
        println!("   --- طلب إعلان ---");
        println!(
            "   المتبقي: {}/{}",
            engine.remaining_ads_today(),
            engine.max_daily_ads()
        );

        match engine.select_ad() {
            Ok(decision) => {
                println!("   ✓ تم اختيار إعلان:");
                println!("     - المعرف: {}", decision.ad.provider_ad_id);
                println!("     - eCPM: ${:.2}", decision.ad.ecpm);
                println!("     - احتياطي: {}", decision.is_fallback);

                // محاكاة بدء العرض
                let _ = engine.on_ad_started();
                println!("   > جاري العرض...");

                // محاكاة اكتمال العرض
                let _ = engine.on_ad_completed();
                println!("   ✓ اكتمل العرض\n");
            }
            Err(e) => {
                println!("   ✗ خطأ: {}\n", e);
                break;
            }
        }
    }

    // 7. الملخص
    println!("=== الملخص ===");
    println!("الإعلانات المعروضة: {}", engine.daily_count());
    println!("===============");
}

fn create_sample_ads() -> Vec<AdInfo> {
    vec![
        // إعلان محلي للسعودية
        {
            let mut ad = AdInfo::new("admob", "sa_ad_1", 30, 8.50);
            ad.target_countries = vec!["SA".to_string()];
            ad.age_rating = AgeRating::Everyone;
            ad
        },
        // إعلان محلي للإمارات
        {
            let mut ad = AdInfo::new("admob", "ae_ad_1", 25, 7.00);
            ad.target_countries = vec!["AE".to_string()];
            ad
        },
        // إعلان عالمي
        {
            let mut ad = AdInfo::new("unity", "global_ad_1", 30, 5.00);
            ad.age_rating = AgeRating::Everyone;
            ad
        },
        // إعلان عالمي آخر
        {
            let ad = AdInfo::new("applovin", "global_ad_2", 20, 4.50);
            ad
        },
    ]
}
