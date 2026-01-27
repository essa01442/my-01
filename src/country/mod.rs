/*
 * Rewarded Video Ads Engine
 * Copyright (c) 2024 Rewarded Ads Engine Team
 * Licensed under the MIT or Apache-2.0 license.
 */
//! منطق تحديد دولة المستخدم (Phase 2)
//! User country detection logic

use crate::types::config::CountryDetectionConfig;
use crate::types::{CountryResult, CountrySource};

/// واجهة مصادر بيانات الدولة (تُنفذ في طبقة المنصة)
pub trait CountryDataSource: Send + Sync {
    /// رمز دولة SIM (ISO 2-letter)
    fn get_sim_country(&self) -> Option<String>;

    /// رمز دولة الشبكة (ISO 2-letter)
    fn get_network_country(&self) -> Option<String>;

    /// منطقة الجهاز (ISO 2-letter)
    fn get_device_region(&self) -> Option<String>;

    /// منطقة اللغة (ISO 2-letter)
    fn get_language_region(&self) -> Option<String>;

    /// التوقيت الزمني (IANA ID)
    fn get_timezone(&self) -> Option<String>;
}

/// محدد الدولة
pub struct CountryDetector<'a> {
    config: &'a CountryDetectionConfig,
}

impl<'a> CountryDetector<'a> {
    pub fn new(config: &'a CountryDetectionConfig) -> Self {
        Self { config }
    }

    /// تحديد الدولة بناءً على المصادر المتاحة والأولويات
    pub fn detect(&self, source: Option<&dyn CountryDataSource>) -> CountryResult {
        let source = match source {
            Some(ds) => ds,
            None => {
                return CountryResult::from_source(
                    self.config.fallback_country.clone(),
                    CountrySource::None,
                )
            }
        };

        let mut candidates: Vec<(CountrySource, String)> = Vec::new();

        if self.config.use_sim {
            if let Some(code) = source.get_sim_country() {
                if Self::is_valid_code(&code) {
                    candidates.push((CountrySource::SimCountry, code));
                }
            }
        }

        if self.config.use_network {
            if let Some(code) = source.get_network_country() {
                if Self::is_valid_code(&code) {
                    candidates.push((CountrySource::NetworkCountry, code));
                }
            }
        }

        if self.config.use_device_region {
            if let Some(code) = source.get_device_region() {
                if Self::is_valid_code(&code) {
                    candidates.push((CountrySource::DeviceRegion, code));
                }
            }
        }

        if self.config.use_language {
            if let Some(code) = source.get_language_region() {
                if Self::is_valid_code(&code) {
                    candidates.push((CountrySource::LanguageRegion, code));
                }
            }
        }

        if self.config.use_timezone {
            if let Some(tz) = source.get_timezone() {
                if let Some(code) = Self::map_timezone_to_country(&tz) {
                    candidates.push((CountrySource::Timezone, code));
                }
            }
        }

        // اختيار النتيجة ذات الأولوية الأعلى (Confidence الأعلى)
        candidates.sort_by(|a, b| b.0.priority().cmp(&a.0.priority()));

        match candidates.first() {
            Some((src, code)) => CountryResult::from_source(code.clone(), *src),
            None => CountryResult::from_source(
                self.config.fallback_country.clone(),
                CountrySource::None,
            ),
        }
    }

    fn is_valid_code(code: &str) -> bool {
        code.len() == 2 && code.chars().all(|c| c.is_ascii_alphabetic())
    }

    fn map_timezone_to_country(tz: &str) -> Option<String> {
        // قائمة مبسطة للخرائط التقريبية (يمكن توسيعها)
        match tz {
            "Asia/Riyadh" => Some("SA".to_string()),
            "Asia/Dubai" => Some("AE".to_string()),
            "Africa/Cairo" => Some("EG".to_string()),
            "Europe/London" => Some("GB".to_string()),
            "America/New_York" => Some("US".to_string()),
            _ => {
                if tz.starts_with("America/") {
                    Some("US".to_string())
                } else if tz.starts_with("Europe/") {
                    None
                }
                // غير محدد بما يكفي
                else {
                    None
                }
            }
        }
    }
}

/// مصدر بيانات وهمي للاختبار
#[derive(Default)]
pub struct MockCountryDataSource {
    pub sim: Option<String>,
    pub network: Option<String>,
    pub device: Option<String>,
    pub language: Option<String>,
    pub timezone: Option<String>,
}

impl CountryDataSource for MockCountryDataSource {
    fn get_sim_country(&self) -> Option<String> {
        self.sim.clone()
    }
    fn get_network_country(&self) -> Option<String> {
        self.network.clone()
    }
    fn get_device_region(&self) -> Option<String> {
        self.device.clone()
    }
    fn get_language_region(&self) -> Option<String> {
        self.language.clone()
    }
    fn get_timezone(&self) -> Option<String> {
        self.timezone.clone()
    }
}
