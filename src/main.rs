mod diff;
mod extract;
mod git;
mod report;
mod resolve;
mod surfaces;
use clap::{Parser, ValueEnum};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Parser)]
#[command(version, about = "Find reads lost between two Git commits")]
struct Args {
    #[arg(long, env = "CHAINGUARD_BASE_REVISION")]
    base: Option<String>,
    #[arg(long, default_value = "HEAD")]
    head: String,
    #[arg(long, value_enum, default_value = "text")]
    format: Format,
}
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Sandbox,
    Json,
}
type Files = BTreeMap<String, String>;
#[derive(Serialize, Clone, Ord, PartialOrd, PartialEq, Eq)]
struct Record {
    surface: String,
    name: String,
    operation: String,
    file: String,
    line: usize,
    confidence: String,
    ttl: bool,
}
#[derive(Default)]
struct Snapshot {
    records: Vec<Record>,
    warnings: Vec<String>,
}
fn run(args: Args) -> Result<u8, String> {
    let base = args
        .base
        .ok_or("Provide --base <commit> or set CHAINGUARD_BASE_REVISION")?;
    let before = git::load(&base)?;
    let after = git::load(&args.head)?;
    let report = diff::compare(
        extract::scan(&before),
        extract::scan(&after),
        after.get(".leftonreadignore"),
    )?;
    let format = match args.format {
        Format::Text if std::env::var_os("CHAINGUARD_BASE_REVISION").is_some() => Format::Sandbox,
        other => other,
    };
    report::print(&report, format);
    Ok(if report.blocking() { 1 } else { 0 })
}
fn main() -> std::process::ExitCode {
    match run(Args::parse()) {
        Ok(n) => n.into(),
        Err(e) => {
            eprintln!("Left on Read • {}", report::safe(&e));
            2.into()
        }
    }
}
