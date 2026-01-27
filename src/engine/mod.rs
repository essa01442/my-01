/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! المحرك الرئيسي (Phase 2)
//! Main engine implementation

pub mod selector;

use crate::country::{CountryDataSource, CountryDetector};
use crate::providers::{AdProvider, ProviderError, ProviderManager};
use crate::storage::Storage;
use crate::types::config::EngineConfig;
use crate::types::{
    AdDecision, AdErrorCode, AdEvent, AdInfo, AdLifecycleState, AdMode, AdSuppressionState, AdType,
    CountryResult, DailyCounter, EngineEvent, EngineMode, FrequencyState,
};
use selector::{AdCatalog, AdSelector};
use std::sync::{Arc, RwLock};

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("المحرك غير مهيأ")]
    NotInitialized,
    #[error("المحرك معطل")]
    Disabled,
    #[error("وصل للحد اليومي")]
    DailyLimitReached,
    #[error("لا يوجد إعلان متاح")]
    NoAdAvailable,
    #[error("حالة غير صالحة للعملية المطلوبة: {0:?}")]
    InvalidState(AdLifecycleState),
    #[error("خطأ في التخزين: {0}")]
    Storage(String),
}

pub trait EngineEventListener: Send + Sync {
    fn on_event(&self, event: EngineEvent);
}

struct EngineInternalState {
    daily_counter: DailyCounter,
    frequency_state: FrequencyState,
    country_result: Option<CountryResult>,
    current_ad: Option<AdDecision>,
    current_mode: Option<AdMode>,
    lifecycle_state: AdLifecycleState,
    suppression_state: AdSuppressionState,
    /// معرف آخر إعلان تم احتسابه (لمنع التكرار)
    last_completed_ad_id: Option<String>,
}

pub struct RewardedAdsEngine {
    config: EngineConfig,
    state: RwLock<EngineInternalState>,
    storage: Arc<dyn Storage>,
    catalog: RwLock<AdCatalog>,
    providers: RwLock<ProviderManager>,
    event_listener: Option<Arc<dyn EngineEventListener>>,
    country_source: Option<Arc<dyn CountryDataSource>>,
    initialized: bool,
}

impl RewardedAdsEngine {
    pub fn new(config: EngineConfig, storage: Arc<dyn Storage>) -> Self {
        Self {
            config,
            state: RwLock::new(EngineInternalState {
                daily_counter: DailyCounter::default(),
                frequency_state: FrequencyState::default(),
                country_result: None,
                current_ad: None,
                current_mode: None,
                lifecycle_state: AdLifecycleState::Idle,
                suppression_state: AdSuppressionState::default(),
                last_completed_ad_id: None,
            }),
            storage,
            catalog: RwLock::new(AdCatalog::new()),
            providers: RwLock::new(ProviderManager::new()),
            event_listener: None,
            country_source: None,
            initialized: false,
        }
    }

    pub fn set_event_listener(&mut self, listener: Arc<dyn EngineEventListener>) {
        self.event_listener = Some(listener);
    }

    pub fn set_country_source(&mut self, source: Box<dyn CountryDataSource>) {
        self.country_source = Some(Arc::from(source));
    }

    pub fn init(&mut self) -> Result<(), EngineError> {
        if self.config.mode == EngineMode::Disabled {
            return Ok(());
        }

        // تحميل الحالة من التخزين
        self.load_state()?;

        // التحقق من اليوم الجديد
        self.reset_daily_counter_if_needed()?;

        self.initialized = true;
        Ok(())
    }

    fn load_state(&self) -> Result<(), EngineError> {
        let mut state = self.state.write().unwrap();
        if let Ok(Some(counter)) = self.storage.load_daily_counter() {
            state.daily_counter = counter;
        }
        if let Ok(Some(freq)) = self.storage.load_frequency_state() {
            state.frequency_state = freq;
        }
        if let Ok(Some(country)) = self.storage.load_country_result() {
            state.country_result = Some(country);
        }
        if let Ok(Some(suppression)) = self.storage.load_suppression_state() {
            state.suppression_state = suppression;
        }
        Ok(())
    }

    fn save_state(&self) -> Result<(), EngineError> {
        let state = self.state.read().unwrap();
        self.save_state_internal(&state)
    }

    fn save_state_internal(&self, state: &EngineInternalState) -> Result<(), EngineError> {
        let _ = self.storage.save_daily_counter(&state.daily_counter);
        let _ = self.storage.save_frequency_state(&state.frequency_state);
        if let Some(ref country) = state.country_result {
            let _ = self.storage.save_country_result(country);
        }
        let _ = self
            .storage
            .save_suppression_state(&state.suppression_state);
        Ok(())
    }

    pub fn reset_daily_counter_if_needed(&self) -> Result<(), EngineError> {
        let mut state = self.state.write().unwrap();
        if state.daily_counter.reset_if_new_day() {
            state.suppression_state.reset();
            self.emit_event(EngineEvent::DailyCounterReset);
            drop(state);
            self.save_state()?;
        }
        Ok(())
    }

    /// تحديد الدولة
    pub fn detect_country(&self) -> CountryResult {
        {
            let state = self.state.read().unwrap();
            if let Some(ref res) = state.country_result {
                return res.clone();
            }
        }

        let detector = CountryDetector::new(&self.config.country_detection);
        let source = self.country_source.as_ref().map(|s| s.as_ref());
        let result = detector.detect(source);

        let mut state = self.state.write().unwrap();
        state.country_result = Some(result.clone());
        drop(state);
        let _ = self.save_state();

        result
    }

    /// اختيار إعلان (حتمي - Phase 3)
    /// لا يتم إرجاع أي قرار إلا بعد التأكد من توفر المزوّد ونجاح عملية التحميل فعلياً.
    pub fn select_ad(&self, mode: AdMode) -> Result<AdDecision, EngineError> {
        if !self.initialized {
            return Err(EngineError::NotInitialized);
        }
        if self.config.mode == EngineMode::Disabled {
            return Err(EngineError::Disabled);
        }

        let state = self.state.read().unwrap();
        // ضمان أن المحرك في حالة انتظار أو فشل سابق قبل بدء اختيار جديد
        if state.lifecycle_state != AdLifecycleState::Idle
            && state.lifecycle_state != AdLifecycleState::Failed
        {
            return Err(EngineError::InvalidState(state.lifecycle_state));
        }

        // قيد Phase 3: إذا كانت الإعلانات مخفية، لا يتم السماح بأي نمط
        if state.suppression_state.is_suppressed() {
            return Err(EngineError::NoAdAvailable);
        }

        // التحقق من الحد اليومي (Phase 2 - ينطبق على الإعلانات الاختيارية حسب سياسة المحرك)
        if mode == AdMode::Optional && state.daily_counter.is_at_limit(self.config.max_daily_ads) {
            return Err(EngineError::DailyLimitReached);
        }

        let country = state
            .country_result
            .as_ref()
            .map(|c| c.country_code.clone())
            .unwrap_or_else(|| "GLOBAL".into());
        let catalog = self.catalog.read().unwrap();
        let freq = state.frequency_state.clone();
        drop(state);

        let selector = AdSelector::new(&catalog, &country)
            .with_frequency_state(&freq)
            .with_cooldown(self.config.ad_cooldown_seconds);

        let candidates = selector.get_candidates();

        // تصفية المرشحين بناءً على سياسة Phase 3
        let filtered_candidates: Vec<(AdInfo, bool)> = candidates
            .into_iter()
            .filter(|(ad, _)| match mode {
                AdMode::Mandatory => ad.ad_type == AdType::Banner,
                AdMode::Optional => ad.ad_type == AdType::RewardedVideo,
            })
            .collect();

        // تجربة المرشحين حتى نجد إعلاناً يمكن تحميله بنجاح
        for (ad, is_local) in filtered_candidates {
            let mut providers = self.providers.write().unwrap();
            if let Some(provider) = providers.get_provider_mut(&ad.provider_id) {
                // شرط قاطع 1: المزوّد يجب أن يكون متاحاً
                if !provider.is_available() {
                    continue;
                }

                // شرط قاطع 2: نجاح عملية التحميل (Deterministic Binding)
                let load_result = self.block_on_load(provider);

                if let Ok(loaded_ad) = load_result {
                    let decision = AdDecision {
                        ad: loaded_ad,
                        reason: if is_local {
                            crate::types::SelectionReason::CountryMatch
                        } else {
                            crate::types::SelectionReason::GlobalFallback
                        },
                        is_fallback: !is_local,
                        decided_at: chrono::Utc::now(),
                    };

                    let mut state = self.state.write().unwrap();
                    state.current_ad = Some(decision.clone());
                    state.current_mode = Some(mode);
                    state.lifecycle_state = AdLifecycleState::Loaded;
                    let ad_id = decision.ad.id.clone();
                    let provider_id = decision.ad.provider_id.clone();
                    drop(state);

                    self.emit_event(EngineEvent::AdEvent(AdEvent::AdLoaded {
                        ad_id,
                        provider_id,
                    }));
                    return Ok(decision);
                }
            }
        }

        Err(EngineError::NoAdAvailable)
    }

    fn block_on_load(
        &self,
        provider: &mut Box<dyn AdProvider>,
    ) -> Result<crate::types::AdInfo, ProviderError> {
        #[cfg(feature = "tokio")]
        {
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                handle.block_on(provider.load())
            } else {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                rt.block_on(provider.load())
            }
        }
        #[cfg(not(feature = "tokio"))]
        {
            // للاختبار بدون tokio (Mock)
            futures::executor::block_on(provider.load())
        }
    }

    pub fn on_ad_started(&self) -> Result<(), EngineError> {
        let (ad_id, provider_id) = {
            let mut state = self.state.write().unwrap();
            // قيد صارم: يجب أن يكون الإعلان محملاً وجاهزاً
            if state.lifecycle_state != AdLifecycleState::Loaded {
                return Err(EngineError::InvalidState(state.lifecycle_state));
            }

            let ad = state
                .current_ad
                .as_ref()
                .ok_or(EngineError::NoAdAvailable)?;

            let ids = (ad.ad.id.clone(), ad.ad.provider_id.clone());
            state.lifecycle_state = AdLifecycleState::Started;
            ids
        };

        self.emit_event(EngineEvent::AdEvent(AdEvent::AdStarted {
            ad_id,
            provider_id,
        }));
        Ok(())
    }

    pub fn on_ad_completed(&self) -> Result<(), EngineError> {
        // قيد صارم: لا يمكن إكمال إعلان لم يبدأ
        let (ad_id, provider_id, _provider_ad_id) = {
            let mut state = self.state.write().unwrap();
            if state.lifecycle_state != AdLifecycleState::Started {
                return Err(EngineError::InvalidState(state.lifecycle_state));
            }

            let ad = state
                .current_ad
                .as_ref()
                .ok_or(EngineError::NoAdAvailable)?;
            let mode = state.current_mode.ok_or(EngineError::NoAdAvailable)?;

            let ids = (
                ad.ad.id.clone(),
                ad.ad.provider_id.clone(),
                ad.ad.provider_ad_id.clone(),
            );

            // 1. الانتقال لحالة الاكتمال (Completed)
            state.lifecycle_state = AdLifecycleState::Completed;

            // حماية العداد: التأكد من عدم احتساب نفس الـ ad_id مرتين
            let is_new_ad = state.last_completed_ad_id.as_ref() != Some(&ids.0);

            // تحديث العدادات والسياسات إذا كان إعلاناً اختيارياً ولم يتم احتسابه مسبقاً
            if mode == AdMode::Optional && is_new_ad {
                state.daily_counter.increment();
                state.suppression_state.record_rewarded_view();
                state.last_completed_ad_id = Some(ids.0.clone());
            }

            state.frequency_state.record_show(&ids.2);
            let _ = self.save_state_internal(&state);
            ids
        };

        // إعلان حدث الاكتمال للتطبيق
        self.emit_event(EngineEvent::AdEvent(AdEvent::AdCompleted {
            ad_id: ad_id.clone(),
            provider_id: provider_id.clone(),
        }));

        // 2. الانتقال لحالة منح المكافأة (RewardGranted)
        // يتم هذا الانتقال فقط بعد نجاح الانتقال لـ Completed
        {
            let mut state = self.state.write().unwrap();
            if state.lifecycle_state == AdLifecycleState::Completed {
                state.lifecycle_state = AdLifecycleState::RewardGranted;
            } else {
                return Err(EngineError::InvalidState(state.lifecycle_state));
            }
        }

        self.emit_event(EngineEvent::AdEvent(AdEvent::RewardGranted {
            ad_id: ad_id.clone(),
            provider_id: provider_id.clone(),
        }));

        // 3. العودة لحالة الانتظار (Idle) وتصفير الإعلان الحالي
        {
            let mut state = self.state.write().unwrap();
            state.lifecycle_state = AdLifecycleState::Idle;
            state.current_ad = None;
            state.current_mode = None;
            self.save_state_internal(&state)?;
        }

        Ok(())
    }

    pub fn on_ad_failed(&self, reason: AdErrorCode) {
        let (ad_id, provider_id) = {
            let mut state = self.state.write().unwrap();

            // التحقق من الحالات التي يمكن فيها الفشل (ليس في Idle)
            if state.lifecycle_state == AdLifecycleState::Idle {
                return;
            }

            let ad = state.current_ad.as_ref();
            let ids = ad
                .map(|a| (Some(a.ad.id.clone()), Some(a.ad.provider_id.clone())))
                .unwrap_or((None, None));

            state.lifecycle_state = AdLifecycleState::Failed;
            ids
        };

        self.emit_event(EngineEvent::AdEvent(AdEvent::AdFailed {
            ad_id,
            provider_id,
            reason,
        }));

        // العودة لـ Idle بعد الفشل
        {
            let mut state = self.state.write().unwrap();
            state.lifecycle_state = AdLifecycleState::Idle;
            state.current_ad = None;
            state.current_mode = None;
        }
    }

    fn emit_event(&self, event: EngineEvent) {
        if let Some(ref listener) = self.event_listener {
            listener.on_event(event);
        }
    }

    pub fn add_ads(&self, ads: Vec<crate::types::AdInfo>) {
        self.catalog.write().unwrap().add_all(ads);
    }

    pub fn add_provider(&self, provider: Box<dyn AdProvider>) {
        self.providers.write().unwrap().add_provider(provider);
    }

    pub fn daily_count(&self) -> u32 {
        self.state.read().unwrap().daily_counter.count
    }

    pub fn get_current_ad(&self) -> Option<AdDecision> {
        self.state.read().unwrap().current_ad.clone()
    }

    pub fn get_lifecycle_state(&self) -> AdLifecycleState {
        self.state.read().unwrap().lifecycle_state
    }

    pub fn can_show_ad(&self, mode: AdMode) -> bool {
        if !self.initialized || self.config.mode == EngineMode::Disabled {
            return false;
        }

        let state = self.state.read().unwrap();

        // في Phase 3، العرض يعتمد على الإخفاء (يطبق على النوعين)
        if state.suppression_state.is_suppressed() {
            return false;
        }

        // الحد اليومي ينطبق فقط على الإعلانات الاختيارية (Rewarded)
        if mode == AdMode::Optional && state.daily_counter.is_at_limit(self.config.max_daily_ads) {
            return false;
        }

        true
    }

    pub fn is_ad_suppressed(&self) -> bool {
        self.state.read().unwrap().suppression_state.is_suppressed()
    }

    pub fn suppression_remaining(&self) -> Option<std::time::Duration> {
        self.state
            .read()
            .unwrap()
            .suppression_state
            .remaining_duration()
    }

    pub fn daily_rewarded_count(&self) -> u8 {
        self.state
            .read()
            .unwrap()
            .suppression_state
            .daily_rewarded_count
    }

    /// مسح الإخفاء للاختبار فقط
    pub fn clear_suppression_for_test(&self) {
        let mut state = self.state.write().unwrap();
        state.suppression_state.suppressed_until_utc = None;
    }

    pub fn max_daily_ads(&self) -> u32 {
        self.config.max_daily_ads
    }

    pub fn remaining_ads_today(&self) -> u32 {
        self.config.max_daily_ads.saturating_sub(self.daily_count())
    }

    pub fn set_country_manual(&self, country_code: impl Into<String>) -> Result<(), EngineError> {
        let code = country_code.into().to_uppercase();
        let old = {
            let mut state = self.state.write().unwrap();
            let old = state
                .country_result
                .as_ref()
                .map(|c| c.country_code.clone())
                .unwrap_or_default();
            state.country_result = Some(CountryResult::from_source(
                code.clone(),
                crate::types::CountrySource::Manual,
            ));
            self.save_state_internal(&state)?;
            old
        };

        self.emit_event(EngineEvent::CountryChanged { old, new: code });
        Ok(())
    }
}
