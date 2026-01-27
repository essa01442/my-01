/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! منطق اختيار الإعلان (Phase 2)
//! Ad selection logic

use crate::types::{AdInfo, FrequencyState};

pub struct AdCatalog {
    ads: Vec<AdInfo>,
}

impl Default for AdCatalog {
    fn default() -> Self {
        Self::new()
    }
}

impl AdCatalog {
    pub fn new() -> Self {
        Self { ads: Vec::new() }
    }

    pub fn add_all(&mut self, ads: Vec<AdInfo>) {
        self.ads.extend(ads);
    }

    pub fn all(&self) -> &[AdInfo] {
        &self.ads
    }
}

pub struct AdSelector<'a> {
    catalog: &'a AdCatalog,
    country_code: String,
    frequency_state: Option<&'a FrequencyState>,
    cooldown_seconds: u64,
}

impl<'a> AdSelector<'a> {
    pub fn new(catalog: &'a AdCatalog, country_code: impl Into<String>) -> Self {
        Self {
            catalog,
            country_code: country_code.into(),
            frequency_state: None,
            cooldown_seconds: 0,
        }
    }

    pub fn with_frequency_state(mut self, state: &'a FrequencyState) -> Self {
        self.frequency_state = Some(state);
        self
    }

    pub fn with_cooldown(mut self, seconds: u64) -> Self {
        self.cooldown_seconds = seconds;
        self
    }

    /// الحصول على المرشحين مرتبين (المحلي أولاً، ثم حسب eCPM)
    pub fn get_candidates(&self) -> Vec<(AdInfo, bool)> {
        let mut candidates: Vec<(&AdInfo, bool)> = self
            .catalog
            .all()
            .iter()
            .filter(|ad| self.is_eligible(ad))
            .map(|ad| {
                let is_local = ad.targets_country(&self.country_code) && !ad.is_global();
                (ad, is_local)
            })
            .collect();

        // الترتيب: المحلي أولاً، ثم eCPM الأعلى
        candidates.sort_by(|a, b| {
            if a.1 != b.1 {
                return b.1.cmp(&a.1); // المحلي (true) أولاً
            }
            b.0.ecpm
                .partial_cmp(&a.0.ecpm)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        candidates
            .into_iter()
            .map(|(ad, is_local)| (ad.clone(), is_local))
            .collect()
    }

    fn is_eligible(&self, ad: &AdInfo) -> bool {
        if ad.is_expired() {
            return false;
        }

        // استهداف الدولة (يجب أن يكون عالمياً أو يطابق الدولة)
        if !ad.is_global() && !ad.targets_country(&self.country_code) {
            return false;
        }

        // Frequency capping
        if let Some(freq) = self.frequency_state {
            if !freq.can_show(&ad.provider_ad_id, self.cooldown_seconds) {
                return false;
            }
        }

        true
    }
}
