use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use trade_fixture_generator::pipeline::generate;
use trade_fixture_generator::spec::DeclarationSpec;
use trade_fixture_generator::writer::write_to_path;

#[derive(Parser, Debug)]
#[command(name = "trade-fixtures", version, about = "Synthetic customs declaration generator")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    Generate {
        #[arg(long)]
        count: usize,
        #[arg(long)]
        spec: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long)]
        threads: Option<usize>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Generate {
            count,
            spec,
            out,
            seed,
            threads,
        } => run_generate(count, spec, out, seed, threads),
    }
}

fn run_generate(
    count: usize,
    spec_path: PathBuf,
    out: PathBuf,
    seed: u64,
    threads: Option<usize>,
) -> Result<()> {
    if let Some(n) = threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build_global()
            .ok();
    }

    let spec =
        DeclarationSpec::from_path(&spec_path).with_context(|| format!("loading {:?}", spec_path))?;
    let rows = generate(&spec, count, seed).context("generating rows")?;
    write_to_path(&rows, &out).with_context(|| format!("writing to {:?}", out))?;

    eprintln!("wrote {} rows to {:?}", rows.len(), out);
    Ok(())
}
