use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use rdd_checker::validate;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(first) = args.next() else {
        return run(PathBuf::from("."));
    };

    if first == "--help" || first == "-h" {
        if args.next().is_some() {
            eprintln!("Usage: rdd-checker [PROJECT_ROOT]");
            return ExitCode::from(2);
        }
        println!("Usage: rdd-checker [PROJECT_ROOT]");
        return ExitCode::SUCCESS;
    }

    if args.next().is_some() {
        eprintln!("Usage: rdd-checker [PROJECT_ROOT]");
        return ExitCode::from(2);
    }

    run(PathBuf::from(first))
}

fn run(root: PathBuf) -> ExitCode {
    let display_root = fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
    match validate(&display_root) {
        Ok(diagnostics) if diagnostics.is_empty() => {
            println!("RDD structure is valid.");
            ExitCode::SUCCESS
        }
        Ok(diagnostics) => {
            for diagnostic in &diagnostics {
                eprintln!("{}", diagnostic.display(&display_root));
            }
            eprintln!(
                "{} structural error{} found.",
                diagnostics.len(),
                if diagnostics.len() == 1 { "" } else { "s" }
            );
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("rdd-checker: {error}");
            ExitCode::from(2)
        }
    }
}
