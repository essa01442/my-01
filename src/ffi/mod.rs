/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! واجهة FFI الأساسية (Phase 2)
//! Minimal FFI interface

use crate::engine::{EngineEventListener, RewardedAdsEngine};
use crate::storage::InMemoryStorage;
use crate::types::config::EngineConfig;
use crate::types::{AdErrorCode, AdMode, EngineEvent, ProviderResult};
use std::ffi::{c_char, c_int, CString};
use std::sync::{Arc, Mutex, OnceLock};

static ENGINE: OnceLock<Arc<Mutex<RewardedAdsEngine>>> = OnceLock::new();

/// نوع وظيفة الـ Callback للأحداث (C-compatible)
pub type FfiEventCallback = unsafe extern "C" fn(event_json: *const c_char);

struct FfiEventListener {
    callback: FfiEventCallback,
}

impl EngineEventListener for FfiEventListener {
    fn on_event(&self, event: EngineEvent) {
        if let Ok(json) = serde_json::to_string(&event) {
            if let Ok(c_str) = CString::new(json) {
                unsafe {
                    (self.callback)(c_str.as_ptr());
                }
            }
        }
    }
}

/// تهيئة المحرك بالحد الأدنى
#[no_mangle]
pub extern "C" fn rewarded_ads_init_minimal() -> c_int {
    let config = EngineConfig::default();
    let storage = Arc::new(InMemoryStorage::new());
    let mut engine = RewardedAdsEngine::new(config, storage);

    if engine.init().is_err() {
        return -1;
    }

    let _ = ENGINE.set(Arc::new(Mutex::new(engine)));
    0
}

/// تعيين الـ Callback للأحداث
/// # Safety
/// يجب أن يكون callback مؤشراً صالحاً لوظيفة C
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_set_callback(callback: FfiEventCallback) {
    if let Some(engine_arc) = ENGINE.get() {
        let mut engine = engine_arc.lock().unwrap();
        engine.set_event_listener(Arc::new(FfiEventListener { callback }));
    }
}

/// طلب إعلان (حتمي) - افتراضياً اختياري للتوافق
#[no_mangle]
pub extern "C" fn rewarded_ads_select() -> c_int {
    rewarded_ads_select_with_mode(1)
}

/// هل يمكن عرض إعلان حالياً؟ (0=إجباري، 1=اختياري)
#[no_mangle]
pub extern "C" fn rewarded_ads_can_show(mode: c_int) -> bool {
    if let Some(engine_arc) = ENGINE.get() {
        let engine = engine_arc.lock().unwrap();
        let ad_mode = if mode == 0 {
            AdMode::Mandatory
        } else {
            AdMode::Optional
        };
        return engine.can_show_ad(ad_mode);
    }
    false
}

/// طلب إعلان بنمط معين (0=إجباري، 1=اختياري)
#[no_mangle]
pub extern "C" fn rewarded_ads_select_with_mode(mode: c_int) -> c_int {
    if let Some(engine_arc) = ENGINE.get() {
        let engine = engine_arc.lock().unwrap();
        let ad_mode = if mode == 0 {
            AdMode::Mandatory
        } else {
            AdMode::Optional
        };
        if engine.select_ad(ad_mode).is_ok() {
            return 0;
        }
    }
    -1
}

/// هل الإعلانات مخفية حالياً؟
#[no_mangle]
pub extern "C" fn rewarded_ads_is_suppressed() -> bool {
    ENGINE
        .get()
        .map(|e| e.lock().unwrap().is_ad_suppressed())
        .unwrap_or(false)
}

/// كم عدد الإعلانات الاختيارية المشاهدة اليوم؟
#[no_mangle]
pub extern "C" fn rewarded_ads_daily_rewarded_count() -> c_int {
    ENGINE
        .get()
        .map(|e| e.lock().unwrap().daily_rewarded_count() as c_int)
        .unwrap_or(0)
}

/// كم ثانية متبقية في الإخفاء؟
#[no_mangle]
pub extern "C" fn rewarded_ads_suppression_remaining_seconds() -> c_int {
    ENGINE
        .get()
        .and_then(|e| {
            e.lock()
                .unwrap()
                .suppression_remaining()
                .map(|d| d.as_secs() as c_int)
        })
        .unwrap_or(0)
}

/// الحصول على حالة المحرك الحالية (JSON)
#[no_mangle]
pub extern "C" fn rewarded_ads_get_state() -> *mut c_char {
    if let Some(engine_arc) = ENGINE.get() {
        let engine = engine_arc.lock().unwrap();
        let state = engine.get_lifecycle_state();
        if let Ok(json) = serde_json::to_string(&state) {
            if let Ok(c_str) = CString::new(json) {
                return c_str.into_raw();
            }
        }
    }
    std::ptr::null_mut()
}

/// إخطار بفشل العرض
#[no_mangle]
pub extern "C" fn rewarded_ads_on_failed(code: c_int) {
    if let Some(engine_arc) = ENGINE.get() {
        let engine = engine_arc.lock().unwrap();
        let error_code = match code {
            1 => AdErrorCode::NoAdAvailable,
            2 => AdErrorCode::DailyLimitReached,
            5 => AdErrorCode::ProviderError,
            _ => AdErrorCode::Unknown,
        };
        engine.on_ad_failed(error_code);
    }
}

/// الحصول على بيانات الإعلان الأخير المحمل (JSON)
/// # Safety
/// يعيد سلسلة نصية يجب تحريرها في جهة C إذا كان ذلك مطلوباً،
/// لكننا هنا نعيد مؤشراً ثابتاً (static) أو نخصص واحداً.
/// للتبسيط، سنقوم بتخصيص CString.
#[no_mangle]
pub extern "C" fn rewarded_ads_get_last_result() -> *mut c_char {
    if let Some(engine_arc) = ENGINE.get() {
        let engine = engine_arc.lock().unwrap();
        if let Some(ad_decision) = engine.get_current_ad() {
            let result = ProviderResult::from(ad_decision.ad.clone());
            if let Ok(json) = serde_json::to_string(&result) {
                if let Ok(c_str) = CString::new(json) {
                    return c_str.into_raw();
                }
            }
        }
    }
    std::ptr::null_mut()
}

/// تحرير السلسلة النصية المخصصة بواسطة Rust
/// # Safety
/// يجب استدعاؤها فقط على مؤشر تم الحصول عليه من rewarded_ads_get_last_result
#[no_mangle]
pub unsafe extern "C" fn rewarded_ads_free_string(s: *mut c_char) {
    if s.is_null() {
        return;
    }
    let _ = CString::from_raw(s);
}

/// إخطار ببدء العرض
#[no_mangle]
pub extern "C" fn rewarded_ads_on_started() -> c_int {
    if let Some(engine_arc) = ENGINE.get() {
        let engine = engine_arc.lock().unwrap();
        if engine.on_ad_started().is_ok() {
            return 0;
        }
    }
    -1
}

/// إخطار باكتمال العرض
#[no_mangle]
pub extern "C" fn rewarded_ads_on_completed() -> c_int {
    if let Some(engine_arc) = ENGINE.get() {
        let engine = engine_arc.lock().unwrap();
        if engine.on_ad_completed().is_ok() {
            return 0;
        }
    }
    -1
}
