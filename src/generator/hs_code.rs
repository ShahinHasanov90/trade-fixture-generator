use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::DeclarationGenerator;
use crate::spec::DeclarationSpec;

pub struct HsCodeGenerator;

impl DeclarationGenerator for HsCodeGenerator {
    type Output = String;

    fn generate(&self, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) -> String {
        let chapter = &spec.hs_chapters[rng.gen_range(0..spec.hs_chapters.len())];
        let heading: u16 = rng.gen_range(1..=99);
        let subheading: u16 = rng.gen_range(0..=99);
        format!("{}{:02}.{:02}", chapter, heading, subheading)
    }
}
