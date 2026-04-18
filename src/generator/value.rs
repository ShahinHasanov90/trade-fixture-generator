use rand::Rng;
use rand_chacha::ChaCha20Rng;

use crate::spec::DeclarationSpec;

pub struct ValueGenerator;

impl ValueGenerator {
    pub fn generate(&self, spec: &DeclarationSpec, chapter: &str, rng: &mut ChaCha20Rng) -> f64 {
        let band = spec.band_for_chapter(chapter);
        let raw: f64 = rng.gen_range(band.low..band.high);
        (raw * 100.0).round() / 100.0
    }
}
