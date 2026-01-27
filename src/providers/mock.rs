/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! مزود وهمي للاختبار
//! Mock provider for testing

use super::{AdProvider, ProviderError};
use crate::types::config::ProviderConfig;
use crate::types::{AdCategory, AdInfo, AgeRating};
use async_trait::async_trait;

/// مزود وهمي للاختبار
pub struct MockProvider {
    id: String,
    pub available: bool,
    pub ecpm: f32,
    pub should_fail_load: bool,
    pub should_fail_show: bool,
    initialized: bool,
    loaded_ad: Option<AdInfo>,
}

impl MockProvider {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            available: true,
            ecpm: 5.0,
            should_fail_load: false,
            should_fail_show: false,
            initialized: false,
            loaded_ad: None,
        }
    }

    pub fn with_ecpm(mut self, ecpm: f32) -> Self {
        self.ecpm = ecpm;
        self
    }

    pub fn initialized_for_test(mut self) -> Self {
        self.initialized = true;
        self
    }

    pub fn unavailable(mut self) -> Self {
        self.available = false;
        self
    }

    fn create_mock_ad(&self) -> AdInfo {
        let mut ad = AdInfo::new(
            &self.id,
            format!("mock_ad_{}", uuid::Uuid::new_v4()),
            30,
            self.ecpm,
        );
        ad.age_rating = AgeRating::Everyone;
        ad.category = AdCategory::Games;
        ad
    }
}

#[async_trait]
impl AdProvider for MockProvider {
    fn id(&self) -> &str {
        &self.id
    }

    fn provider_type(&self) -> &str {
        "mock"
    }

    fn is_available(&self) -> bool {
        self.available && self.initialized
    }

    async fn initialize(&mut self, _config: &ProviderConfig) -> Result<(), ProviderError> {
        self.initialized = true;
        Ok(())
    }

    async fn load(&mut self) -> Result<AdInfo, ProviderError> {
        if !self.initialized {
            return Err(ProviderError::NotInitialized);
        }

        if self.should_fail_load {
            return Err(ProviderError::LoadFailed("Mock load failure".to_string()));
        }

        let ad = self.create_mock_ad();
        self.loaded_ad = Some(ad.clone());
        Ok(ad)
    }

    async fn show(&mut self, _ad: &AdInfo) -> Result<(), ProviderError> {
        if !self.initialized {
            return Err(ProviderError::NotInitialized);
        }

        if self.should_fail_show {
            return Err(ProviderError::ShowFailed("Mock show failure".to_string()));
        }

        self.loaded_ad = None;
        Ok(())
    }

    fn ecpm_hint(&self) -> Option<f32> {
        Some(self.ecpm)
    }

    fn cleanup(&mut self) {
        self.loaded_ad = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_provider_lifecycle() {
        let mut provider = MockProvider::new("test");

        // قبل التهيئة
        assert!(!provider.is_available());

        // تهيئة
        provider
            .initialize(&ProviderConfig::default())
            .await
            .unwrap();
        assert!(provider.is_available());

        // تحميل
        let ad = provider.load().await.unwrap();
        assert_eq!(ad.provider_id, "test");
        assert_eq!(ad.ecpm, 5.0);

        // عرض
        provider.show(&ad).await.unwrap();
    }

    #[tokio::test]
    async fn test_mock_provider_failures() {
        let mut provider = MockProvider::new("test");
        provider
            .initialize(&ProviderConfig::default())
            .await
            .unwrap();

        // فشل التحميل
        provider.should_fail_load = true;
        assert!(provider.load().await.is_err());

        // فشل العرض
        provider.should_fail_load = false;
        provider.should_fail_show = true;
        let ad = provider.load().await.unwrap();
        assert!(provider.show(&ad).await.is_err());
    }
}
