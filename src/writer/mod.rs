pub mod jsonl;
pub mod csv;
#[cfg(feature = "parquet")]
pub mod parquet;

use std::path::Path;

use crate::generator::Declaration;
use crate::{GeneratorError, Result};

pub trait DeclarationWriter {
    fn write(&self, rows: &[Declaration], path: &Path) -> Result<()>;
}

pub fn write_to_path(rows: &[Declaration], path: &Path) -> Result<()> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "jsonl" | "ndjson" | "json" => jsonl::JsonlWriter.write(rows, path),
        "csv" => csv::CsvWriter.write(rows, path),
        "parquet" => write_parquet(rows, path),
        other => Err(GeneratorError::UnsupportedFormat(other.into())),
    }
}

#[cfg(feature = "parquet")]
fn write_parquet(rows: &[Declaration], path: &Path) -> Result<()> {
    parquet::ParquetWriter.write(rows, path)
}

#[cfg(not(feature = "parquet"))]
fn write_parquet(_rows: &[Declaration], _path: &Path) -> Result<()> {
    Err(GeneratorError::FeatureDisabled("parquet"))
}
