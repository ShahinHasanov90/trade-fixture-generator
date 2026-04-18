use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::FraudInjector;
use crate::generator::Declaration;
use crate::spec::DeclarationSpec;

pub struct CircularTradeInjector;

impl FraudInjector for CircularTradeInjector {
    fn inject(&self, decl: &mut Declaration, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) {
        if rng.gen::<f64>() >= spec.fraud.circular_trade_rate {
            return;
        }
        let hop: u8 = rng.gen_range(1..=4);
        decl.importer = format!("{} [loop-hop-{}]", decl.importer, hop);
        decl.flag_circular_trade = true;
    }
}
