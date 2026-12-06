//! The `carry` binary.
//!
//! Everything lives in [`carry`]; this file is the entry point and the dispatch.

mod carry;

use carry::Cli;
use carry::Verb;
use carry::codegen::{codegen, codegen_is_current, units};
use carry::probe::prove;
use carry::report::{Format, flow, report};
use carry::reporting::toolbox_graph;
use carry::shapes::shapes;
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

/// One verb, dispatched. Every verb still returns a `String` -- a sentence a person reads -- and `main` wraps that in
/// `anyhow` at the one place where a process has to decide an exit code.
fn run(command: Verb) -> Result<(), String> {
    match command {
        Verb::Write => write(),
        Verb::Transcribe => transcribe_examples(),
        Verb::Breakit => breakit_only(),
        Verb::Fuzz => fuzz_phase(),
        Verb::Check => check(),
        Verb::Claims { phrase } => claims(phrase.as_deref()),
        Verb::Deps {
            name,
            mermaid,
            order,
        } => deps(name.as_deref(), mermaid, order),
        Verb::Rules => rules(),
        Verb::Cites { phrase } => cites(phrase.as_deref()),
        Verb::Codegen => codegen(),
        Verb::CodegenCheck => codegen_is_current(),
        Verb::Units => units(),
        Verb::Flow {
            goal,
            json,
            html,
            html_file,
        } => flow(
            goal.as_ref(),
            match (json, html, html_file) {
                (true, _, _) => Format::Json,
                (_, true, _) => Format::Html,
                (_, _, true) => Format::HtmlFile,
                _ => Format::Text,
            },
        ),
        Verb::Prove { args } => prove(&args),
        Verb::Report { check } => report(check),
        Verb::Function {
            name,
            tex,
            typst,
            mermaid,
        } => function(name.as_deref(), tex, typst, mermaid),
        Verb::Nodes { name } => nodes(name.as_deref()),
        Verb::Toolbox { what } => match what.as_deref() {
            Some("graph") => codegen(),
            other => toolbox_graph(other),
        },
        Verb::Shapes {
            shape,
            skeleton,
            json,
        } => shapes(shape.as_deref(), skeleton, json),
        Verb::Ledger => ledger_only(),
        Verb::Lean => lean(),
        Verb::Verify => verify(),
        Verb::All => {
            write()?;
            check()?;
            claims(None)?;
            node_suite()
        }
    }
}
