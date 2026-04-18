#![cfg(feature = "parquet")]

use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use arrow::array::{BooleanBuilder, Float64Builder, StringBuilder, UInt64Builder};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use parquet::arrow::arrow_writer::ArrowWriter;
use parquet::file::properties::WriterProperties;

use super::DeclarationWriter;
use crate::generator::Declaration;
use crate::{GeneratorError, Result};

pub struct ParquetWriter;

impl DeclarationWriter for ParquetWriter {
    fn write(&self, rows: &[Declaration], path: &Path) -> Result<()> {
        let schema = Arc::new(Schema::new(vec![
            Field::new("id", DataType::UInt64, false),
            Field::new("hs_code", DataType::Utf8, false),
            Field::new("declared_value", DataType::Float64, false),
            Field::new("origin", DataType::Utf8, false),
            Field::new("importer", DataType::Utf8, false),
            Field::new("port", DataType::Utf8, false),
            Field::new("declared_at", DataType::Utf8, false),
            Field::new("flag_undervaluation", DataType::Boolean, false),
            Field::new("flag_misclassification", DataType::Boolean, false),
            Field::new("flag_sanctions_near_hit", DataType::Boolean, false),
            Field::new("flag_circular_trade", DataType::Boolean, false),
        ]));

        let mut id = UInt64Builder::with_capacity(rows.len());
        let mut hs = StringBuilder::new();
        let mut val = Float64Builder::with_capacity(rows.len());
        let mut origin = StringBuilder::new();
        let mut importer = StringBuilder::new();
        let mut port = StringBuilder::new();
        let mut declared_at = StringBuilder::new();
        let mut f_under = BooleanBuilder::with_capacity(rows.len());
        let mut f_mis = BooleanBuilder::with_capacity(rows.len());
        let mut f_sanc = BooleanBuilder::with_capacity(rows.len());
        let mut f_circ = BooleanBuilder::with_capacity(rows.len());

        for r in rows {
            id.append_value(r.id);
            hs.append_value(&r.hs_code);
            val.append_value(r.declared_value);
            origin.append_value(&r.origin);
            importer.append_value(&r.importer);
            port.append_value(&r.port);
            declared_at.append_value(&r.declared_at);
            f_under.append_value(r.flag_undervaluation);
            f_mis.append_value(r.flag_misclassification);
            f_sanc.append_value(r.flag_sanctions_near_hit);
            f_circ.append_value(r.flag_circular_trade);
        }

        let batch = RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(id.finish()),
                Arc::new(hs.finish()),
                Arc::new(val.finish()),
                Arc::new(origin.finish()),
                Arc::new(importer.finish()),
                Arc::new(port.finish()),
                Arc::new(declared_at.finish()),
                Arc::new(f_under.finish()),
                Arc::new(f_mis.finish()),
                Arc::new(f_sanc.finish()),
                Arc::new(f_circ.finish()),
            ],
        )
        .map_err(|e| GeneratorError::Validation(format!("arrow batch: {e}")))?;

        let file = File::create(path)?;
        let props = WriterProperties::builder().build();
        let mut writer = ArrowWriter::try_new(file, schema, Some(props))
            .map_err(|e| GeneratorError::Validation(format!("parquet writer: {e}")))?;
        writer
            .write(&batch)
            .map_err(|e| GeneratorError::Validation(format!("parquet write: {e}")))?;
        writer
            .close()
            .map_err(|e| GeneratorError::Validation(format!("parquet close: {e}")))?;
        Ok(())
    }
}
