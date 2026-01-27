/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! واجهة التخزين المحلي (Phase 2)
//! Local storage interface

use crate::types::{AdSuppressionState, CountryResult, DailyCounter, FrequencyState};

pub mod sqlite;

pub trait Storage: Send + Sync {
    fn save_daily_counter(&self, counter: &DailyCounter) -> Result<(), String>;
    fn load_daily_counter(&self) -> Result<Option<DailyCounter>, String>;

    fn save_frequency_state(&self, state: &FrequencyState) -> Result<(), String>;
    fn load_frequency_state(&self) -> Result<Option<FrequencyState>, String>;

    fn save_country_result(&self, result: &CountryResult) -> Result<(), String>;
    fn load_country_result(&self) -> Result<Option<CountryResult>, String>;

    fn save_suppression_state(&self, state: &AdSuppressionState) -> Result<(), String>;
    fn load_suppression_state(&self) -> Result<Option<AdSuppressionState>, String>;

    fn clear_all(&self) -> Result<(), String>;
}

/// تخزين في الذاكرة (للاختبار)
#[derive(Default)]
pub struct InMemoryStorage {
    daily_counter: std::sync::RwLock<Option<DailyCounter>>,
    frequency_state: std::sync::RwLock<Option<FrequencyState>>,
    country_result: std::sync::RwLock<Option<CountryResult>>,
    suppression_state: std::sync::RwLock<Option<AdSuppressionState>>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Storage for InMemoryStorage {
    fn save_daily_counter(&self, counter: &DailyCounter) -> Result<(), String> {
        *self.daily_counter.write().unwrap() = Some(counter.clone());
        Ok(())
    }
    fn load_daily_counter(&self) -> Result<Option<DailyCounter>, String> {
        Ok(self.daily_counter.read().unwrap().clone())
    }
    fn save_frequency_state(&self, state: &FrequencyState) -> Result<(), String> {
        *self.frequency_state.write().unwrap() = Some(state.clone());
        Ok(())
    }
    fn load_frequency_state(&self) -> Result<Option<FrequencyState>, String> {
        Ok(self.frequency_state.read().unwrap().clone())
    }
    fn save_country_result(&self, result: &CountryResult) -> Result<(), String> {
        *self.country_result.write().unwrap() = Some(result.clone());
        Ok(())
    }
    fn load_country_result(&self) -> Result<Option<CountryResult>, String> {
        Ok(self.country_result.read().unwrap().clone())
    }
    fn save_suppression_state(&self, state: &AdSuppressionState) -> Result<(), String> {
        *self.suppression_state.write().unwrap() = Some(state.clone());
        Ok(())
    }
    fn load_suppression_state(&self) -> Result<Option<AdSuppressionState>, String> {
        Ok(self.suppression_state.read().unwrap().clone())
    }
    fn clear_all(&self) -> Result<(), String> {
        *self.daily_counter.write().unwrap() = None;
        *self.frequency_state.write().unwrap() = None;
        *self.country_result.write().unwrap() = None;
        *self.suppression_state.write().unwrap() = None;
        Ok(())
    }
}
