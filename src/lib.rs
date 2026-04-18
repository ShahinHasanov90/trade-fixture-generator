pub mod spec;
pub mod generator;
pub mod fraud;
pub mod writer;
pub mod pipeline;

pub use spec::{DeclarationSpec, FraudProfile, ValueBand};
pub use generator::{Declaration, DeclarationGenerator};
pub use pipeline::generate;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum GeneratorError {
    #[error("spec io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("spec parse error: {0}")]
    TomlParse(#[from] toml::de::Error),

    #[error("spec validation error: {0}")]
    Validation(String),

    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("csv error: {0}")]
    Csv(#[from] csv::Error),

    #[error("unsupported output format: {0}")]
    UnsupportedFormat(String),

    #[error("feature not enabled: {0}")]
    FeatureDisabled(&'static str),
}

pub type Result<T> = std::result::Result<T, GeneratorError>;
