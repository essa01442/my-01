/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */

//! # Rewarded Ads Engine SDK
//!
//! محرك متطور لإدارة الإعلانات المجزية (Rewarded Ads) والبانرات الإجبارية.
//! يوفر تحكماً كاملاً في سياسات العرض، وتكرار الظهور، ومنع استغلال المكافآت.
//!
//! ## الميزات الرئيسية:
//! - إدارة سياسات العرض (إجباري vs اختياري).
//! - نظام إخفاء ذكي (Suppression) لمنع إزعاج المستخدم.
//! - حماية ضد تكرار منح المكافآت.
//! - دعم تعدد المزودين (AdMob, AppLovin, Unity Ads).
//! - واجهة برمجة تطبيقات (FFI) تدعم Android, iOS, و Flutter.

pub mod country;
pub mod engine;
pub mod ffi;
pub mod providers;
pub mod storage;
pub mod types;

// إعادة تصدير الأنواع العامة للواجهة البرمجية
pub use engine::AdEngine;
pub use storage::InMemoryStorage;
pub use types::config::{EngineConfig, ProviderConfig};
pub use types::{AdErrorCode, AdInfo, AdMode, AdType, EngineEvent, EngineMode, ProviderResult};

/// إصدار المحرك الحالي
pub const VERSION: &str = "1.0.0";
