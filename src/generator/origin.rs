use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::DeclarationGenerator;
use crate::spec::DeclarationSpec;

pub struct OriginGenerator;

impl DeclarationGenerator for OriginGenerator {
    type Output = String;

    fn generate(&self, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) -> String {
        spec.origins[rng.gen_range(0..spec.origins.len())].clone()
    }
}
