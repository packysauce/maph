//! The `carry` binary.
//!
//! Everything lives in [`carry`]; this file is the entry point and the dispatch.

mod carry;

use carry::Cli;
use carry::Verb;
use carry::codegen::{codegen, codegen_is_current, units};
use carry::probe::prove;
use carry::report::{flow, report};
use carry::reporting::toolbox_graph;
use carry::verbs::*;

fn main() {
    use clap::Parser;

    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(if cli.verbose > 0 {
            tracing::Level::DEBUG
        } else {
            tracing::Level::WARN
        })
        .without_time()
        .init();

    let outcome: Result<(), anyhow::Error> =
        run(cli.command.unwrap_or(Verb::All)).map_err(|why| anyhow::anyhow!("{why}"));
    if let Err(why) = outcome {
        eprintln!("\ncarry: {why:#}");
        std::process::exit(1);
    }
}

/// A verb's result, unchanged: the arms all return the same `Result<(), String>` the verbs do.
fn ok(result: Result<(), String>) -> Result<(), String> {
    result
}

/// One verb, dispatched. Every verb still returns a `String` -- a sentence a person reads -- and `main` wraps that in
/// `anyhow` at the one place where a process has to decide an exit code.
fn run(command: Verb) -> Result<(), String> {
    match command {
        Verb::Write => ok(write()),
        Verb::Transcribe => ok(transcribe_examples()),
        Verb::Breakit => ok(breakit_only()),
        Verb::Fuzz => ok(fuzz_phase()),
        Verb::Check => ok(check()),
        Verb::Claims { phrase } => ok(claims(phrase.as_deref())),
        Verb::Cites { phrase } => ok(cites(phrase.as_deref())),
        Verb::Codegen => ok(codegen()),
        Verb::CodegenCheck => ok(codegen_is_current()),
        Verb::Units => ok(units()),
        Verb::Flow { goal } => ok(flow(goal.as_ref())),
        Verb::Prove { args } => ok(prove(&args)),
        Verb::Report { check } => ok(report(check)),
        Verb::Nodes { name } => ok(nodes(name.as_deref())),
        Verb::Toolbox { what } => match what.as_deref() {
            Some("graph") => ok(codegen()),
            other => ok(toolbox_graph(other)),
        },
        Verb::Ledger => ok(ledger_only()),
        Verb::Lean => ok(lean()),
        Verb::Verify => ok(verify()),
        Verb::All => {
            write()?;
            check()?;
            claims(None)?;
            node_suite()
        }
    }
}
