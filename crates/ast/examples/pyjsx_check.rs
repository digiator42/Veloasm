//! Validate a View emitted by `integrations/pyjsx` and render it once.
//!
//! Run with:
//!
//! ```sh
//! cargo run -p velo_ast --features serde --example pyjsx_check -- path/to/app.view.json
//! cargo run -p velo_ast --features serde --example pyjsx_check -- path/to/app.view.json --html
//! ```

use std::env;
use std::fs;
use std::process::ExitCode;

use velo_ast::{html, View};

fn usage() -> ExitCode {
    eprintln!("usage: pyjsx_check <view.json> [--html]");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut path = None;
    let mut html_only = false;

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--html" => html_only = true,
            "-h" | "--help" => {
                println!("usage: pyjsx_check <view.json> [--html]");
                return ExitCode::SUCCESS;
            }
            other if path.is_none() => path = Some(other.to_owned()),
            other => {
                eprintln!("unknown argument: {other}");
                return usage();
            }
        }
    }

    let Some(path) = path else {
        return usage();
    };

    let json = match fs::read_to_string(&path) {
        Ok(json) => json,
        Err(error) => {
            eprintln!("cannot read {path}: {error}");
            return ExitCode::FAILURE;
        }
    };

    let view = match View::from_json(&json) {
        Ok(view) => view,
        Err(error) => {
            eprintln!("invalid View JSON: {error:?}");
            return ExitCode::FAILURE;
        }
    };

    let reads = view.undeclared_reads();
    let handlers = view.undeclared_handlers();
    if !reads.is_empty() || !handlers.is_empty() {
        eprintln!("undeclared signal reads: {reads:?}");
        eprintln!("undeclared handler calls: {handlers:?}");
        return ExitCode::FAILURE;
    }

    if !view.is_portable() {
        eprintln!("view is not portable:");
        for error in view.portability_errors() {
            eprintln!("  {error}");
        }
        return ExitCode::FAILURE;
    }

    if html_only {
        println!("{}", html::render(&view));
        return ExitCode::SUCCESS;
    }

    println!(
        "view {} v{}: {} signals, {} handlers, {} payload keys",
        view.name,
        view.version,
        view.signals.len(),
        view.handlers.len(),
        view.payload.len()
    );
    println!("--- html ---");
    println!("{}", html::render(&view));
    ExitCode::SUCCESS
}
