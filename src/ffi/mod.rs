//! واجهة FFI للتكامل مع المنصات الأخرى
//! FFI interface for platform integration
//!
//! هذه الواجهة توفر دوال C متوافقة للاستخدام من:
//! - Flutter (عبر dart:ffi)
//! - Kotlin (عبر JNI)
//! - Swift (عبر C interop)

use crate::engine::{EngineEventListener, RewardedAdsEngine};
use crate::types::config::EngineConfig;
use crate::types::{AdErrorCode, AdEvent, EngineEvent};
use std::ffi::{c_char, c_int, CStr, CString};
use std::ptr;
use std::sync::{Arc, Mutex, OnceLock};

/// المحرك العام
static ENGINE: OnceLock<Arc<Mutex<RewardedAdsEngine>>> = OnceLock::new();

/// نوع وظيفة الـ Callback للأحداث
pub type FfiEventCallback = unsafe extern "C" fn(event_type: c_int, data: *const c_char);

/// مستمع الأحداث لـ FFI
struct FfiEventListener {
    callback: FfiEventCallback,
}

impl EngineEventListener for FfiEventListener {
    fn on_event(&self, event: EngineEvent) {
        if let EngineEvent::AdEvent(ad_event) = event {
            let event_type = match ad_event {
                AdEvent::Loaded => 1,
                AdEvent::Started => 2,
                AdEvent::Completed => 3,
                AdEvent::RewardGranted => 4,
                AdEvent::Failed(_) => 5,
            };

            let data = match ad_event {
                AdEvent::Failed(code) => {
                    CString::new(format!(r#"{{"error_code": {}}}"#, code as i32)).unwrap_or_default()
                }
                _ => CString::new("{}").unwrap_or_default(),
            };

            unsafe {
                (self.callback)(event_type, data.as_ptr());
            }
        }
    }
}

/// تحرير نتيجة المزود
///
/// # Safety
/// يجب أن يكون المؤشر صالحاً
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_free_provider_result(result: *mut FfiProviderResult) {
    if !result.is_null() {
        let result = Box::from_raw(result);
        if !result.provider_id.is_null() {
            let _ = CString::from_raw(result.provider_id);
        }
        if !result.message.is_null() {
            let _ = CString::from_raw(result.message);
        }
    }
}

/// نتيجة FFI
#[repr(C)]
pub struct FfiResult {
    pub success: bool,
    pub error_code: c_int,
    pub message: *mut c_char,
}

impl FfiResult {
    fn success() -> Self {
        Self {
            success: true,
            error_code: 0,
            message: ptr::null_mut(),
        }
    }

    fn error(code: AdErrorCode, msg: &str) -> Self {
        let message = CString::new(msg).unwrap_or_default();
        Self {
            success: false,
            error_code: code as c_int,
            message: message.into_raw(),
        }
    }
}

/// نتيجة تحديد الدولة
#[repr(C)]
pub struct FfiCountryResult {
    pub country_code: *mut c_char,
    pub source: c_int,
    pub confidence: u8,
}

/// قرار الإعلان
#[repr(C)]
pub struct FfiAdDecision {
    pub ad_id: *mut c_char,
    pub provider_id: *mut c_char,
    pub provider_ad_id: *mut c_char,
    pub duration_seconds: u32,
    pub ecpm: f32,
    pub is_fallback: bool,
}

/// نتيجة عملية المزود
#[repr(C)]
pub struct FfiProviderResult {
    pub provider_id: *mut c_char,
    pub success: bool,
    pub error_code: c_int,
    pub message: *mut c_char,
}

/// تهيئة المحرك
///
/// # Safety
/// يجب أن يكون config_json سلسلة C صالحة
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_init(config_json: *const c_char) -> FfiResult {
    if config_json.is_null() {
        return FfiResult::error(AdErrorCode::ConfigError, "التكوين فارغ");
    }

    let config_str = match CStr::from_ptr(config_json).to_str() {
        Ok(s) => s,
        Err(_) => return FfiResult::error(AdErrorCode::ConfigError, "تكوين غير صالح"),
    };

    let config: EngineConfig = match serde_json::from_str(config_str) {
        Ok(c) => c,
        Err(e) => {
            return FfiResult::error(
                AdErrorCode::ConfigError,
                &format!("خطأ في تحليل التكوين: {}", e),
            )
        }
    };

    let mut engine = RewardedAdsEngine::new(config);
    if let Err(e) = engine.init() {
        return FfiResult::error(AdErrorCode::ConfigError, &e.to_string());
    }

    // إذا كان المحرك موجوداً بالفعل، لا نفعل شيئاً أو نعيد خطأ
    if ENGINE.get().is_some() {
        return FfiResult::success();
    }

    let _ = ENGINE.set(Arc::new(Mutex::new(engine)));
    FfiResult::success()
}

/// تعيين وظيفة الـ Callback للأحداث
///
/// # Safety
/// يجب أن تكون الوظيفة صالحة طوال فترة عمل المحرك
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_set_event_callback(callback: FfiEventCallback) {
    if let Some(engine_arc) = ENGINE.get() {
        if let Ok(mut engine) = engine_arc.lock() {
            let listener = Arc::new(FfiEventListener { callback });
            engine.set_event_listener(listener);
        }
    }
}

/// تهيئة المحرك بالإعدادات الافتراضية
#[no_mangle]
pub extern "C" fn rewarded_ads_init_default() -> FfiResult {
    let config = EngineConfig::default();
    let mut engine = RewardedAdsEngine::new(config);

    if let Err(e) = engine.init() {
        return FfiResult::error(AdErrorCode::ConfigError, &e.to_string());
    }

    let _ = ENGINE.set(Arc::new(Mutex::new(engine)));
    FfiResult::success()
}

/// تهيئة المحرك في وضع الاختبار
#[no_mangle]
pub extern "C" fn rewarded_ads_init_test() -> FfiResult {
    let config = EngineConfig::test_config();
    let mut engine = RewardedAdsEngine::new(config);

    if let Err(e) = engine.init() {
        return FfiResult::error(AdErrorCode::ConfigError, &e.to_string());
    }

    let _ = ENGINE.set(Arc::new(Mutex::new(engine)));
    FfiResult::success()
}

/// هل يمكن عرض إعلان؟
#[no_mangle]
pub extern "C" fn rewarded_ads_can_show() -> bool {
    ENGINE
        .get()
        .and_then(|e| e.lock().ok())
        .map(|e| e.can_show_ad())
        .unwrap_or(false)
}

/// اختيار إعلان
///
/// # Safety
/// يجب تحرير الذاكرة المخصصة باستخدام rewarded_ads_free_decision
#[no_mangle]
pub extern "C" fn rewarded_ads_select() -> *mut FfiAdDecision {
    let engine = match ENGINE.get() {
        Some(e) => e,
        None => return ptr::null_mut(),
    };

    let engine = match engine.lock() {
        Ok(e) => e,
        Err(_) => return ptr::null_mut(),
    };

    let decision = match engine.select_ad() {
        Ok(d) => d,
        Err(_) => return ptr::null_mut(),
    };

    let ffi_decision = Box::new(FfiAdDecision {
        ad_id: CString::new(decision.ad.id).unwrap_or_default().into_raw(),
        provider_id: CString::new(decision.ad.provider_id)
            .unwrap_or_default()
            .into_raw(),
        provider_ad_id: CString::new(decision.ad.provider_ad_id)
            .unwrap_or_default()
            .into_raw(),
        duration_seconds: decision.ad.duration_seconds,
        ecpm: decision.ad.ecpm,
        is_fallback: decision.is_fallback,
    });

    Box::into_raw(ffi_decision)
}

/// تحرير ذاكرة قرار الإعلان
///
/// # Safety
/// يجب أن يكون المؤشر صالحاً ومخصصاً من rewarded_ads_select
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_free_decision(decision: *mut FfiAdDecision) {
    if !decision.is_null() {
        let decision = Box::from_raw(decision);
        if !decision.ad_id.is_null() {
            let _ = CString::from_raw(decision.ad_id);
        }
        if !decision.provider_id.is_null() {
            let _ = CString::from_raw(decision.provider_id);
        }
        if !decision.provider_ad_id.is_null() {
            let _ = CString::from_raw(decision.provider_ad_id);
        }
    }
}

/// إشعار ببدء عرض الإعلان
#[no_mangle]
pub extern "C" fn rewarded_ads_on_started() {
    if let Some(engine) = ENGINE.get() {
        if let Ok(e) = engine.lock() {
            e.on_ad_started();
        }
    }
}

/// إشعار باكتمال عرض الإعلان
#[no_mangle]
pub extern "C" fn rewarded_ads_on_completed() {
    if let Some(engine) = ENGINE.get() {
        if let Ok(e) = engine.lock() {
            e.on_ad_completed();
        }
    }
}

/// إشعار بفشل عرض الإعلان
#[no_mangle]
pub extern "C" fn rewarded_ads_on_failed(error_code: c_int) {
    if let Some(engine) = ENGINE.get() {
        if let Ok(e) = engine.lock() {
            let code = match error_code {
                1 => AdErrorCode::NoAdAvailable,
                2 => AdErrorCode::DailyLimitReached,
                3 => AdErrorCode::EngineDisabled,
                4 => AdErrorCode::StorageError,
                5 => AdErrorCode::ProviderError,
                6 => AdErrorCode::ConfigError,
                7 => AdErrorCode::AdExpired,
                8 => AdErrorCode::FrequencyLimited,
                _ => AdErrorCode::Unknown,
            };
            e.on_ad_failed(code);
        }
    }
}

/// إشعار بنتيجة من مزود إعلانات
///
/// # Safety
/// يجب أن يكون result مؤشراً صالحاً
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_on_provider_result(result: *const FfiProviderResult) {
    if result.is_null() {
        return;
    }

    if let Some(engine) = ENGINE.get() {
        if let Ok(e) = engine.lock() {
            let res = &*result;
            if res.success {
                // في حال النجاح، يمكننا تسجيل ذلك إذا لزم الأمر
            } else {
                let code = match res.error_code {
                    1 => AdErrorCode::NoAdAvailable,
                    5 => AdErrorCode::ProviderError,
                    _ => AdErrorCode::ProviderError,
                };
                e.on_ad_failed(code);
            }
        }
    }
}

/// تحديد دولة المستخدم
///
/// # Safety
/// يجب تحرير الذاكرة باستخدام rewarded_ads_free_country
#[no_mangle]
pub extern "C" fn rewarded_ads_detect_country() -> *mut FfiCountryResult {
    let engine = match ENGINE.get() {
        Some(e) => e,
        None => return ptr::null_mut(),
    };

    let engine = match engine.lock() {
        Ok(e) => e,
        Err(_) => return ptr::null_mut(),
    };

    let result = engine.detect_country();

    let ffi_result = Box::new(FfiCountryResult {
        country_code: CString::new(result.country_code)
            .unwrap_or_default()
            .into_raw(),
        source: result.source as c_int,
        confidence: result.confidence,
    });

    Box::into_raw(ffi_result)
}

/// تحرير ذاكرة نتيجة الدولة
///
/// # Safety
/// يجب أن يكون المؤشر صالحاً
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_free_country(result: *mut FfiCountryResult) {
    if !result.is_null() {
        let result = Box::from_raw(result);
        if !result.country_code.is_null() {
            let _ = CString::from_raw(result.country_code);
        }
    }
}

/// تعيين الدولة يدوياً
///
/// # Safety
/// يجب أن تكون country_code سلسلة C صالحة
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_set_country(country_code: *const c_char) -> FfiResult {
    if country_code.is_null() {
        return FfiResult::error(AdErrorCode::ConfigError, "رمز الدولة فارغ");
    }

    let code = match CStr::from_ptr(country_code).to_str() {
        Ok(s) => s,
        Err(_) => return FfiResult::error(AdErrorCode::ConfigError, "رمز دولة غير صالح"),
    };

    let engine = match ENGINE.get() {
        Some(e) => e,
        None => return FfiResult::error(AdErrorCode::ConfigError, "المحرك غير مهيأ"),
    };

    let engine = match engine.lock() {
        Ok(e) => e,
        Err(_) => return FfiResult::error(AdErrorCode::Unknown, "خطأ في القفل"),
    };

    match engine.set_country_manual(code) {
        Ok(_) => FfiResult::success(),
        Err(e) => FfiResult::error(AdErrorCode::ConfigError, &e.to_string()),
    }
}

/// الحصول على العدد اليومي
#[no_mangle]
pub extern "C" fn rewarded_ads_daily_count() -> u32 {
    ENGINE
        .get()
        .and_then(|e| e.lock().ok())
        .map(|e| e.daily_count())
        .unwrap_or(0)
}

/// الحصول على الإعلانات المتبقية
#[no_mangle]
pub extern "C" fn rewarded_ads_remaining() -> u32 {
    ENGINE
        .get()
        .and_then(|e| e.lock().ok())
        .map(|e| e.remaining_ads_today())
        .unwrap_or(0)
}

/// الحصول على الحد الأقصى اليومي
#[no_mangle]
pub extern "C" fn rewarded_ads_max_daily() -> u32 {
    ENGINE
        .get()
        .and_then(|e| e.lock().ok())
        .map(|e| e.max_daily_ads())
        .unwrap_or(3)
}

/// إعادة تعيين العداد اليومي إذا لزم الأمر
#[no_mangle]
pub extern "C" fn rewarded_ads_reset_if_needed() -> bool {
    ENGINE
        .get()
        .and_then(|e| e.lock().ok())
        .and_then(|e| e.reset_daily_counter_if_needed().ok())
        .unwrap_or(false)
}

/// الحصول على إصدار المحرك
///
/// # Safety
/// يجب تحرير الذاكرة باستخدام rewarded_ads_free_string
#[no_mangle]
pub extern "C" fn rewarded_ads_version() -> *mut c_char {
    CString::new(env!("CARGO_PKG_VERSION"))
        .unwrap_or_default()
        .into_raw()
}

/// تحرير سلسلة نصية
///
/// # Safety
/// يجب أن يكون المؤشر صالحاً ومخصصاً من دالة FFI
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_free_string(s: *mut c_char) {
    if !s.is_null() {
        let _ = CString::from_raw(s);
    }
}

/// تحرير نتيجة FFI
///
/// # Safety
/// يجب أن يكون المؤشر صالحاً
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_free_result(result: *mut FfiResult) {
    if !result.is_null() {
        let result = Box::from_raw(result);
        if !result.message.is_null() {
            let _ = CString::from_raw(result.message);
        }
    }
}

/// مسح جميع البيانات
#[no_mangle]
pub extern "C" fn rewarded_ads_clear_data() -> FfiResult {
    let engine = match ENGINE.get() {
        Some(e) => e,
        None => return FfiResult::error(AdErrorCode::ConfigError, "المحرك غير مهيأ"),
    };

    let engine = match engine.lock() {
        Ok(e) => e,
        Err(_) => return FfiResult::error(AdErrorCode::Unknown, "خطأ في القفل"),
    };

    match engine.clear_all_data() {
        Ok(_) => FfiResult::success(),
        Err(e) => FfiResult::error(AdErrorCode::StorageError, &e.to_string()),
    }
}

/// الحصول على وضع التشغيل
#[no_mangle]
pub extern "C" fn rewarded_ads_mode() -> c_int {
    ENGINE
        .get()
        .and_then(|e| e.lock().ok())
        .map(|e| e.mode() as c_int)
        .unwrap_or(-1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffi_result() {
        let success = FfiResult::success();
        assert!(success.success);
        assert_eq!(success.error_code, 0);

        let error = FfiResult::error(AdErrorCode::NoAdAvailable, "test");
        assert!(!error.success);
        assert_eq!(error.error_code, AdErrorCode::NoAdAvailable as c_int);
    }
}
