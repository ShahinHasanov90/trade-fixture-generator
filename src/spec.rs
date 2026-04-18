use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::{GeneratorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeclarationSpec {
    pub hs_chapters: Vec<String>,
    pub origins: Vec<String>,
    pub importers: Vec<String>,
    pub ports: Vec<String>,
    #[serde(default = "default_value_bands")]
    pub value_bands: Vec<ValueBand>,
    #[serde(default = "default_date_range")]
    pub date_range: DateRange,
    #[serde(default)]
    pub fraud: FraudProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueBand {
    pub chapter_prefix: String,
    pub low: f64,
    pub high: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateRange {
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FraudProfile {
    #[serde(default)]
    pub undervaluation_rate: f64,
    #[serde(default)]
    pub misclassification_rate: f64,
    #[serde(default)]
    pub sanctions_near_hit_rate: f64,
    #[serde(default)]
    pub circular_trade_rate: f64,
    #[serde(default = "default_sanctions_watchlist")]
    pub sanctions_watchlist: Vec<String>,
}

fn default_value_bands() -> Vec<ValueBand> {
    vec![ValueBand {
        chapter_prefix: "*".into(),
        low: 100.0,
        high: 50_000.0,
    }]
}

fn default_date_range() -> DateRange {
    DateRange {
        start: "2024-01-01".into(),
        end: "2024-12-31".into(),
    }
}

fn default_sanctions_watchlist() -> Vec<String> {
    vec![
        "Rosneft".into(),
        "Gazprom".into(),
        "Huawei Tech".into(),
        "Sinopec".into(),
    ]
}

impl DeclarationSpec {
    pub fn from_path<P: AsRef<Path>>(path: P) -> Result<Self> {
        let text = fs::read_to_string(path)?;
        let spec: DeclarationSpec = toml::from_str(&text)?;
        spec.validate()?;
        Ok(spec)
    }

    pub fn from_str(text: &str) -> Result<Self> {
        let spec: DeclarationSpec = toml::from_str(text)?;
        spec.validate()?;
        Ok(spec)
    }

    pub fn validate(&self) -> Result<()> {
        if self.hs_chapters.is_empty() {
            return Err(GeneratorError::Validation(
                "hs_chapters must not be empty".into(),
            ));
        }
        if self.origins.is_empty() {
            return Err(GeneratorError::Validation(
                "origins must not be empty".into(),
            ));
        }
        if self.importers.is_empty() {
            return Err(GeneratorError::Validation(
                "importers must not be empty".into(),
            ));
        }
        if self.ports.is_empty() {
            return Err(GeneratorError::Validation("ports must not be empty".into()));
        }
        for rate in [
            self.fraud.undervaluation_rate,
            self.fraud.misclassification_rate,
            self.fraud.sanctions_near_hit_rate,
            self.fraud.circular_trade_rate,
        ] {
            if !(0.0..=1.0).contains(&rate) {
                return Err(GeneratorError::Validation(format!(
                    "fraud rate out of [0,1]: {rate}"
                )));
            }
        }
        for band in &self.value_bands {
            if band.low < 0.0 || band.high <= band.low {
                return Err(GeneratorError::Validation(format!(
                    "bad value band for prefix {}",
                    band.chapter_prefix
                )));
            }
        }
        Ok(())
    }

    pub fn band_for_chapter(&self, chapter: &str) -> &ValueBand {
        self.value_bands
            .iter()
            .find(|b| chapter.starts_with(&b.chapter_prefix) || b.chapter_prefix == "*")
            .unwrap_or(&self.value_bands[0])
    }
}
