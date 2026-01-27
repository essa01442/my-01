/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! واجهات مزودي الإعلانات (Phase 2)
//! Ad providers interface

use crate::types::config::ProviderConfig;
use crate::types::{AdErrorCode, AdInfo};
use async_trait::async_trait;

pub mod admob;
pub mod mock;

/// واجهة مزود الإعلانات
#[async_trait]
pub trait AdProvider: Send + Sync {
    /// معرف المزود الفريد
    fn id(&self) -> &str;

    /// نوع المزود
    fn provider_type(&self) -> &str;

    /// هل المزود متاح حالياً؟
    fn is_available(&self) -> bool;

    /// تهيئة المزود
    async fn initialize(&mut self, config: &ProviderConfig) -> Result<(), ProviderError>;

    /// تحميل إعلان (حتمي للمرحلة 2)
    async fn load(&mut self) -> Result<AdInfo, ProviderError>;

    /// عرض إعلان
    async fn show(&mut self, ad: &AdInfo) -> Result<(), ProviderError>;

    /// قيمة eCPM التقديرية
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
    #[error("فشل تحميل الإعلان: {0}")]
    LoadFailed(String),
    #[error("فشل عرض الإعلان: {0}")]
    ShowFailed(String),
    #[error("تكوين غير صالح: {0}")]
    InvalidConfig(String),
    #[error("المزود غير متاح")]
    ProviderUnavailable,
}

impl From<ProviderError> for AdErrorCode {
    fn from(err: ProviderError) -> Self {
        match err {
            ProviderError::NotInitialized => AdErrorCode::ConfigError,
            ProviderError::NoAdAvailable => AdErrorCode::NoAdAvailable,
            ProviderError::LoadFailed(_) => AdErrorCode::ProviderError,
            ProviderError::ShowFailed(_) => AdErrorCode::ProviderError,
            ProviderError::InvalidConfig(_) => AdErrorCode::ConfigError,
            ProviderError::ProviderUnavailable => AdErrorCode::NoAdAvailable,
        }
    }
}

/// حالة المزود (للاستخدام الداخلي في التنفيذات)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderState {
    Uninitialized,
    Ready,
    Loading,
    Error,
    Disabled,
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

    pub fn add_provider(&mut self, provider: Box<dyn AdProvider>) {
        self.providers.push(provider);
    }

    pub fn get_provider_mut(&mut self, id: &str) -> Option<&mut Box<dyn AdProvider>> {
        self.providers.iter_mut().find(|p| p.id() == id)
    }

    pub fn available_providers(&self) -> Vec<&dyn AdProvider> {
        self.providers
            .iter()
            .filter(|p| p.is_available())
            .map(|p| p.as_ref())
            .collect()
    }
}

impl Default for ProviderManager {
    fn default() -> Self {
        Self::new()
    }
}
