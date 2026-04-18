pub mod undervaluation;
pub mod misclassification;
pub mod sanctions_near_hit;
pub mod circular_trade;

use rand_chacha::ChaCha20Rng;

use crate::generator::Declaration;
use crate::spec::DeclarationSpec;

pub trait FraudInjector {
    fn inject(&self, decl: &mut Declaration, spec: &DeclarationSpec, rng: &mut ChaCha20Rng);
}
