use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::DeclarationGenerator;
use crate::spec::DeclarationSpec;

pub struct PortGenerator;

impl DeclarationGenerator for PortGenerator {
    type Output = String;

    fn generate(&self, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) -> String {
        spec.ports[rng.gen_range(0..spec.ports.len())].clone()
    }
}
