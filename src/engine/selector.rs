/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! منطق اختيار الإعلان
//! Ad selection logic

use crate::types::{AdDecision, AdInfo, AgeRating, FrequencyState, SelectionReason};
use chrono::Utc;

/// كتالوج الإعلانات
#[derive(Debug, Default)]
pub struct AdCatalog {
    ads: Vec<AdInfo>,
}

impl AdCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    /// إضافة إعلان
    pub fn add(&mut self, ad: AdInfo) {
        self.ads.push(ad);
    }

    /// إضافة عدة إعلانات
    pub fn add_all(&mut self, ads: impl IntoIterator<Item = AdInfo>) {
        self.ads.extend(ads);
    }

    /// عدد الإعلانات
    pub fn len(&self) -> usize {
        self.ads.len()
    }

    /// هل الكتالوج فارغ؟
    pub fn is_empty(&self) -> bool {
        self.ads.is_empty()
    }

    /// مسح الكتالوج
    pub fn clear(&mut self) {
        self.ads.clear();
    }

    /// الحصول على جميع الإعلانات
    pub fn all(&self) -> &[AdInfo] {
        &self.ads
    }

    /// تصفية الإعلانات المنتهية
    pub fn remove_expired(&mut self) {
        self.ads.retain(|ad| !ad.is_expired());
    }
}

/// محدد الإعلان
pub struct AdSelector<'a> {
    catalog: &'a AdCatalog,
    country_code: String,
    max_age_rating: AgeRating,
    frequency_state: Option<&'a FrequencyState>,
    cooldown_seconds: u64,
}

impl<'a> AdSelector<'a> {
    pub fn new(catalog: &'a AdCatalog, country_code: impl Into<String>) -> Self {
        Self {
            catalog,
            country_code: country_code.into(),
            max_age_rating: AgeRating::Everyone,
            frequency_state: None,
            cooldown_seconds: 3600,
        }
    }

    /// تعيين الحد الأقصى للتصنيف العمري
    pub fn with_max_age_rating(mut self, rating: AgeRating) -> Self {
        self.max_age_rating = rating;
        self
    }

    /// تعيين حالة التكرار
    pub fn with_frequency_state(mut self, state: &'a FrequencyState) -> Self {
        self.frequency_state = Some(state);
        self
    }

    /// تعيين فترة الانتظار
    pub fn with_cooldown(mut self, seconds: u64) -> Self {
        self.cooldown_seconds = seconds;
        self
    }

    /// الحصول على جميع المرشحين مرتبين حسب الأولوية
    pub fn get_candidates(&self) -> Vec<(AdInfo, bool)> {
        let candidates: Vec<(&AdInfo, bool)> = self
            .catalog
            .all()
            .iter()
            .filter(|ad| self.is_eligible(ad))
            .map(|ad| {
                let is_local = ad.targets_country(&self.country_code) && !ad.is_global();
                (ad, is_local)
            })
            .collect();

        // فصل المحلي عن العالمي
        let (mut local, mut global): (Vec<_>, Vec<_>) =
            candidates.into_iter().partition(|(_, is_local)| *is_local);

        // ترتيب المجموعتين
        Self::sort_candidates(&mut local);
        Self::sort_candidates(&mut global);

        // الدمج (المحلي أولاً)
        let mut result = Vec::new();
        result.extend(
            local
                .into_iter()
                .map(|(ad, is_local)| (ad.clone(), is_local)),
        );
        result.extend(
            global
                .into_iter()
                .map(|(ad, is_local)| (ad.clone(), is_local)),
        );
        result
    }

    /// ترتيب المرشحين حسب eCPM ثم المدة
    fn sort_candidates(candidates: &mut [(&AdInfo, bool)]) {
        candidates.sort_by(|a, b| {
            let ecpm_cmp =
                b.0.ecpm
                    .partial_cmp(&a.0.ecpm)
                    .unwrap_or(std::cmp::Ordering::Equal);
            if ecpm_cmp != std::cmp::Ordering::Equal {
                return ecpm_cmp;
            }
            a.0.duration_seconds.cmp(&b.0.duration_seconds)
        });
    }

    /// اختيار أفضل إعلان (للتوافق مع المرحلة 1)
    pub fn select(&self) -> Option<AdDecision> {
        self.get_candidates()
            .first()
            .map(|(ad, is_local)| AdDecision {
                ad: ad.clone(),
                reason: if *is_local {
                    SelectionReason::CountryMatch
                } else {
                    SelectionReason::GlobalFallback
                },
                is_fallback: !is_local,
                decided_at: Utc::now(),
            })
    }

    /// هل الإعلان مؤهل للعرض؟
    fn is_eligible(&self, ad: &AdInfo) -> bool {
        // التحقق من انتهاء الصلاحية
        if ad.is_expired() {
            return false;
        }

        // التحقق من التصنيف العمري
        if ad.age_rating > self.max_age_rating {
            return false;
        }

        // التحقق من الاستهداف الجغرافي
        if !ad.is_global() && !ad.targets_country(&self.country_code) {
            return false;
        }

        // التحقق من Frequency capping
        if let Some(freq_state) = self.frequency_state {
            if !freq_state.can_show(&ad.id, self.cooldown_seconds) {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_ad(id: &str, ecpm: f32, duration: u32, countries: Vec<&str>) -> AdInfo {
        let mut ad = AdInfo::new("test_provider", id, duration, ecpm);
        ad.id = id.to_string(); // استخدام نفس المعرف للاختبار
        ad.target_countries = countries.into_iter().map(String::from).collect();
        ad
    }

    #[test]
    fn test_select_highest_ecpm() {
        let mut catalog = AdCatalog::new();
        catalog.add(create_test_ad("ad1", 5.0, 30, vec![]));
        catalog.add(create_test_ad("ad2", 10.0, 30, vec![]));
        catalog.add(create_test_ad("ad3", 3.0, 30, vec![]));

        let selector = AdSelector::new(&catalog, "US");
        let decision = selector.select().unwrap();

        assert_eq!(decision.ad.provider_ad_id, "ad2");
    }

    #[test]
    fn test_select_shortest_duration_on_equal_ecpm() {
        let mut catalog = AdCatalog::new();
        catalog.add(create_test_ad("ad1", 5.0, 45, vec![]));
        catalog.add(create_test_ad("ad2", 5.0, 30, vec![]));
        catalog.add(create_test_ad("ad3", 5.0, 60, vec![]));

        let selector = AdSelector::new(&catalog, "US");
        let decision = selector.select().unwrap();

        assert_eq!(decision.ad.provider_ad_id, "ad2");
    }

    #[test]
    fn test_prefer_local_over_global() {
        let mut catalog = AdCatalog::new();
        catalog.add(create_test_ad("global", 10.0, 30, vec![]));
        catalog.add(create_test_ad("local", 5.0, 30, vec!["SA"]));

        let selector = AdSelector::new(&catalog, "SA");
        let decision = selector.select().unwrap();

        assert_eq!(decision.ad.provider_ad_id, "local");
        assert!(!decision.is_fallback);
    }

    #[test]
    fn test_fallback_to_global() {
        let mut catalog = AdCatalog::new();
        catalog.add(create_test_ad("global", 5.0, 30, vec![]));
        catalog.add(create_test_ad("local_other", 10.0, 30, vec!["UK"]));

        let selector = AdSelector::new(&catalog, "SA");
        let decision = selector.select().unwrap();

        assert_eq!(decision.ad.provider_ad_id, "global");
        assert!(decision.is_fallback);
    }

    #[test]
    fn test_frequency_capping() {
        let mut catalog = AdCatalog::new();
        catalog.add(create_test_ad("ad1", 10.0, 30, vec![]));
        catalog.add(create_test_ad("ad2", 5.0, 30, vec![]));

        let mut freq_state = FrequencyState::default();
        freq_state.record_show("ad1");

        let selector = AdSelector::new(&catalog, "US")
            .with_frequency_state(&freq_state)
            .with_cooldown(3600);

        let decision = selector.select().unwrap();
        assert_eq!(decision.ad.provider_ad_id, "ad2");
    }

    #[test]
    fn test_age_rating_filter() {
        let mut catalog = AdCatalog::new();

        let mut ad1 = create_test_ad("ad1", 10.0, 30, vec![]);
        ad1.age_rating = AgeRating::Age12Plus;

        let mut ad2 = create_test_ad("ad2", 5.0, 30, vec![]);
        ad2.age_rating = AgeRating::Everyone;

        catalog.add(ad1);
        catalog.add(ad2);

        let selector = AdSelector::new(&catalog, "US").with_max_age_rating(AgeRating::Everyone);

        let decision = selector.select().unwrap();
        assert_eq!(decision.ad.provider_ad_id, "ad2");
    }

    #[test]
    fn test_empty_catalog() {
        let catalog = AdCatalog::new();
        let selector = AdSelector::new(&catalog, "US");
        assert!(selector.select().is_none());
    }
}
