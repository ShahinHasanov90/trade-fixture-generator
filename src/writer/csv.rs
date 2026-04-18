use std::path::Path;

use super::DeclarationWriter;
use crate::generator::Declaration;
use crate::Result;

pub struct CsvWriter;

impl DeclarationWriter for CsvWriter {
    fn write(&self, rows: &[Declaration], path: &Path) -> Result<()> {
        let mut wtr = ::csv::Writer::from_path(path)?;
        for row in rows {
            wtr.serialize(row)?;
        }
        wtr.flush()?;
        Ok(())
    }
}
