# محرك إعلانات الفيديو المكافأة

<div dir="rtl">

محرك Rust لإدارة إعلانات الفيديو المكافأة (Rewarded Video Ads).

**ملاحظة هامة:** المحرك لا يعرض الإعلانات - هو مدير قرار وجدولة وتحكم فقط. العرض يتم في طبقة المنصة.

## المميزات

- ✅ حد أقصى 3 إعلانات يومياً (قابل للتخصيص)
- ✅ تحديد دولة المستخدم تلقائياً
- ✅ Frequency Capping لمنع تكرار الإعلانات
- ✅ دعم تعدد المزودين (AdMob, Unity Ads, AppLovin)
- ✅ Offline-first - يعمل بدون اتصال
- ✅ متوافق مع GDPR و COPPA
- ✅ مناسب لتطبيقات الأطفال
- ✅ FFI للتكامل مع Flutter و Kotlin و Swift
- ✅ نظام أحداث موحد (Unified Ad Lifecycle Events)
- ✅ إدارة صارمة لحالة الإعلان (Ad Lifecycle State Machine)

## البنية

```
src/
├── lib.rs              # نقطة الدخول الرئيسية
├── types/              # الأنواع والهياكل
│   ├── mod.rs
│   └── config.rs
├── engine/             # المحرك الرئيسي
│   ├── mod.rs
│   └── selector.rs     # منطق اختيار الإعلان
├── country/            # تحديد الدولة
│   └── mod.rs
├── storage/            # التخزين المحلي
│   ├── mod.rs
│   └── sqlite.rs
├── providers/          # واجهات المزودين
│   ├── mod.rs
│   ├── admob.rs
│   └── mock.rs
└── ffi/                # واجهة FFI
    └── mod.rs
```

## التثبيت

أضف للـ `Cargo.toml`:

```toml
[dependencies]
rewarded_ads_engine = { git = "https://github.com/your-repo/rewarded-ads-engine" }
```

## الاستخدام الأساسي

```rust
use rewarded_ads_engine::{RewardedAdsEngine, EngineConfig, AdInfo};

// إنشاء المحرك
let config = EngineConfig::default();
let mut engine = RewardedAdsEngine::new(config);

// التهيئة
engine.init().unwrap();

// التحقق من إمكانية العرض
if engine.can_show_ad() {
    // اختيار إعلان
    match engine.select_ad() {
        Ok(decision) => {
            println!("تم اختيار: {}", decision.ad.id);

            // عرض الإعلان من طبقة المنصة
            engine.on_ad_started().unwrap();

            // بعد اكتمال المشاهدة
            engine.on_ad_completed().unwrap();
        }
        Err(e) => println!("خطأ: {}", e),
    }
}
```

## التكوين

```rust
use rewarded_ads_engine::{EngineConfig, EngineMode, AgeRating, ProviderConfig};

let config = EngineConfig {
    // وضع التشغيل
    mode: EngineMode::Production,

    // الحد الأقصى اليومي
    max_daily_ads: 3,

    // فترة الانتظار بين تكرار نفس الإعلان (بالثواني)
    ad_cooldown_seconds: 3600,

    // الحد الأقصى للتصنيف العمري
    max_age_rating: AgeRating::Everyone,

    // تفعيل السجلات
    enable_debug_logging: false,

    ..Default::default()
};
```

## تحديد الدولة

المحرك يحدد دولة المستخدم تلقائياً بالترتيب التالي:

1. 🥇 شريحة SIM (الأعلى ثقة)
2. 🥈 شبكة الهاتف
3. 🥉 إعدادات الجهاز
4. لغة النظام
5. المنطقة الزمنية (الأضعف)

```rust
// تحديد تلقائي
let country = engine.detect_country();
println!("الدولة: {}", country.country_code);
println!("المصدر: {:?}", country.source);
println!("الثقة: {}%", country.confidence);

// تعيين يدوي
engine.set_country_manual("SA").unwrap();
```

## منطق اختيار الإعلان

1. تصفية الإعلانات غير المناسبة (منتهية، تصنيف عمري، frequency capping)
2. الأولوية للإعلانات المحلية على العالمية
3. ترتيب حسب eCPM (الأعلى أولاً)
4. عند التساوي، ترتيب حسب المدة (الأقصر أولاً)
5. Fallback للإعلانات العالمية عند نفاد المحلية

## واجهة المزود

لإضافة مزود جديد:

```rust
use rewarded_ads_engine::{AdProvider, ProviderError, AdInfo, ProviderConfig};
use async_trait::async_trait;

struct MyProvider {
    // ...
}

#[async_trait]
impl AdProvider for MyProvider {
    fn id(&self) -> &str { "my_provider" }

    fn provider_type(&self) -> &str { "custom" }

    fn is_available(&self) -> bool { true }

    async fn initialize(&mut self, config: &ProviderConfig) -> Result<(), ProviderError> {
        Ok(())
    }

    async fn load(&mut self) -> Result<AdInfo, ProviderError> {
        // تحميل الإعلان
        todo!()
    }

    async fn show(&mut self, ad: &AdInfo) -> Result<(), ProviderError> {
        // عرض الإعلان
        todo!()
    }

    fn ecpm_hint(&self) -> Option<f32> {
        Some(5.0)
    }

    fn cleanup(&mut self) {}
}
```

## التخزين

### SQLite (الافتراضي)

```rust
use rewarded_ads_engine::SqliteStorage;
use std::sync::Arc;

let storage = Arc::new(SqliteStorage::new("ads_data.db").unwrap());
let engine = RewardedAdsEngine::new(config)
    .with_storage(storage);
```

### في الذاكرة (للاختبار)

```rust
use rewarded_ads_engine::InMemoryStorage;
use std::sync::Arc;

let storage = Arc::new(InMemoryStorage::new());
```

البيانات المخزنة:
- `country_code` - رمز الدولة ومصدره
- `daily_count` - عداد الإعلانات اليومي
- `last_reset_timestamp` - وقت آخر إعادة تعيين (Unix UTC)
- `ad_frequency_state` - حالة تكرار الإعلانات

**لا يتم تخزين أي بيانات شخصية.**

## FFI للتكامل

### Flutter (Dart)

```dart
import 'dart:ffi';

final lib = DynamicLibrary.open('librewarded_ads_engine.so');

final init = lib.lookupFunction<Int32 Function(), int Function()>(
  'rewarded_ads_init_default'
);

final canShow = lib.lookupFunction<Bool Function(), bool Function()>(
  'rewarded_ads_can_show'
);

// التهيئة
init();

// التحقق
if (canShow()) {
  // عرض الإعلان
}
```

### Kotlin

```kotlin
external fun rewarded_ads_init_default(): Int
external fun rewarded_ads_can_show(): Boolean

init {
    System.loadLibrary("rewarded_ads_engine")
}

fun initialize() {
    rewarded_ads_init_default()
}

fun canShowAd(): Boolean {
    return rewarded_ads_can_show()
}
```

### Swift

```swift
import RewardedAdsEngine

RewardedAdsEngine.initDefault()

if RewardedAdsEngine.canShow() {
    // عرض الإعلان
}
```

## أوضاع التشغيل

| الوضع | الوصف |
|------|------|
| `Production` | الوضع العادي للإنتاج |
| `Test` | للاختبار - حدود مرتفعة |
| `Disabled` | معطل - لا يعرض إعلانات |

## الأمان والامتثال

- ✅ **GDPR**: لا بيانات شخصية
- ✅ **COPPA**: مناسب للأطفال
- ✅ إعلانات سياقية فقط
- ✅ لا إرسال بيانات خارج الجهاز
- ✅ تصنيف عمري للإعلانات

## سياسة الفشل

- فشل صامت (لا كراش)
- لا إعادة محاولات مزعجة
- سجل Debug محلي اختياري

## الاختبار

```bash
# تشغيل الاختبارات
cargo test

# تشغيل CLI التجريبي
cargo run

# بناء المكتبة
cargo build --release
```

## الإصدارات

- `engine_version`: إصدار المحرك
- `config_version`: إصدار التكوين

## الترخيص

مرخص تحت MIT أو Apache-2.0.

---

**تذكير:** المحرك لا يعرض الإعلانات. هو مدير قرار وجدولة وتحكم فقط.

</div>
