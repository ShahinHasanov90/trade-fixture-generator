use chrono::NaiveDate;
use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::DeclarationGenerator;
use crate::spec::DeclarationSpec;

pub struct DateGenerator;

impl DeclarationGenerator for DateGenerator {
    type Output = String;

    fn generate(&self, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) -> String {
        let start = NaiveDate::parse_from_str(&spec.date_range.start, "%Y-%m-%d")
            .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2024, 1, 1).unwrap());
        let end = NaiveDate::parse_from_str(&spec.date_range.end, "%Y-%m-%d")
            .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2024, 12, 31).unwrap());

        let span = (end - start).num_days().max(1);
        let offset: i64 = rng.gen_range(0..span);
        let picked = start + chrono::Duration::days(offset);
        picked.format("%Y-%m-%d").to_string()
    }
}
