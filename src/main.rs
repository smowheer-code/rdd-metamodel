use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rdd_checker::{overview, validate};

const USAGE: &str = "Usage: rdd-checker [--status] [PROJECT_ROOT]";
const HELP: &str = "
Checks the RDD artifacts of a project.

  --status  List what needs a person: artifacts awaiting approval, open
            questions, and unverified criteria";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (show_status, paths) = match args.first() {
        Some(first) if first == "--help" || first == "-h" => {
            if args.len() > 1 {
                return usage_error();
            }
            println!("{USAGE}\n{HELP}");
            return ExitCode::SUCCESS;
        }
        Some(first) if first == "--status" => (true, &args[1..]),
        _ => (false, &args[..]),
    };
    let root = match paths {
        [] => PathBuf::from("."),
        [path] if !path.to_string_lossy().starts_with("--") => PathBuf::from(path),
        _ => return usage_error(),
    };
    if show_status {
        status(&root)
    } else {
        run(root)
    }
}

fn usage_error() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn status(root: &Path) -> ExitCode {
    match overview(root) {
        Ok(overview) => {
            print!("{overview}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("rdd-checker: {error}");
            ExitCode::from(2)
        }
    }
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
