/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 * For commercial licensing, see LICENSE_MODELS.md.
 */
//! منطق تحديد دولة المستخدم
//! User country detection logic

use crate::types::config::CountryDetectionConfig;
use crate::types::{CountryResult, CountrySource};

/// واجهة مصادر بيانات الدولة
/// يتم تنفيذها من طبقة المنصة (Android/iOS/etc)
pub trait CountryDataSource: Send + Sync {
    /// الحصول على رمز دولة SIM
    fn get_sim_country(&self) -> Option<String>;

    /// الحصول على رمز دولة الشبكة
    fn get_network_country(&self) -> Option<String>;

    /// الحصول على منطقة الجهاز
    fn get_device_region(&self) -> Option<String>;

    /// الحصول على منطقة اللغة
    fn get_language_region(&self) -> Option<String>;

    /// الحصول على المنطقة الزمنية
    fn get_timezone(&self) -> Option<String>;
}

/// محدد الدولة
pub struct CountryDetector<'a> {
    config: &'a CountryDetectionConfig,
    data_source: Option<Box<dyn CountryDataSource>>,
    manual_override: Option<String>,
}

impl<'a> CountryDetector<'a> {
    /// إنشاء محدد جديد
    pub fn new(config: &'a CountryDetectionConfig) -> Self {
        Self {
            config,
            data_source: None,
            manual_override: None,
        }
    }

    /// تعيين مصدر البيانات
    pub fn with_data_source(mut self, source: Box<dyn CountryDataSource>) -> Self {
        self.data_source = Some(source);
        self
    }

    /// تعيين تجاوز يدوي
    pub fn with_manual_override(mut self, country_code: impl Into<String>) -> Self {
        if self.config.allow_manual_override {
            self.manual_override = Some(country_code.into().to_uppercase());
        }
        self
    }

    /// تحديد الدولة
    pub fn detect(&self) -> CountryResult {
        // التجاوز اليدوي له الأولوية القصوى
        if let Some(ref code) = self.manual_override {
            return CountryResult::from_source(code.clone(), CountrySource::Manual);
        }

        let source = match &self.data_source {
            Some(ds) => ds,
            None => return CountryResult::global(),
        };

        // جمع النتائج من جميع المصادر
        let mut candidates: Vec<(CountrySource, String)> = Vec::new();

        // شريحة SIM (أعلى ثقة)
        if self.config.use_sim {
            if let Some(code) = source.get_sim_country() {
                if Self::is_valid_country_code(&code) {
                    candidates.push((CountrySource::SimCountry, code.to_uppercase()));
                }
            }
        }

        // شبكة الهاتف
        if self.config.use_network {
            if let Some(code) = source.get_network_country() {
                if Self::is_valid_country_code(&code) {
                    candidates.push((CountrySource::NetworkCountry, code.to_uppercase()));
                }
            }
        }

        // منطقة الجهاز
        if self.config.use_device_region {
            if let Some(code) = source.get_device_region() {
                if Self::is_valid_country_code(&code) {
                    candidates.push((CountrySource::DeviceRegion, code.to_uppercase()));
                }
            }
        }

        // لغة النظام
        if self.config.use_language {
            if let Some(code) = source.get_language_region() {
                if Self::is_valid_country_code(&code) {
                    candidates.push((CountrySource::LanguageRegion, code.to_uppercase()));
                }
            }
        }

        // المنطقة الزمنية (أضعف إشارة)
        if self.config.use_timezone {
            if let Some(tz) = source.get_timezone() {
                if let Some(code) = Self::timezone_to_country(&tz) {
                    candidates.push((CountrySource::Timezone, code));
                }
            }
        }

        // اختيار الأعلى أولوية
        candidates.sort_by(|a, b| b.0.priority().cmp(&a.0.priority()));

        match candidates.first() {
            Some((source, code)) => CountryResult::from_source(code.clone(), *source),
            None => CountryResult::global(),
        }
    }

    /// التحقق من صحة رمز الدولة
    fn is_valid_country_code(code: &str) -> bool {
        // رمز ISO 3166-1 alpha-2
        code.len() == 2 && code.chars().all(|c| c.is_ascii_alphabetic())
    }

    /// تحويل المنطقة الزمنية إلى رمز دولة (تقريبي)
    fn timezone_to_country(timezone: &str) -> Option<String> {
        // قائمة مبسطة - يمكن توسيعها
        let mappings = [
            ("America/New_York", "US"),
            ("America/Los_Angeles", "US"),
            ("America/Chicago", "US"),
            ("Europe/London", "GB"),
            ("Europe/Paris", "FR"),
            ("Europe/Berlin", "DE"),
            ("Europe/Madrid", "ES"),
            ("Europe/Rome", "IT"),
            ("Asia/Tokyo", "JP"),
            ("Asia/Shanghai", "CN"),
            ("Asia/Hong_Kong", "HK"),
            ("Asia/Singapore", "SG"),
            ("Asia/Seoul", "KR"),
            ("Asia/Dubai", "AE"),
            ("Asia/Riyadh", "SA"),
            ("Asia/Kuwait", "KW"),
            ("Asia/Bahrain", "BH"),
            ("Asia/Qatar", "QA"),
            ("Africa/Cairo", "EG"),
            ("Australia/Sydney", "AU"),
            ("Australia/Melbourne", "AU"),
            ("Pacific/Auckland", "NZ"),
        ];

        for (tz, code) in mappings {
            if timezone.eq_ignore_ascii_case(tz) {
                return Some(code.to_string());
            }
        }

        // محاولة استخراج من البادئة
        if timezone.starts_with("America/") {
            return Some("US".to_string());
        }
        if timezone.starts_with("Europe/") {
            // افتراضي لأوروبا
            return None;
        }

        None
    }
}

/// مصدر بيانات وهمي للاختبار
#[derive(Default)]
pub struct MockCountryDataSource {
    pub sim_country: Option<String>,
    pub network_country: Option<String>,
    pub device_region: Option<String>,
    pub language_region: Option<String>,
    pub timezone: Option<String>,
}

impl CountryDataSource for MockCountryDataSource {
    fn get_sim_country(&self) -> Option<String> {
        self.sim_country.clone()
    }

    fn get_network_country(&self) -> Option<String> {
        self.network_country.clone()
    }

    fn get_device_region(&self) -> Option<String> {
        self.device_region.clone()
    }

    fn get_language_region(&self) -> Option<String> {
        self.language_region.clone()
    }

    fn get_timezone(&self) -> Option<String> {
        self.timezone.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_from_sim() {
        let config = CountryDetectionConfig::default();
        let mut source = MockCountryDataSource::default();
        source.sim_country = Some("SA".to_string());
        source.network_country = Some("US".to_string());

        let detector =
            CountryDetector::new(&config).with_data_source(Box::new(source));

        let result = detector.detect();
        assert_eq!(result.country_code, "SA");
        assert_eq!(result.source, CountrySource::SimCountry);
    }

    #[test]
    fn test_detect_fallback_to_network() {
        let config = CountryDetectionConfig::default();
        let mut source = MockCountryDataSource::default();
        source.network_country = Some("UK".to_string());

        let detector =
            CountryDetector::new(&config).with_data_source(Box::new(source));

        let result = detector.detect();
        assert_eq!(result.country_code, "UK");
        assert_eq!(result.source, CountrySource::NetworkCountry);
    }

    #[test]
    fn test_detect_manual_override() {
        let config = CountryDetectionConfig::default();
        let mut source = MockCountryDataSource::default();
        source.sim_country = Some("SA".to_string());

        let detector = CountryDetector::new(&config)
            .with_data_source(Box::new(source))
            .with_manual_override("EG");

        let result = detector.detect();
        assert_eq!(result.country_code, "EG");
        assert_eq!(result.source, CountrySource::Manual);
    }

    #[test]
    fn test_detect_global_fallback() {
        let config = CountryDetectionConfig::default();
        let source = MockCountryDataSource::default();

        let detector =
            CountryDetector::new(&config).with_data_source(Box::new(source));

        let result = detector.detect();
        assert_eq!(result.country_code, "GLOBAL");
        assert_eq!(result.source, CountrySource::None);
    }

    #[test]
    fn test_invalid_country_code() {
        assert!(CountryDetector::is_valid_country_code("US"));
        assert!(CountryDetector::is_valid_country_code("sa"));
        assert!(!CountryDetector::is_valid_country_code("USA"));
        assert!(!CountryDetector::is_valid_country_code("1A"));
        assert!(!CountryDetector::is_valid_country_code(""));
    }
}
