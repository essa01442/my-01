/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! أداة سطر الأوامر للاختبار
//! CLI tool for testing

use rewarded_ads_engine::{create_test_engine, AdInfo, VERSION};

fn main() {
    println!("===========================================");
    println!("  محرك إعلانات الفيديو المكافأة v{}", VERSION);
    println!("  Rewarded Video Ads Engine");
    println!("===========================================\n");

    // تهيئة السجلات
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // إنشاء محرك اختباري
    println!("[*] إنشاء المحرك في وضع الاختبار...");
    let mut engine = create_test_engine();

    // التهيئة
    if let Err(e) = engine.init() {
        eprintln!("[!] فشل التهيئة: {}", e);
        return;
    }
    println!("[✓] تم تهيئة المحرك بنجاح\n");

    // عرض المعلومات
    let version_info = engine.version_info();
    println!("معلومات الإصدار:");
    println!("  - إصدار المحرك: {}", version_info.engine_version);
    println!("  - إصدار التكوين: {}", version_info.config_version);
    println!("  - الحد اليومي: {}", engine.max_daily_ads());
    println!("  - وضع التشغيل: {:?}\n", engine.mode());

    // تحديد الدولة
    println!("[*] تحديد دولة المستخدم...");
    let country = engine.detect_country();
    println!("  - رمز الدولة: {}", country.country_code);
    println!("  - المصدر: {:?}", country.source);
    println!("  - الثقة: {}%\n", country.confidence);

    // إضافة إعلانات تجريبية
    println!("[*] إضافة إعلانات تجريبية...");
    let test_ads = create_test_ads();
    let count = test_ads.len();
    engine.add_ads(test_ads);
    println!("[✓] تم إضافة {} إعلانات\n", count);

    // محاكاة عرض الإعلانات
    println!("[*] محاكاة عرض الإعلانات...\n");

    for i in 1..=4 {
        println!("--- المحاولة {} ---", i);
        println!(
            "  العدد الحالي: {}/{}",
            engine.daily_count(),
            engine.max_daily_ads()
        );
        println!("  المتبقي: {}", engine.remaining_ads_today());

        if !engine.can_show_ad() {
            println!("  [!] لا يمكن عرض المزيد من الإعلانات\n");
            break;
        }

        match engine.select_ad() {
            Ok(decision) => {
                println!("  [✓] تم اختيار إعلان:");
                println!("      - المعرف: {}", decision.ad.provider_ad_id);
                println!("      - المزود: {}", decision.ad.provider_id);
                println!("      - eCPM: ${:.2}", decision.ad.ecpm);
                println!("      - المدة: {} ثانية", decision.ad.duration_seconds);
                println!(
                    "      - احتياطي: {}",
                    if decision.is_fallback {
                        "نعم"
                    } else {
                        "لا"
                    }
                );
                println!("      - السبب: {:?}", decision.reason);

                // محاكاة العرض
                engine.on_ad_started();
                println!("  [>] بدء العرض...");

                // محاكاة الاكتمال
                engine.on_ad_completed();
                println!("  [✓] اكتمل العرض\n");
            }
            Err(e) => {
                println!("  [!] خطأ: {}\n", e);
            }
        }
    }

    // الملخص النهائي
    println!("===========================================");
    println!("الملخص:");
    println!("  - الإعلانات المعروضة اليوم: {}", engine.daily_count());
    println!("  - المتبقي: {}", engine.remaining_ads_today());
    println!("===========================================");
}

fn create_test_ads() -> Vec<AdInfo> {
    vec![
        {
            let mut ad = AdInfo::new("admob", "test_ad_1", 30, 5.50);
            ad.target_countries = vec!["SA".to_string(), "AE".to_string()];
            ad
        },
        {
            let mut ad = AdInfo::new("admob", "test_ad_2", 15, 3.20);
            ad.target_countries = vec!["EG".to_string(), "JO".to_string()];
            ad
        },
        {
            let mut ad = AdInfo::new("unity", "test_ad_3", 30, 4.80);
            // عالمي - بدون دول محددة
            ad
        },
        {
            let mut ad = AdInfo::new("applovin", "test_ad_4", 45, 6.00);
            ad.target_countries = vec!["US".to_string(), "UK".to_string()];
            ad
        },
        {
            let mut ad = AdInfo::new("admob", "test_ad_5", 20, 2.50);
            // عالمي
            ad
        },
    ]
}
