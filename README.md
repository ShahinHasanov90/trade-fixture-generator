# trade-fixture-generator

A synthetic trade data generator for load-testing risk engines, fraud
detection models, and ETL pipelines. Emits millions of realistic customs
declarations with tunable fraud injection knobs and reproducible seeds.

## Why

Real customs data is scarce, regulated, and rarely shareable. Teams building
risk engines, anomaly scorers, and ETL pipelines need large volumes of data
with known-bad examples planted at known rates. `trade-fixture-generator`
produces declarations that look plausible at the field level and carry ground
truth labels for every injected anomaly.

## Features

- `DeclarationSpec` config in TOML with per-field distribution controls.
- Pluggable `DeclarationGenerator` trait for each field (HS code, value,
  origin, importer, port, date).
- `FraudProfile` with four independent knobs:
  - undervaluation (declared value below market band),
  - misclassification (HS code drift to lower-duty chapter),
  - sanctions-list near-hit (importer name within edit distance of a watchlist
    entry),
  - circular trade loops (same goods re-imported through a chain of shells).
- Deterministic output: every run with the same seed produces byte-identical
  files.
- Parallel batch generation with `rayon`.
- Output formats: JSON Lines, CSV, and Parquet (via `arrow`/`parquet`, behind
  the `parquet` feature flag).

## Install

Binary:

```
cargo install --path . --features parquet
```

Library:

```toml
[dependencies]
trade-fixture-generator = { path = "../trade-fixture-generator", features = ["parquet"] }
```

## CLI

```
trade-fixtures generate \
    --count 1_000_000 \
    --spec examples/spec.toml \
    --out ./fixtures.parquet \
    --seed 42
```

Flags:

| flag | meaning |
| --- | --- |
| `--count` | Number of declarations to emit. |
| `--spec` | Path to a TOML `DeclarationSpec`. |
| `--out` | Output path. Format is inferred from extension (`.jsonl`, `.csv`, `.parquet`). |
| `--seed` | 64-bit seed for `rand_chacha::ChaCha20Rng`. |
| `--threads` | Optional rayon thread cap. |

## Library

```rust
use trade_fixture_generator::{DeclarationSpec, pipeline::generate};

let spec = DeclarationSpec::from_path("examples/spec.toml")?;
let rows = generate(&spec, 10_000, 42)?;
```

## Spec format

See `examples/spec.toml` for a commented reference spec.

## Fraud injection semantics

Each fraud knob is an independent Bernoulli trial per row. A declaration may
carry zero, one, or several anomaly labels. Ground-truth flags are written as
boolean columns alongside the declaration fields so downstream scorers can
compute precision and recall without leakage.

## Benchmarks

```
cargo bench
```

Criterion (`benches/generator_bench.rs`) measures `pipeline::generate` for
1K, 10K and 100K rows. `generate` runs on rayon's default thread pool (all
cores), so these are multi-threaded numbers; there is no single-threaded
benchmark yet.

Results not yet reproduced. Numbers will be published here once measured,
together with the hardware (CPU model, cores), Rust version, build profile,
input size and number of runs.

## Testing

```
cargo test
```

Tests cover spec parsing, per-generator determinism, fraud-injection rates
within tolerance, and round-trip serialization.

## License

MIT.
