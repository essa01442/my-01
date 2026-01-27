/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! مزود وهمي للاختبار (Phase 2)
//! Mock provider for testing

use crate::providers::{AdProvider, ProviderError};
use crate::types::config::ProviderConfig;
use crate::types::{AdInfo, AdType};
use async_trait::async_trait;

pub struct MockProvider {
    id: String,
    available: bool,
    initialized: bool,
    fail_load: bool,
    next_ad_type: AdType,
}

impl MockProvider {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            available: true,
            initialized: false,
            fail_load: false,
            next_ad_type: AdType::default(),
        }
    }

    pub fn initialized_for_test(mut self) -> Self {
        self.initialized = true;
        self
    }

    pub fn unavailable(mut self) -> Self {
        self.available = false;
        self
    }

    pub fn with_failing_load(mut self) -> Self {
        self.fail_load = true;
        self
    }

    pub fn set_next_ad_type(&mut self, ad_type: AdType) {
        self.next_ad_type = ad_type;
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
        if self.fail_load {
            return Err(ProviderError::LoadFailed("Mock failure".into()));
        }

        Ok(AdInfo::new(&self.id, "mock_ad_1", 30, 10.0).with_type(self.next_ad_type))
    }

    async fn show(&mut self, _ad: &AdInfo) -> Result<(), ProviderError> {
        Ok(())
    }

    fn ecpm_hint(&self) -> Option<f32> {
        Some(10.0)
    }

    fn cleanup(&mut self) {}
}
