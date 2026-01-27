/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! مزود AdMob
//! AdMob provider reference implementation
//!
//! هذا المزود هو مرجع فقط ويحتاج لتنفيذ من طبقة المنصة
//! This provider is a reference only and needs platform layer implementation

use super::{AdProvider, ProviderError, ProviderState};
use crate::types::config::ProviderConfig;
use crate::types::AdInfo;
use async_trait::async_trait;

/// تكوين AdMob
#[derive(Debug, Clone)]
pub struct AdMobConfig {
    pub app_id: String,
    pub ad_unit_id: String,
    pub test_mode: bool,
}

impl TryFrom<&ProviderConfig> for AdMobConfig {
    type Error = ProviderError;

    fn try_from(config: &ProviderConfig) -> Result<Self, Self::Error> {
        let app_id = config
            .app_id
            .clone()
            .ok_or_else(|| ProviderError::InvalidConfig("app_id مطلوب".to_string()))?;

        let ad_unit_id = config
            .ad_unit_id
            .clone()
            .ok_or_else(|| ProviderError::InvalidConfig("ad_unit_id مطلوب".to_string()))?;

        let test_mode = config
            .extra
            .get("test_mode")
            .map(|v| v == "true")
            .unwrap_or(false);

        Ok(Self {
            app_id,
            ad_unit_id,
            test_mode,
        })
    }
}

/// واجهة callback لـ AdMob
/// يتم تنفيذها من طبقة المنصة
pub trait AdMobCallback: Send + Sync {
    /// تم تحميل الإعلان
    fn on_ad_loaded(&self, ad_info: AdInfo);

    /// فشل تحميل الإعلان
    fn on_ad_failed_to_load(&self, error_code: i32, message: String);

    /// بدأ عرض الإعلان
    fn on_ad_showed(&self);

    /// اكتمل عرض الإعلان
    fn on_ad_completed(&self, rewarded: bool);

    /// أغلق المستخدم الإعلان
    fn on_ad_dismissed(&self);

    /// نقر المستخدم على الإعلان
    fn on_ad_clicked(&self);
}

/// مزود AdMob المرجعي
///
/// ملاحظة: هذا المزود لا يتصل مباشرة بـ SDK
/// يجب تنفيذ الاتصال من طبقة المنصة (Kotlin/Swift)
pub struct AdMobProvider {
    id: String,
    config: Option<AdMobConfig>,
    state: ProviderState,
    cached_ecpm: Option<f32>,
}

impl AdMobProvider {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            config: None,
            state: ProviderState::Uninitialized,
            cached_ecpm: None,
        }
    }

    /// الحصول على تكوين AdMob
    pub fn config(&self) -> Option<&AdMobConfig> {
        self.config.as_ref()
    }

    /// تحديث قيمة eCPM (يُستدعى من طبقة المنصة)
    pub fn update_ecpm(&mut self, ecpm: f32) {
        self.cached_ecpm = Some(ecpm);
    }

    /// تحديث الحالة (يُستدعى من طبقة المنصة)
    pub fn update_state(&mut self, state: ProviderState) {
        self.state = state;
    }

    /// الحصول على الحالة
    pub fn state(&self) -> ProviderState {
        self.state
    }
}

#[async_trait]
impl AdProvider for AdMobProvider {
    fn id(&self) -> &str {
        &self.id
    }

    fn provider_type(&self) -> &str {
        "admob"
    }

    fn is_available(&self) -> bool {
        self.state == ProviderState::Ready
    }

    async fn initialize(&mut self, config: &ProviderConfig) -> Result<(), ProviderError> {
        let admob_config = AdMobConfig::try_from(config)?;
        self.config = Some(admob_config);
        self.state = ProviderState::Ready;
        Ok(())
    }

    async fn load(&mut self) -> Result<AdInfo, ProviderError> {
        if self.state != ProviderState::Ready {
            return Err(ProviderError::NotInitialized);
        }

        // في التنفيذ الفعلي، هذا سيُستدعى من طبقة المنصة
        // وسيُعيد AdInfo عند اكتمال التحميل
        Err(ProviderError::LoadFailed(
            "يجب تنفيذ التحميل من طبقة المنصة".to_string(),
        ))
    }

    async fn show(&mut self, _ad: &AdInfo) -> Result<(), ProviderError> {
        if self.state != ProviderState::Ready {
            return Err(ProviderError::NotInitialized);
        }

        // في التنفيذ الفعلي، هذا سيُستدعى من طبقة المنصة
        Err(ProviderError::ShowFailed(
            "يجب تنفيذ العرض من طبقة المنصة".to_string(),
        ))
    }

    fn ecpm_hint(&self) -> Option<f32> {
        self.cached_ecpm
    }

    fn cleanup(&mut self) {
        self.state = ProviderState::Disabled;
        self.cached_ecpm = None;
    }
}

/// رموز خطأ AdMob الشائعة
pub mod error_codes {
    /// خطأ داخلي
    pub const INTERNAL_ERROR: i32 = 0;
    /// طلب غير صالح
    pub const INVALID_REQUEST: i32 = 1;
    /// خطأ في الشبكة
    pub const NETWORK_ERROR: i32 = 2;
    /// لا يوجد إعلان
    pub const NO_FILL: i32 = 3;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_admob_config_from_provider_config() {
        let mut config = ProviderConfig::admob("ca-app-pub-xxx", "ca-app-pub-xxx/123");
        config
            .extra
            .insert("test_mode".to_string(), "true".to_string());

        let admob_config = AdMobConfig::try_from(&config).unwrap();
        assert_eq!(admob_config.app_id, "ca-app-pub-xxx");
        assert_eq!(admob_config.ad_unit_id, "ca-app-pub-xxx/123");
        assert!(admob_config.test_mode);
    }

    #[tokio::test]
    async fn test_admob_provider_initialization() {
        let mut provider = AdMobProvider::new("admob1");
        let config = ProviderConfig::admob("app_id", "unit_id");

        provider.initialize(&config).await.unwrap();
        assert_eq!(provider.state(), ProviderState::Ready);
    }
}
