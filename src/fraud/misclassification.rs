use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::FraudInjector;
use crate::generator::Declaration;
use crate::spec::DeclarationSpec;

pub struct MisclassificationInjector;

const LOW_DUTY_CHAPTERS: &[&str] = &["98", "99", "49", "97"];

impl FraudInjector for MisclassificationInjector {
    fn inject(&self, decl: &mut Declaration, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) {
        if rng.gen::<f64>() >= spec.fraud.misclassification_rate {
            return;
        }
        let new_chapter = LOW_DUTY_CHAPTERS[rng.gen_range(0..LOW_DUTY_CHAPTERS.len())];
        let rest = decl.hs_code.get(2..).unwrap_or("");
        decl.hs_code = format!("{}{}", new_chapter, rest);
        decl.flag_misclassification = true;
    }
}
