# دليل دمج محرك إعلانات الفيديو المكافأة

هذا الدليل يوضح خطوات دمج المحرك في تطبيقك التجاري خطوة بخطوة.

## الخطوة 1: الإعداد (Setup)

أضف المكتبة لمشروعك. إذا كنت تستخدم Rust:

```toml
[dependencies]
rewarded_ads_engine = { version = "0.1.0" }
```

للمنصات الأخرى (Flutter/Android/iOS)، تأكد من تضمين ملفات الـ Binary الناتجة عن البناء.

## الخطوة 2: ملف التكوين (Configuration)

أنشئ ملف `ads_config.toml` في موارد تطبيقك:

```toml
mode = "production"
max_daily_ads = 3
ad_cooldown_seconds = 3600
enable_debug_logging = true

[providers.admob]
provider_type = "admob"
app_id = "ca-app-pub-xxx"
ad_unit_id = "ca-app-pub-xxx/yyy"
priority = 100

[providers.unity]
provider_type = "unity_ads"
app_id = "1234567"
priority = 90
```

## الخطوة 3: التهيئة (Initialization)

قم بتهيئة المحرك عند تشغيل التطبيق:

```rust
use rewarded_ads_engine::{RewardedAdsEngine, EngineConfig};

fn init_ads() {
    let config = EngineConfig::from_file("ads_config.toml").expect("فشل قراءة التكوين");
    let mut engine = RewardedAdsEngine::new(config);
    engine.init().expect("فشل تهيئة المحرك");

    // الاحتفاظ بنسخة المحرك (Global أو Dependency Injection)
}
```

## الخطوة 4: معالجة الأحداث (Event Handling)

قم بتعيين مستمع للأحداث لمنح المكافآت:

```rust
engine.set_event_listener(Arc::new(MyEventListener {}));

// في مستمع الأحداث:
fn on_event(&self, event: EngineEvent) {
    if let EngineEvent::AdEvent(AdEvent::RewardGranted) = event {
        // منح 50 عملة للمستخدم
        println!("تم منح المكافأة!");
    }
}
```

## الخطوة 5: عرض الإعلان (Showing Ads)

عندما يضغط المستخدم على زر "شاهد لتربح":

```rust
if engine.can_show_ad() {
    match engine.select_ad() {
        Ok(decision) => {
            // 1. أظهر فيديو الإعلان باستخدام SDK الشبكة (AdMob/Unity)
            // decision.ad.provider_ad_id هو المعرف المطلوب للشبكة

            // 2. أبلغ المحرك ببدء العرض
            engine.on_ad_started();

            // 3. عند اكتمال الفيديو بنجاح:
            engine.on_ad_completed();
        }
        Err(e) => {
            // أظهر رسالة: "لا يوجد إعلان متاح حالياً"
        }
    }
} else {
    // أظهر رسالة: "لقد شاهدت الحد الأقصى لليوم، عد غداً!"
}
```

---

## نصائح هامة للإنتاج:
- لا تقم أبداً بمنح المكافأة قبل استلام حدث `RewardGranted`.
- تأكد من حفظ حالة المحرك عند إغلاق التطبيق (يتم ذلك تلقائياً إذا استخدمت `SqliteStorage`).
- في وضع الاختبار (`test mode`) تكون الحدود مرتفعة جداً لتسهيل التطوير.
