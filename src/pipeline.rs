use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use rayon::prelude::*;

use crate::fraud::circular_trade::CircularTradeInjector;
use crate::fraud::misclassification::MisclassificationInjector;
use crate::fraud::sanctions_near_hit::SanctionsNearHitInjector;
use crate::fraud::undervaluation::UndervaluationInjector;
use crate::fraud::FraudInjector;
use crate::generator::date::DateGenerator;
use crate::generator::hs_code::HsCodeGenerator;
use crate::generator::importer::ImporterGenerator;
use crate::generator::origin::OriginGenerator;
use crate::generator::port::PortGenerator;
use crate::generator::value::ValueGenerator;
use crate::generator::{Declaration, DeclarationGenerator};
use crate::spec::DeclarationSpec;
use crate::Result;

pub fn generate(spec: &DeclarationSpec, count: usize, seed: u64) -> Result<Vec<Declaration>> {
    spec.validate()?;

    let rows: Vec<Declaration> = (0..count)
        .into_par_iter()
        .map(|i| generate_one(spec, i as u64, seed))
        .collect();

    Ok(rows)
}

pub fn generate_one(spec: &DeclarationSpec, id: u64, seed: u64) -> Declaration {
    let mut rng = ChaCha20Rng::seed_from_u64(seed.wrapping_add(id));

    let hs_code = HsCodeGenerator.generate(spec, &mut rng);
    let declared_value = ValueGenerator.generate(spec, &hs_code, &mut rng);
    let origin = OriginGenerator.generate(spec, &mut rng);
    let importer = ImporterGenerator.generate(spec, &mut rng);
    let port = PortGenerator.generate(spec, &mut rng);
    let declared_at = DateGenerator.generate(spec, &mut rng);

    let mut decl = Declaration {
        id,
        hs_code,
        declared_value,
        origin,
        importer,
        port,
        declared_at,
        flag_undervaluation: false,
        flag_misclassification: false,
        flag_sanctions_near_hit: false,
        flag_circular_trade: false,
    };

    UndervaluationInjector.inject(&mut decl, spec, &mut rng);
    MisclassificationInjector.inject(&mut decl, spec, &mut rng);
    SanctionsNearHitInjector.inject(&mut decl, spec, &mut rng);
    CircularTradeInjector.inject(&mut decl, spec, &mut rng);

    decl
}
