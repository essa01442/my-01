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

    /// اختيار أفضل إعلان
    pub fn select(&self) -> Option<AdDecision> {
        // تصفية الإعلانات المناسبة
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

        if candidates.is_empty() {
            return None;
        }

        // فصل المحلي عن العالمي
        let (local, global): (Vec<_>, Vec<_>) =
            candidates.into_iter().partition(|(_, is_local)| *is_local);

        // محاولة الإعلانات المحلية أولاً
        if !local.is_empty() {
            let selected = Self::select_best(&local);
            if let Some((ad, _)) = selected {
                return Some(AdDecision {
                    ad: ad.clone(),
                    reason: SelectionReason::CountryMatch,
                    is_fallback: false,
                    decided_at: Utc::now(),
                });
            }
        }

        // Fallback للعالمي
        if !global.is_empty() {
            let selected = Self::select_best(&global);
            if let Some((ad, _)) = selected {
                return Some(AdDecision {
                    ad: ad.clone(),
                    reason: SelectionReason::GlobalFallback,
                    is_fallback: true,
                    decided_at: Utc::now(),
                });
            }
        }

        None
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

    /// اختيار أفضل إعلان من القائمة
    /// الأولوية: eCPM الأعلى، ثم المدة الأقصر
    fn select_best<'b>(candidates: &[(&'b AdInfo, bool)]) -> Option<(&'b AdInfo, bool)> {
        candidates
            .iter()
            .max_by(|a, b| {
                // مقارنة eCPM أولاً (الأعلى أفضل)
                let ecpm_cmp =
                    a.0.ecpm
                        .partial_cmp(&b.0.ecpm)
                        .unwrap_or(std::cmp::Ordering::Equal);

                if ecpm_cmp != std::cmp::Ordering::Equal {
                    return ecpm_cmp;
                }

                // مقارنة المدة (الأقصر أفضل)
                b.0.duration_seconds.cmp(&a.0.duration_seconds)
            })
            .map(|item| (item.0, item.1))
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
