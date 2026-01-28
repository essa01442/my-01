# دليل الدمج البرمجي (Integration Guide)

<div dir="rtl">

يوضح هذا الدليل كيفية دمج محرك الإعلانات (v1.0.0) في تطبيقاتك باستخدام واجهة FFI (C ABI).

---

## 1. المفاهيم الأساسية

يعمل المحرك كـ "صندوق أسود" لقرارات الإعلانات. هو لا يعرف كيف يرسم الإعلان، ولكنه يخبرك **متى** وماذا تعرض.

### دورة حياة الإعلان (Ad Lifecycle)
يجب اتباع هذا التسلسل بدقة لضمان صحة السياسات:
1.  `select_ad`: يختار الإعلان ويحمله.
2.  `on_ad_started`: تستدعيها المنصة عند بدء ظهور الإعلان على الشاشة.
3.  `on_ad_completed`: تستدعيها المنصة عند انتهاء عرض الفيديو بالكامل.
4.  `on_ad_failed`: تستدعيها في حال فشل العرض لأي سبب تقني.

---

## 2. خطوات الدمج

### أ. تهيئة المحرك
يجب تهيئة المحرك مرة واحدة عند تشغيل التطبيق:
```c
int status = rewarded_ads_init_minimal();
if (status == 0) {
    // المحرك جاهز
}
```

### ب. عرض بنر (Mandatory)
في المكان المخصص للبنر، اسأل المحرك:
```c
if (rewarded_ads_can_show(0)) { // 0 = Mandatory
    if (rewarded_ads_select_with_mode(0) == 0) {
        char* ad_json = rewarded_ads_get_last_result();
        // 1. فك شفرة JSON
        // 2. اطلب البنر من AdMob باستخدام المعرفات الموجودة في JSON
        // 3. rewarded_ads_free_string(ad_json);
        rewarded_ads_on_started();
    }
}
```

### ج. فيديو مكافأة (Optional)
عندما يضغط المستخدم على زر "إزالة الإعلانات":
```c
if (rewarded_ads_select_with_mode(1) == 0) { // 1 = Optional
    // ... احصل على البيانات واعرض الفيديو ...
}
```
**هام:** عند انتهاء الفيديو، يجب استدعاء `rewarded_ads_on_completed()` لتفعيل نظام الإخفاء (Suppression).

---

## 3. إدارة الذاكرة (Memory Management)

عند استخدام أي دالة تعيد `char*` (مثل `rewarded_ads_get_last_result`), يجب عليك تحرير هذه السلسلة بعد الانتهاء منها باستخدام:
```c
rewarded_ads_free_string(ptr);
```
هذا يضمن عدم حدوث تسريب في الذاكرة (Memory Leak).

---

## 4. أمثلة كاملة لكل منصة

يمكنك العثور على أمثلة كاملة في مجلد `examples/integration/`:
- `android_kotlin.kt`
- `ios_swift.swift`
- `flutter_dart.dart`

</div>
