/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! المحرك الرئيسي لإدارة الإعلانات
//! Main ads management engine

pub mod selector;

use crate::country::{CountryDataSource, CountryDetector};
use crate::providers::{AdProvider, ProviderError, ProviderManager};
use crate::storage::{InMemoryStorage, Storage, StorageError};
use crate::types::config::EngineConfig;
use crate::types::{
    AdDecision, AdErrorCode, AdLifecycleState, CountryResult, DailyCounter, EngineEvent,
    EngineMode, FrequencyState, SelectionReason, VersionInfo,
};
use chrono::Utc;
use selector::{AdCatalog, AdSelector};
use std::sync::{Arc, RwLock};

/// أخطاء المحرك
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("المحرك غير مهيأ")]
    NotInitialized,

    #[error("المحرك معطل")]
    Disabled,

    #[error("خطأ في التخزين: {0}")]
    Storage(#[from] StorageError),

    #[error("خطأ من المزود: {0}")]
    Provider(#[from] ProviderError),

    #[error("خطأ في التكوين: {0}")]
    Config(String),

    #[error("وصل للحد اليومي")]
    DailyLimitReached,

    #[error("لا يوجد إعلان متاح")]
    NoAdAvailable,

    #[error("حالة غير صالحة للعملية المطلوبة: {0:?}")]
    InvalidState(AdLifecycleState),
}

impl From<EngineError> for AdErrorCode {
    fn from(err: EngineError) -> Self {
        match err {
            EngineError::NotInitialized => AdErrorCode::ConfigError,
            EngineError::Disabled => AdErrorCode::EngineDisabled,
            EngineError::Storage(_) => AdErrorCode::StorageError,
            EngineError::Provider(_) => AdErrorCode::ProviderError,
            EngineError::Config(_) => AdErrorCode::ConfigError,
            EngineError::DailyLimitReached => AdErrorCode::DailyLimitReached,
            EngineError::NoAdAvailable => AdErrorCode::NoAdAvailable,
            EngineError::InvalidState(_) => AdErrorCode::Unknown,
        }
    }
}

/// واجهة الأحداث
pub trait EngineEventListener: Send + Sync {
    fn on_event(&self, event: EngineEvent);
}

/// حالة المحرك الداخلية
struct EngineState {
    daily_counter: DailyCounter,
    frequency_state: FrequencyState,
    country_result: Option<CountryResult>,
    current_ad: Option<AdDecision>,
    lifecycle_state: AdLifecycleState,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            daily_counter: DailyCounter::new(),
            frequency_state: FrequencyState::default(),
            country_result: None,
            current_ad: None,
            lifecycle_state: AdLifecycleState::Idle,
        }
    }
}

/// المحرك الرئيسي
pub struct RewardedAdsEngine {
    config: EngineConfig,
    state: RwLock<EngineState>,
    storage: Arc<dyn Storage>,
    catalog: RwLock<AdCatalog>,
    providers: RwLock<ProviderManager>,
    event_listener: Option<Arc<dyn EngineEventListener>>,
    country_source: Option<Arc<dyn CountryDataSource>>,
    initialized: bool,
}

impl RewardedAdsEngine {
    /// إنشاء محرك جديد
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            state: RwLock::new(EngineState::default()),
            storage: Arc::new(InMemoryStorage::new()),
            catalog: RwLock::new(AdCatalog::new()),
            providers: RwLock::new(ProviderManager::new()),
            event_listener: None,
            country_source: None,
            initialized: false,
        }
    }

    /// تعيين التخزين
    pub fn with_storage(mut self, storage: Arc<dyn Storage>) -> Self {
        self.storage = storage;
        self
    }

    /// تعيين مستمع الأحداث
    pub fn with_event_listener(mut self, listener: Arc<dyn EngineEventListener>) -> Self {
        self.event_listener = Some(listener);
        self
    }

    /// تحديث مستمع الأحداث
    pub fn set_event_listener(&mut self, listener: Arc<dyn EngineEventListener>) {
        self.event_listener = Some(listener);
    }

    /// تعيين مصدر بيانات الدولة
    pub fn with_country_source(mut self, source: Arc<dyn CountryDataSource>) -> Self {
        self.country_source = Some(source);
        self
    }

    /// تهيئة المحرك
    pub fn init(&mut self) -> Result<(), EngineError> {
        if self.config.mode == EngineMode::Disabled {
            log::info!("المحرك معطل");
            return Ok(());
        }

        // تحميل البيانات المخزنة
        self.load_state()?;

        // إعادة تعيين العداد إذا لزم الأمر
        self.reset_daily_counter_if_needed()?;

        self.initialized = true;
        log::info!("تم تهيئة محرك الإعلانات بنجاح");
        Ok(())
    }

    /// تحميل الحالة من التخزين
    fn load_state(&self) -> Result<(), StorageError> {
        let mut state = self.state.write().unwrap();

        if let Some(counter) = self.storage.load_daily_counter()? {
            state.daily_counter = counter;
        }

        if let Some(freq_state) = self.storage.load_frequency_state()? {
            state.frequency_state = freq_state;
        }

        if let Some(country) = self.storage.load_country_result()? {
            state.country_result = Some(country);
        }

        Ok(())
    }

    /// حفظ الحالة
    fn save_state(&self) -> Result<(), StorageError> {
        // نستخدم قفل القراءة هنا، لذا يجب التأكد من عدم استدعائها أثناء الاحتفاظ بقفل الكتابة
        let state = self.state.read().unwrap();
        self.save_state_internal(&state)
    }

    /// حفظ الحالة مع تمرير الحالة الحالية (لتجنب Deadlock)
    fn save_state_internal(&self, state: &EngineState) -> Result<(), StorageError> {
        self.storage.save_daily_counter(&state.daily_counter)?;
        self.storage.save_frequency_state(&state.frequency_state)?;
        if let Some(ref country) = state.country_result {
            self.storage.save_country_result(country)?;
        }
        Ok(())
    }

    /// تحديد دولة المستخدم
    pub fn detect_country(&self) -> CountryResult {
        // التحقق من النتيجة المخزنة
        {
            let state = self.state.read().unwrap();
            if let Some(ref result) = state.country_result {
                return result.clone();
            }
        }

        // تحديد جديد
        let _detector = CountryDetector::new(&self.config.country_detection);

        let result = if let Some(ref _source) = self.country_source {
            // تنفيذ التحديد باستخدام المصدر
            let _mock_detector = CountryDetector::new(&self.config.country_detection);
            // في التنفيذ الفعلي، سيستخدم المصدر
            CountryResult::global()
        } else {
            CountryResult::global()
        };

        // حفظ النتيجة
        {
            let mut state = self.state.write().unwrap();
            state.country_result = Some(result.clone());
        }

        let _ = self.save_state();
        result
    }

    /// تعيين الدولة يدوياً
    pub fn set_country_manual(&self, country_code: impl Into<String>) -> Result<(), EngineError> {
        if !self.config.country_detection.allow_manual_override {
            return Err(EngineError::Config("التعيين اليدوي غير مسموح".to_string()));
        }

        let old_country = {
            let state = self.state.read().unwrap();
            state
                .country_result
                .as_ref()
                .map(|r| r.country_code.clone())
                .unwrap_or_default()
        };

        let new_result = CountryResult::from_source(
            country_code.into().to_uppercase(),
            crate::types::CountrySource::Manual,
        );

        {
            let mut state = self.state.write().unwrap();
            state.country_result = Some(new_result.clone());
        }

        self.save_state()?;

        self.emit_event(EngineEvent::CountryChanged {
            old: old_country,
            new: new_result.country_code,
        });

        Ok(())
    }

    /// هل يمكن عرض إعلان؟
    pub fn can_show_ad(&self) -> bool {
        if !self.initialized || self.config.mode == EngineMode::Disabled {
            return false;
        }

        let state = self.state.read().unwrap();

        // التحقق من الحد اليومي
        if state.daily_counter.is_at_limit(self.config.max_daily_ads) {
            return false;
        }

        // في وضع الاختبار، السماح دائماً
        if self.config.mode == EngineMode::Test {
            return true;
        }

        true
    }

    /// اختيار إعلان
    pub fn select_ad(&self) -> Result<AdDecision, EngineError> {
        if !self.initialized {
            return Err(EngineError::NotInitialized);
        }

        if self.config.mode == EngineMode::Disabled {
            return Err(EngineError::Disabled);
        }

        let state = self.state.read().unwrap();
        if state.lifecycle_state != AdLifecycleState::Idle
            && state.lifecycle_state != AdLifecycleState::Failed
        {
            return Err(EngineError::Config("هناك إعلان قيد العمل بالفعل".into()));
        }

        if state.daily_counter.is_at_limit(self.config.max_daily_ads) {
            return Err(EngineError::DailyLimitReached);
        }

        let country_code = state
            .country_result
            .as_ref()
            .map(|r| r.country_code.clone())
            .unwrap_or_else(|| "GLOBAL".to_string());

        let catalog = self.catalog.read().unwrap();
        let frequency_state = state.frequency_state.clone();
        drop(state);

        let selector = AdSelector::new(&catalog, &country_code)
            .with_max_age_rating(self.config.max_age_rating)
            .with_frequency_state(&frequency_state)
            .with_cooldown(self.config.ad_cooldown_seconds);

        // محاولة اختيار إعلان مع Fallback إذا فشل الـ Load
        let candidates = selector.get_candidates();

        for (ad_info, is_local) in candidates {
            let provider_id = ad_info.provider_id.clone();
            let mut providers = self.providers.write().unwrap();

            if let Some(provider) = providers.get_provider_mut(&provider_id) {
                if !provider.is_available() {
                    continue;
                }

                // محاولة التحميل
                let load_success = {
                    #[cfg(feature = "tokio")]
                    {
                        let load_result = match tokio::runtime::Handle::try_current() {
                            Ok(h) => h.block_on(provider.load()),
                            Err(_) => {
                                if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                                    .enable_all()
                                    .build()
                                {
                                    rt.block_on(provider.load())
                                } else {
                                    Err(ProviderError::LoadFailed("Runtime error".into()))
                                }
                            }
                        };
                        load_result.is_ok()
                    }
                    #[cfg(not(feature = "tokio"))]
                    true // في بيئة الاختبار بدون tokio نفترض النجاح للـ Mock
                };

                if load_success {
                    let decision = AdDecision {
                        ad: ad_info.clone(),
                        reason: if is_local {
                            SelectionReason::CountryMatch
                        } else {
                            SelectionReason::GlobalFallback
                        },
                        is_fallback: !is_local,
                        decided_at: Utc::now(),
                    };

                    // تحديث الحالة
                    let mut state = self.state.write().unwrap();
                    state.current_ad = Some(decision.clone());
                    state.lifecycle_state = AdLifecycleState::Loaded;
                    drop(state);

                    self.emit_event(EngineEvent::AdEvent(crate::types::AdEvent::Loaded));
                    return Ok(decision);
                }
            }
        }

        Err(EngineError::NoAdAvailable)
    }

    /// بدء عرض الإعلان
    pub fn on_ad_started(&self) -> Result<(), EngineError> {
        let ad_id = {
            let mut state = self.state.write().unwrap();

            if state.lifecycle_state != AdLifecycleState::Loaded {
                return Err(EngineError::InvalidState(state.lifecycle_state));
            }

            let id = state
                .current_ad
                .as_ref()
                .map(|d| d.ad.id.clone())
                .ok_or(EngineError::NoAdAvailable)?;
            state.lifecycle_state = AdLifecycleState::Started;
            id
        };

        self.emit_event(EngineEvent::AdShowStarted { ad_id });
        self.emit_event(EngineEvent::AdEvent(crate::types::AdEvent::Started));
        Ok(())
    }

    /// اكتمال عرض الإعلان
    pub fn on_ad_completed(&self) -> Result<(), EngineError> {
        let ad_id = {
            let mut state = self.state.write().unwrap();

            if state.lifecycle_state != AdLifecycleState::Started {
                return Err(EngineError::InvalidState(state.lifecycle_state));
            }

            let id = state
                .current_ad
                .as_ref()
                .map(|d| d.ad.id.clone())
                .ok_or(EngineError::NoAdAvailable)?;

            state.daily_counter.increment();
            state.frequency_state.record_show(&id);
            state.current_ad = None;
            state.lifecycle_state = AdLifecycleState::Completed;
            let _ = self.save_state_internal(&state);
            id
        };

        self.emit_event(EngineEvent::AdShowCompleted {
            ad_id,
            watched_seconds: 0,
        });
        self.emit_event(EngineEvent::AdEvent(crate::types::AdEvent::Completed));

        // منح المكافأة والعودة لـ Idle في خطوة واحدة
        {
            let mut state = self.state.write().unwrap();
            state.lifecycle_state = AdLifecycleState::RewardGranted;
        }
        self.emit_event(EngineEvent::AdEvent(crate::types::AdEvent::RewardGranted));

        {
            let mut state = self.state.write().unwrap();
            state.lifecycle_state = AdLifecycleState::Idle;
        }

        Ok(())
    }

    /// فشل عرض الإعلان
    pub fn on_ad_failed(&self, code: AdErrorCode) {
        let ad_id = {
            let mut state = self.state.write().unwrap();
            let id = state.current_ad.as_ref().map(|d| d.ad.id.clone());
            state.current_ad = None;
            state.lifecycle_state = AdLifecycleState::Failed;
            id
        };

        if let Some(id) = ad_id {
            self.emit_event(EngineEvent::AdShowFailed {
                ad_id: id,
                error: code,
            });
        }
        self.emit_event(EngineEvent::AdEvent(crate::types::AdEvent::Failed(code)));

        {
            let mut state = self.state.write().unwrap();
            state.lifecycle_state = AdLifecycleState::Idle;
        }
    }

    /// إعادة تعيين العداد اليومي إذا لزم الأمر
    pub fn reset_daily_counter_if_needed(&self) -> Result<bool, StorageError> {
        let reset = {
            let mut state = self.state.write().unwrap();
            state.daily_counter.reset_if_new_day()
        };

        if reset {
            self.save_state()?;
            self.emit_event(EngineEvent::DailyCounterReset);
            log::info!("تم إعادة تعيين العداد اليومي");
        }

        Ok(reset)
    }

    /// إضافة إعلانات للكتالوج
    pub fn add_ads(&self, ads: impl IntoIterator<Item = crate::types::AdInfo>) {
        let mut catalog = self.catalog.write().unwrap();
        catalog.add_all(ads);
    }

    /// مسح الكتالوج
    pub fn clear_catalog(&self) {
        let mut catalog = self.catalog.write().unwrap();
        catalog.clear();
    }

    /// إضافة مزود
    pub fn add_provider(&self, provider: Box<dyn AdProvider>) {
        let mut providers = self.providers.write().unwrap();
        providers.add_provider(provider);
    }

    /// الحصول على معلومات الإصدار
    pub fn version_info(&self) -> VersionInfo {
        VersionInfo {
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            config_version: self.config.config_version.clone(),
        }
    }

    /// الحصول على العداد اليومي الحالي
    pub fn daily_count(&self) -> u32 {
        let state = self.state.read().unwrap();
        state.daily_counter.count
    }

    /// الحصول على الحد الأقصى اليومي
    pub fn max_daily_ads(&self) -> u32 {
        self.config.max_daily_ads
    }

    /// الحصول على الإعلانات المتبقية اليوم
    pub fn remaining_ads_today(&self) -> u32 {
        let state = self.state.read().unwrap();
        self.config
            .max_daily_ads
            .saturating_sub(state.daily_counter.count)
    }

    /// الحصول على وضع التشغيل
    pub fn mode(&self) -> EngineMode {
        self.config.mode
    }

    /// هل المحرك مهيأ؟
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// إرسال حدث
    fn emit_event(&self, event: EngineEvent) {
        if self.config.enable_debug_logging {
            log::debug!("حدث: {:?}", &event);
        }

        if let Some(ref listener) = self.event_listener {
            listener.on_event(event);
        }
    }

    /// مسح جميع البيانات
    pub fn clear_all_data(&self) -> Result<(), StorageError> {
        {
            let mut state = self.state.write().unwrap();
            *state = EngineState::default();
        }
        self.storage.clear_all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::AdInfo;

    fn create_test_engine() -> RewardedAdsEngine {
        let config = EngineConfig::test_config();
        let mut engine = RewardedAdsEngine::new(config);
        engine.init().unwrap();
        engine
    }

    fn add_mock_provider(engine: &RewardedAdsEngine, id: &str) {
        let provider = crate::providers::mock::MockProvider::new(id).initialized_for_test();
        engine.add_provider(Box::new(provider));
    }

    #[test]
    fn test_engine_initialization() {
        let engine = create_test_engine();
        assert!(engine.is_initialized());
        assert!(engine.can_show_ad());
    }

    #[test]
    fn test_daily_limit() {
        let mut config = EngineConfig::test_config();
        config.max_daily_ads = 2;

        let mut engine = RewardedAdsEngine::new(config);
        engine.init().unwrap();

        // إضافة مزود
        add_mock_provider(&engine, "test");

        // إضافة إعلانات للكتالوج
        let ads = vec![
            AdInfo::new("test", "ad1", 30, 5.0),
            AdInfo::new("test", "ad2", 30, 5.0),
            AdInfo::new("test", "ad3", 30, 5.0),
        ];
        engine.add_ads(ads);

        // عرض إعلانين
        for _ in 0..2 {
            let _ = engine.select_ad().unwrap();
            let _ = engine.on_ad_started();
            let _ = engine.on_ad_completed();
        }

        assert_eq!(engine.daily_count(), 2);
        assert_eq!(engine.remaining_ads_today(), 0);
        assert!(!engine.can_show_ad());
    }

    #[test]
    fn test_disabled_mode() {
        let mut config = EngineConfig::default();
        config.mode = EngineMode::Disabled;

        let mut engine = RewardedAdsEngine::new(config);
        engine.init().unwrap();

        assert!(!engine.can_show_ad());
        assert!(engine.select_ad().is_err());
    }

    #[test]
    fn test_version_info() {
        let engine = create_test_engine();
        let version = engine.version_info();

        assert!(!version.engine_version.is_empty());
        assert!(!version.config_version.is_empty());
    }
}
