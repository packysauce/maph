//! The `maph` binary.
//!
//! Everything lives in [`cli`]; this file is the entry point and the dispatch.

mod cli;

use cli::Cli;
use cli::Verb;
use cli::codegen::{codegen, codegen_is_current, units};
use cli::contribute::new;
use cli::gale::gale;
use cli::prove::prove;
use cli::report::{Format, flow, report};
use cli::reporting::toolbox_graph;
use cli::schema::schema;
use cli::search::search;
use cli::shapes::shapes;

use cli::portfolio::portfolio;
use cli::site::site;
use cli::verbs::*;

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
        run(cli.command.unwrap_or(Verb::All), cli.json).map_err(|why| anyhow::anyhow!("{why}"));
    if let Err(why) = outcome {
        eprintln!("\nmaph: {why:#}");
        std::process::exit(1);
    }
}

/// One verb, dispatched. Every verb still returns a `String` -- a sentence a person reads -- and `main` wraps that in
/// `anyhow` at the one place where a process has to decide an exit code.
fn run(command: Verb, json: bool) -> Result<(), String> {
    match command {
        Verb::Write => write(),
        Verb::Transcribe => transcribe_examples(),
        Verb::Breakit => breakit_only(),
        Verb::Fuzz => fuzz_phase(),
        Verb::Check => check(),
        Verb::Claims { phrase } => claims(phrase.as_deref(), json),
        Verb::Deps {
            name,
            mermaid,
            order,
            nodes,
        } => deps(name.as_deref(), mermaid, order, nodes, json),
        Verb::Graph {
            components,
            orphans,
            check,
            strict,
        } => graph(components, orphans, check, strict),
        Verb::Rules => rules(json),
        Verb::Cites { phrase } => cites(phrase.as_deref(), json),
        Verb::Codegen => codegen(),
        Verb::CodegenCheck => codegen_is_current(),
        Verb::Units => units(),
        Verb::Flow {
            goal,
            graph,
            schedule,
            html,
            html_file,
        } => flow(
            goal.as_ref(),
            graph.as_ref(),
            schedule,
            match (json, html, html_file) {
                (true, _, _) => Format::Json,
                (_, true, _) => Format::Html,
                (_, _, true) => Format::HtmlFile,
                _ => Format::Text,
            },
        ),
        Verb::Forage { name } => forage(name.as_deref()),
        Verb::Fences => fences(json),
        Verb::Schema => schema(),
        Verb::Index { term } => index(term.as_deref(), json),
        Verb::Context { name } => context(&name, json),
        Verb::New {
            shape,
            name,
            subject,
            module,
            body,
            route,
            dry_run,
        } => new(
            &shape,
            &name,
            subject.as_deref(),
            module.as_deref(),
            body.as_deref(),
            route.as_deref(),
            dry_run,
        ),
        Verb::Search { family, n, target } => search(family.as_deref(), n, target),
        Verb::Gale {
            action,
            checkpoint,
            scenario,
            class,
            ridges_dir,
            matrix,
            ray_cap,
            holo,
            leaf_k,
            out,
        } => gale(
            action.as_deref(),
            checkpoint.as_deref(),
            scenario.as_deref(),
            class,
            ridges_dir.as_deref(),
            matrix.as_deref(),
            ray_cap,
            &holo,
            leaf_k,
            out.as_deref(),
            json,
        ),
        Verb::Prove { args } => prove(&args),
        Verb::Report { check } => report(check),
        Verb::Site { check } => site(check),
        Verb::Portfolio { write, check } => portfolio(write.as_deref(), check),
        Verb::Function {
            name,
            tex,
            typst,
            mermaid,
        } => function(name.as_deref(), tex, typst, mermaid, json),
        Verb::Formula { phrase } => formula(phrase.as_deref(), json),
        Verb::Nodes { name } => nodes(name.as_deref(), json),
        Verb::Toolbox { what } => match what.as_deref() {
            Some("graph") => codegen(),
            other => toolbox_graph(other),
        },
        Verb::Shapes { shape, skeleton } => shapes(shape.as_deref(), skeleton, json),
        Verb::Conserved => conserved(),
        Verb::Ledger => ledger_only(),
        Verb::Glsl {
            write,
            check,
            node,
            report,
        } => glsl(write.as_deref(), check, node.as_deref(), report),
        Verb::Wgsl { node, report } => wgsl(node.as_deref(), report),
        Verb::Cuda {
            node,
            report,
            kernel,
            steps,
            consts,
        } => cuda(node.as_deref(), report, kernel, steps, &consts),
        Verb::Metal {
            node,
            report,
            kernel,
            steps,
            consts,
        } => metal(node.as_deref(), report, kernel, steps, &consts),
        Verb::Algebra { check } => algebra(check),
        #[cfg(feature = "registry")]
        Verb::Rewrite {
            rule,
            pass,
            check,
            report,
            explain,
            graph,
            out,
        } => rewrite(
            rule.as_deref(),
            pass.as_deref(),
            check,
            report,
            explain,
            graph.as_deref(),
            out.as_deref(),
        ),
        Verb::Bounds { name, write, check } => bounds(name.as_deref(), write, check),
        Verb::Lean => lean(),
        Verb::Verify { only } => verify(&only),
        Verb::All => {
            write()?;
            check()?;
            claims(None, false)?;
            node_suite()
        }
    }
}

/// `maph forage`: list the registered riders, or run one.
fn forage(name: Option<&str>) -> Result<(), String> {
    #[cfg(not(feature = "registry"))]
    {
        let _ = name;
        Err("forage needs the `registry` feature".to_string())
    }
    #[cfg(feature = "registry")]
    {
        match name {
            None => {
                let names = maph::structure::forage::registered_names();
                if names.is_empty() {
                    println!("no probes are linked into this binary");
                } else {
                    println!("{} probe(s):", names.len());
                    for name in names {
                        println!("  {name}");
                    }
                }
                Ok(())
            }
            Some(name) => {
                print!("{}", maph::structure::forage::run_registered(name)?);
                Ok(())
            }
        }
    }
}
