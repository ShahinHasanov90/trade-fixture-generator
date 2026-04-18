use rand::Rng;
use rand_chacha::ChaCha20Rng;

use super::FraudInjector;
use crate::generator::Declaration;
use crate::spec::DeclarationSpec;

pub struct SanctionsNearHitInjector;

impl FraudInjector for SanctionsNearHitInjector {
    fn inject(&self, decl: &mut Declaration, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) {
        if rng.gen::<f64>() >= spec.fraud.sanctions_near_hit_rate {
            return;
        }
        if spec.fraud.sanctions_watchlist.is_empty() {
            return;
        }
        let base = &spec.fraud.sanctions_watchlist
            [rng.gen_range(0..spec.fraud.sanctions_watchlist.len())];
        decl.importer = perturb(base, rng);
        decl.flag_sanctions_near_hit = true;
    }
}

fn perturb(name: &str, rng: &mut ChaCha20Rng) -> String {
    let mut chars: Vec<char> = name.chars().collect();
    if chars.is_empty() {
        return name.to_string();
    }
    let idx = rng.gen_range(0..chars.len());
    let variants = ['a', 'e', 'i', 'o', 'u', 'y'];
    chars[idx] = variants[rng.gen_range(0..variants.len())];
    let suffix = if rng.gen::<bool>() { " LLC" } else { " Ltd" };
    format!("{}{}", chars.iter().collect::<String>(), suffix)
}
