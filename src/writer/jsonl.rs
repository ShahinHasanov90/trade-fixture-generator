use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use super::DeclarationWriter;
use crate::generator::Declaration;
use crate::Result;

pub struct JsonlWriter;

impl DeclarationWriter for JsonlWriter {
    fn write(&self, rows: &[Declaration], path: &Path) -> Result<()> {
        let file = File::create(path)?;
        let mut buf = BufWriter::new(file);
        for row in rows {
            let line = serde_json::to_string(row)?;
            buf.write_all(line.as_bytes())?;
            buf.write_all(b"\n")?;
        }
        buf.flush()?;
        Ok(())
    }
}
