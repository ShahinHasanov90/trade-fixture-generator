use trade_fixture_generator::spec::DeclarationSpec;

const MINIMAL: &str = r#"
hs_chapters = ["84", "85"]
origins = ["CN", "DE"]
importers = ["Acme LLC", "Globex"]
ports = ["Baku", "Poti"]

[[value_bands]]
chapter_prefix = "*"
low = 100.0
high = 5000.0

[date_range]
start = "2024-01-01"
end = "2024-06-30"

[fraud]
undervaluation_rate = 0.1
misclassification_rate = 0.05
sanctions_near_hit_rate = 0.02
circular_trade_rate = 0.01
"#;

#[test]
fn parses_minimal_spec() {
    let spec = DeclarationSpec::from_str(MINIMAL).expect("parse");
    assert_eq!(spec.hs_chapters.len(), 2);
    assert_eq!(spec.origins.len(), 2);
    assert_eq!(spec.importers.len(), 2);
    assert_eq!(spec.ports.len(), 2);
}

#[test]
fn rejects_empty_chapters() {
    let bad = r#"
hs_chapters = []
origins = ["CN"]
importers = ["X"]
ports = ["P"]
"#;
    assert!(DeclarationSpec::from_str(bad).is_err());
}

#[test]
fn rejects_out_of_range_fraud_rate() {
    let bad = r#"
hs_chapters = ["84"]
origins = ["CN"]
importers = ["X"]
ports = ["P"]

[fraud]
undervaluation_rate = 1.5
"#;
    assert!(DeclarationSpec::from_str(bad).is_err());
}

#[test]
fn rejects_inverted_value_band() {
    let bad = r#"
hs_chapters = ["84"]
origins = ["CN"]
importers = ["X"]
ports = ["P"]

[[value_bands]]
chapter_prefix = "*"
low = 500.0
high = 100.0
"#;
    assert!(DeclarationSpec::from_str(bad).is_err());
}

#[test]
fn band_for_chapter_falls_back_to_wildcard() {
    let spec = DeclarationSpec::from_str(MINIMAL).expect("parse");
    let band = spec.band_for_chapter("84");
    assert!((band.low - 100.0).abs() < f64::EPSILON);
    assert!((band.high - 5000.0).abs() < f64::EPSILON);
}
