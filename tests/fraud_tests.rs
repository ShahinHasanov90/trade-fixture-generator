use trade_fixture_generator::pipeline::generate;
use trade_fixture_generator::spec::DeclarationSpec;

fn base_spec(
    und: f64,
    mis: f64,
    sanc: f64,
    circ: f64,
) -> DeclarationSpec {
    let text = format!(
        r#"
hs_chapters = ["84", "85", "61", "72"]
origins = ["CN", "DE", "TR", "RU"]
importers = ["Acme LLC", "Globex", "Initech", "Umbrella"]
ports = ["Baku", "Poti", "Istanbul"]

[[value_bands]]
chapter_prefix = "*"
low = 100.0
high = 5000.0

[date_range]
start = "2024-01-01"
end = "2024-12-31"

[fraud]
undervaluation_rate = {und}
misclassification_rate = {mis}
sanctions_near_hit_rate = {sanc}
circular_trade_rate = {circ}
"#
    );
    DeclarationSpec::from_str(&text).expect("parse")
}

fn rate(rows: &[trade_fixture_generator::Declaration], f: impl Fn(&trade_fixture_generator::Declaration) -> bool) -> f64 {
    rows.iter().filter(|r| f(r)).count() as f64 / rows.len() as f64
}

#[test]
fn undervaluation_rate_within_tolerance() {
    let spec = base_spec(0.20, 0.0, 0.0, 0.0);
    let rows = generate(&spec, 10_000, 7).expect("gen");
    let r = rate(&rows, |d| d.flag_undervaluation);
    assert!((0.17..=0.23).contains(&r), "rate was {r}");
}

#[test]
fn misclassification_rewrites_chapter() {
    let spec = base_spec(0.0, 1.0, 0.0, 0.0);
    let rows = generate(&spec, 1_000, 9).expect("gen");
    assert!(rows.iter().all(|d| d.flag_misclassification));
    assert!(rows.iter().all(|d| {
        let ch = &d.hs_code[..2];
        matches!(ch, "98" | "99" | "49" | "97")
    }));
}

#[test]
fn sanctions_near_hit_sets_flag_and_importer() {
    let spec = base_spec(0.0, 0.0, 1.0, 0.0);
    let rows = generate(&spec, 500, 11).expect("gen");
    assert!(rows.iter().all(|d| d.flag_sanctions_near_hit));
    assert!(rows
        .iter()
        .all(|d| d.importer.ends_with(" LLC") || d.importer.ends_with(" Ltd")));
}

#[test]
fn circular_trade_tags_hop_suffix() {
    let spec = base_spec(0.0, 0.0, 0.0, 1.0);
    let rows = generate(&spec, 500, 13).expect("gen");
    assert!(rows.iter().all(|d| d.flag_circular_trade));
    assert!(rows.iter().all(|d| d.importer.contains("[loop-hop-")));
}

#[test]
fn zero_rates_produce_no_flags() {
    let spec = base_spec(0.0, 0.0, 0.0, 0.0);
    let rows = generate(&spec, 1_000, 17).expect("gen");
    assert!(rows.iter().all(|d| !d.any_flag()));
}
