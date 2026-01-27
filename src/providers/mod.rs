/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! واجهة مزودي الإعلانات
//! Ad providers interface

use crate::types::config::ProviderConfig;
use crate::types::{AdErrorCode, AdInfo};
use async_trait::async_trait;

pub mod admob;
pub mod mock;

/// واجهة مزود الإعلانات
/// يتم تنفيذها من طبقة المنصة أو كـ wrapper
#[async_trait]
pub trait AdProvider: Send + Sync {
    /// معرف المزود الفريد
    fn id(&self) -> &str;

    /// نوع المزود
    fn provider_type(&self) -> &str;

    /// هل المزود متاح؟
    fn is_available(&self) -> bool;

    /// تهيئة المزود
    async fn initialize(&mut self, config: &ProviderConfig) -> Result<(), ProviderError>;

    /// تحميل إعلان
    async fn load(&mut self) -> Result<AdInfo, ProviderError>;

    /// عرض إعلان
    async fn show(&mut self, ad: &AdInfo) -> Result<(), ProviderError>;

    /// الحصول على قيمة eCPM التقديرية
    fn ecpm_hint(&self) -> Option<f32>;

    /// تنظيف الموارد
    fn cleanup(&mut self);
}

/// أخطاء المزود
#[derive(Debug, Clone, thiserror::Error)]
pub enum ProviderError {
    #[error("المزود غير مهيأ")]
    NotInitialized,

    #[error("لا يوجد إعلان متاح")]
    NoAdAvailable,

    #[error("فشل التحميل: {0}")]
    LoadFailed(String),

    #[error("فشل العرض: {0}")]
    ShowFailed(String),

    #[error("المزود غير متاح")]
    ProviderUnavailable,

    #[error("تكوين غير صالح: {0}")]
    InvalidConfig(String),

    #[error("انتهت المهلة")]
    Timeout,

    #[error("خطأ في الشبكة: {0}")]
    NetworkError(String),
}

impl From<ProviderError> for AdErrorCode {
    fn from(err: ProviderError) -> Self {
        match err {
            ProviderError::NotInitialized => AdErrorCode::ConfigError,
            ProviderError::NoAdAvailable => AdErrorCode::NoAdAvailable,
            ProviderError::LoadFailed(_) => AdErrorCode::ProviderError,
            ProviderError::ShowFailed(_) => AdErrorCode::ProviderError,
            ProviderError::ProviderUnavailable => AdErrorCode::ProviderError,
            ProviderError::InvalidConfig(_) => AdErrorCode::ConfigError,
            ProviderError::Timeout => AdErrorCode::ProviderError,
            ProviderError::NetworkError(_) => AdErrorCode::ProviderError,
        }
    }
}

/// حالة المزود
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderState {
    /// غير مهيأ
    Uninitialized,
    /// جاهز
    Ready,
    /// يحمّل
    Loading,
    /// خطأ
    Error,
    /// معطل
    Disabled,
}

/// نتيجة تحميل إعلان
#[derive(Debug)]
pub struct LoadResult {
    pub ad: AdInfo,
    pub load_time_ms: u64,
}

/// نتيجة عرض إعلان
#[derive(Debug)]
pub struct ShowResult {
    pub watched_seconds: u32,
    pub completed: bool,
    pub skipped: bool,
}

/// مدير المزودين
pub struct ProviderManager {
    providers: Vec<Box<dyn AdProvider>>,
}

impl ProviderManager {
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
        }
    }

    /// إضافة مزود
    pub fn add_provider(&mut self, provider: Box<dyn AdProvider>) {
        self.providers.push(provider);
    }

    /// الحصول على مزود بالمعرف
    pub fn get_provider(&self, id: &str) -> Option<&dyn AdProvider> {
        self.providers
            .iter()
            .find(|p| p.id() == id)
            .map(|p| p.as_ref())
    }

    /// الحصول على مزود متغير بالمعرف
    pub fn get_provider_mut(&mut self, id: &str) -> Option<&mut Box<dyn AdProvider>> {
        self.providers.iter_mut().find(|p| p.id() == id)
    }

    /// الحصول على جميع المزودين المتاحين
    pub fn available_providers(&self) -> Vec<&dyn AdProvider> {
        self.providers
            .iter()
            .filter(|p| p.is_available())
            .map(|p| p.as_ref())
            .collect()
    }

    /// الحصول على أفضل مزود (أعلى eCPM)
    pub fn best_provider(&self) -> Option<&dyn AdProvider> {
        self.available_providers().into_iter().max_by(|a, b| {
            let ecpm_a = a.ecpm_hint().unwrap_or(0.0);
            let ecpm_b = b.ecpm_hint().unwrap_or(0.0);
            ecpm_a
                .partial_cmp(&ecpm_b)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// تنظيف جميع المزودين
    pub fn cleanup_all(&mut self) {
        for provider in &mut self.providers {
            provider.cleanup();
        }
    }
}

impl Default for ProviderManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::mock::MockProvider;

    #[test]
    fn test_provider_manager() {
        let mut manager = ProviderManager::new();

        let provider = MockProvider::new("test1");
        manager.add_provider(Box::new(provider));

        assert!(manager.get_provider("test1").is_some());
        assert!(manager.get_provider("unknown").is_none());
    }

    #[test]
    fn test_available_providers() {
        let mut manager = ProviderManager::new();

        let provider1 = MockProvider::new("test1").initialized_for_test();
        manager.add_provider(Box::new(provider1));

        let provider2 = MockProvider::new("test2")
            .unavailable()
            .initialized_for_test();
        manager.add_provider(Box::new(provider2));

        let available = manager.available_providers();
        assert_eq!(available.len(), 1);
        assert_eq!(available[0].id(), "test1");
    }
}
