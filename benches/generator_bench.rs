use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};

use trade_fixture_generator::pipeline::generate;
use trade_fixture_generator::spec::DeclarationSpec;

const SPEC: &str = r#"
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
undervaluation_rate = 0.05
misclassification_rate = 0.02
sanctions_near_hit_rate = 0.01
circular_trade_rate = 0.01
"#;

fn bench_generate(c: &mut Criterion) {
    let spec = DeclarationSpec::from_str(SPEC).expect("spec");
    let mut group = c.benchmark_group("generate");
    for size in [1_000usize, 10_000, 100_000] {
        group.throughput(Throughput::Elements(size as u64));
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, &n| {
            b.iter(|| generate(&spec, n, 42).expect("gen"));
        });
    }
    group.finish();
}

criterion_group!(benches, bench_generate);
criterion_main!(benches);
