pub mod hs_code;
pub mod value;
pub mod origin;
pub mod importer;
pub mod port;
pub mod date;

use rand_chacha::ChaCha20Rng;
use serde::{Deserialize, Serialize};

use crate::spec::DeclarationSpec;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Declaration {
    pub id: u64,
    pub hs_code: String,
    pub declared_value: f64,
    pub origin: String,
    pub importer: String,
    pub port: String,
    pub declared_at: String,
    pub flag_undervaluation: bool,
    pub flag_misclassification: bool,
    pub flag_sanctions_near_hit: bool,
    pub flag_circular_trade: bool,
}

impl Declaration {
    pub fn any_flag(&self) -> bool {
        self.flag_undervaluation
            || self.flag_misclassification
            || self.flag_sanctions_near_hit
            || self.flag_circular_trade
    }
}

pub trait DeclarationGenerator {
    type Output;

    fn generate(&self, spec: &DeclarationSpec, rng: &mut ChaCha20Rng) -> Self::Output;
}
