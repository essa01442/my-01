use rewarded_ads_engine::{
    AdEvent, AdInfo, EngineConfig, EngineEvent, EngineEventListener, ProviderConfig,
    RewardedAdsEngine,
};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// تطبيق تجريبي يمثل تكامل حقيقي (Commercial Integration Example)
struct MyApp {
    user_balance: u32,
}

impl MyApp {
    fn new() -> Self {
        Self { user_balance: 0 }
    }

    fn add_balance(&mut self, amount: u32) {
        self.user_balance += amount;
        println!(
            "💰 MyApp: تم تحديث رصيد المستخدم: {} عملة",
            self.user_balance
        );
    }
}

/// مستمع للأحداث يربط المحرك بالتطبيق
struct AdsHandler {
    app: Arc<Mutex<MyApp>>,
}

impl EngineEventListener for AdsHandler {
    fn on_event(&self, event: EngineEvent) {
        match event {
            EngineEvent::AdEvent(AdEvent::RewardGranted) => {
                let mut app = self.app.lock().unwrap();
                app.add_balance(50);
            }
            EngineEvent::AdEvent(AdEvent::Started) => {
                println!("🎬 AdsHandler: الإعلان بدأ، يتم كتم صوت التطبيق...");
            }
            EngineEvent::AdEvent(AdEvent::Completed) => {
                println!("✅ AdsHandler: اكتمل العرض بنجاح.");
            }
            EngineEvent::AdEvent(AdEvent::Failed(code)) => {
                println!("❌ AdsHandler: فشل الإعلان! كود الخطأ: {:?}", code);
            }
            _ => {}
        }
    }
}

fn main() {
    println!("--- بداية العرض التجاري (Phase 3) ---");

    // 1. إعداد التطبيق والمحرك
    let my_app = Arc::new(Mutex::new(MyApp::new()));

    let mut config = EngineConfig::default();
    config.enable_debug_logging = true;
    config.max_daily_ads = 5;

    // إضافة مزود وهمي كمثال
    config
        .providers
        .insert("mock_p1".to_string(), ProviderConfig::default());

    let mut engine = RewardedAdsEngine::new(config);

    // إضافة المزود الفعلي للمحرك
    let provider =
        rewarded_ads_engine::providers::mock::MockProvider::new("mock_p1").initialized_for_test();
    engine.add_provider(Box::new(provider));

    // 2. تعيين معالج الأحداث
    let handler = Arc::new(AdsHandler {
        app: my_app.clone(),
    });
    engine.set_event_listener(handler);

    // 3. التهيئة
    engine.init().expect("فشل تهيئة المحرك");

    // محاكاة وجود إعلانات من السيرفر
    engine.add_ads(vec![AdInfo::new("mock_p1", "ad_commercial_1", 15, 10.0)]);

    println!("--- محاكاة رحلة المستخدم ---");

    // 4. طلب إعلان
    if engine.can_show_ad() {
        println!("🔎 المستخدم يطلب إعلاناً...");
        match engine.select_ad() {
            Ok(decision) => {
                println!(
                    "🎯 تم اختيار إعلان: {} من مزود: {}",
                    decision.ad.id, decision.ad.provider_id
                );

                // محاكاة العرض
                let _ = engine.on_ad_started();

                println!("⏳ جاري تشغيل الفيديو (3 ثواني محاكاة)...");
                thread::sleep(Duration::from_secs(3));

                // العرض انتهى
                let _ = engine.on_ad_completed();
            }
            Err(e) => println!("⚠️ لم يتم العثور على إعلان: {:?}", e),
        }
    }

    println!("--- نهاية العرض ---");
    let final_balance = my_app.lock().unwrap().user_balance;
    println!("الرصيد النهائي: {} عملة", final_balance);
}
