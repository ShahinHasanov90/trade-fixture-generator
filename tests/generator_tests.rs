use trade_fixture_generator::pipeline::{generate, generate_one};
use trade_fixture_generator::spec::DeclarationSpec;

const SPEC: &str = r#"
hs_chapters = ["84", "85"]
origins = ["CN", "DE"]
importers = ["Acme LLC", "Globex"]
ports = ["Baku", "Poti"]

[[value_bands]]
chapter_prefix = "*"
low = 100.0
high = 1000.0

[date_range]
start = "2024-01-01"
end = "2024-12-31"
"#;

#[test]
fn deterministic_given_same_seed() {
    let spec = DeclarationSpec::from_str(SPEC).expect("parse");
    let a = generate(&spec, 1_000, 123).expect("gen a");
    let b = generate(&spec, 1_000, 123).expect("gen b");
    assert_eq!(a, b);
}

#[test]
fn different_seeds_produce_different_rows() {
    let spec = DeclarationSpec::from_str(SPEC).expect("parse");
    let a = generate(&spec, 100, 1).expect("gen a");
    let b = generate(&spec, 100, 2).expect("gen b");
    assert_ne!(a, b);
}

#[test]
fn values_respect_band() {
    let spec = DeclarationSpec::from_str(SPEC).expect("parse");
    let rows = generate(&spec, 2_000, 777).expect("gen");
    for r in &rows {
        assert!(r.declared_value >= 0.0);
        assert!(r.declared_value <= 1000.0);
    }
}

#[test]
fn generate_one_matches_pipeline() {
    let spec = DeclarationSpec::from_str(SPEC).expect("parse");
    let rows = generate(&spec, 10, 42).expect("gen");
    for (i, r) in rows.iter().enumerate() {
        let single = generate_one(&spec, i as u64, 42);
        assert_eq!(*r, single);
    }
}
