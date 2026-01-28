//! أداة سطر الأوامر للاختبار
//! CLI tool for testing

use rewarded_ads_engine::{AdEngine, AdInfo, AdMode, AdType, EngineConfig, InMemoryStorage, VERSION, providers::mock::MockProvider};
use std::sync::Arc;

fn main() {
    println!("===========================================");
    println!("  محرك إعلانات الفيديو المكافأة v{}", VERSION);
    println!("  Rewarded Video Ads Engine");
    println!("===========================================\n");

    // تهيئة السجلات
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // إنشاء محرك اختباري
    println!("[*] إنشاء المحرك في وضع الاختبار...");
    let storage = Arc::new(InMemoryStorage::new());
    let config = EngineConfig::test_config();
    let mut engine = AdEngine::new(config, storage);

    // إضافة مزودين وهميين (Mocks)
    let mut admob_mock = MockProvider::new("admob");
    admob_mock.set_next_ad_type(AdType::RewardedVideo);
    engine.add_provider(Box::new(admob_mock.initialized_for_test()));

    let mut unity_mock = MockProvider::new("unity");
    unity_mock.set_next_ad_type(AdType::RewardedVideo);
    engine.add_provider(Box::new(unity_mock.initialized_for_test()));

    let mut applovin_mock = MockProvider::new("applovin");
    applovin_mock.set_next_ad_type(AdType::RewardedVideo);
    engine.add_provider(Box::new(applovin_mock.initialized_for_test()));

    // التهيئة
    if let Err(e) = engine.init() {
        eprintln!("[!] فشل التهيئة: {}", e);
        return;
    }
    println!("[✓] تم تهيئة المحرك بنجاح\n");

    // عرض المعلومات
    println!("معلومات الإصدار:");
    println!("  - إصدار المحرك: {}", VERSION);
    println!("  - الحد اليومي: {}", engine.max_daily_ads());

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

        if !engine.can_show(AdMode::Optional) {
            println!("  [!] لا يمكن عرض المزيد من الإعلانات الاختيارية\n");
            break;
        }

        match engine.select_ad(AdMode::Optional) {
            Ok(decision) => {
                println!("  [✓] تم اختيار إعلان:");
                println!("      - المعرف: {}", decision.ad.id);
                println!("      - المزود: {}", decision.ad.provider_id);
                println!("      - eCPM: ${:.2}", decision.ad.ecpm);
                println!("      - النوع: {:?}", decision.ad.ad_type);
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
                let _ = engine.on_ad_started();
                println!("  [>] بدء العرض...");

                // محاكاة الاكتمال
                let _ = engine.on_ad_completed();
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
            let mut ad = AdInfo::new("admob", "test_ad_1", 30, 5.50).with_type(AdType::RewardedVideo);
            ad.target_countries = vec!["SA".to_string(), "AE".to_string()];
            ad
        },
        {
            let mut ad = AdInfo::new("admob", "test_ad_2", 15, 3.20).with_type(AdType::RewardedVideo);
            ad.target_countries = vec!["EG".to_string(), "JO".to_string()];
            ad
        },
        {
            AdInfo::new("unity", "test_ad_3", 30, 4.80).with_type(AdType::RewardedVideo)
        },
        {
            let mut ad = AdInfo::new("applovin", "test_ad_4", 45, 6.00).with_type(AdType::RewardedVideo);
            ad.target_countries = vec!["US".to_string(), "UK".to_string()];
            ad
        },
        {
            AdInfo::new("admob", "test_ad_5", 20, 2.50).with_type(AdType::RewardedVideo)
        },
    ]
}
