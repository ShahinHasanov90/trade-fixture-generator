use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::FraudInjector;
use crate::generator::Declaration;
use crate::spec::DeclarationSpec;

pub struct UndervaluationInjector;

impl FraudInjector for UndervaluationInjector {
    fn inject(&self, decl: &mut Declaration, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) {
        if rng.gen::<f64>() >= spec.fraud.undervaluation_rate {
            return;
        }
        let factor: f64 = rng.gen_range(0.05..0.25);
        decl.declared_value = (decl.declared_value * factor * 100.0).round() / 100.0;
        decl.flag_undervaluation = true;
    }
}
