use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::DeclarationGenerator;
use crate::spec::DeclarationSpec;

pub struct ImporterGenerator;

impl DeclarationGenerator for ImporterGenerator {
    type Output = String;

    fn generate(&self, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) -> String {
        spec.importers[rng.gen_range(0..spec.importers.len())].clone()
    }
}
