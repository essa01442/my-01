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
use crate::types::EngineEvent;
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

/// طلب إعلان (حتمي)
#[no_mangle]
pub extern "C" fn rewarded_ads_select() -> c_int {
    if let Some(engine_arc) = ENGINE.get() {
        let engine = engine_arc.lock().unwrap();
        if engine.select_ad().is_ok() {
            return 0;
        }
    }
    -1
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
