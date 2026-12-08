use pitfall_core::{validate_repository, Severity, ValidationReport};
use std::env;
use std::path::PathBuf;

#[derive(Clone, Copy)]
enum Format {
    Human,
    Json,
}

fn main() {
    match parse_args(env::args().skip(1)) {
        Ok((paths, format)) => {
            let reports: Vec<_> = paths.iter().map(|path| validate_repository(path)).collect();
            render(&reports, format);
            if reports.iter().any(ValidationReport::has_errors) {
                std::process::exit(1);
            }
        }
        Err(message) => {
            eprintln!("error: {message}");
            print_usage();
            std::process::exit(2);
        }
    }
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<(Vec<PathBuf>, Format), String> {
    let mut paths = Vec::new();
    let mut format = Format::Human;
    let mut args = args.peekable();
    if args.peek().is_some_and(|arg| arg == "validate") {
        args.next();
    }
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" | "help" => {
                print_usage();
                std::process::exit(0);
            }
            "--format" => {
                format = match args.next().as_deref() {
                    Some("human") => Format::Human,
                    Some("json") => Format::Json,
                    Some(value) => return Err(format!("unsupported format '{value}'")),
                    None => return Err("--format requires human or json".to_owned()),
                };
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option '{value}'"));
            }
            value => paths.push(PathBuf::from(value)),
        }
    }
    if paths.is_empty() {
        paths.push(PathBuf::from("."));
    }
    Ok((paths, format))
}

fn render(reports: &[ValidationReport], format: Format) {
    match format {
        Format::Json => println!(
            "{}",
            serde_json::to_string_pretty(reports).expect("reports serialize")
        ),
        Format::Human => {
            for report in reports {
                if report.findings.is_empty() {
                    println!("OK {}", report.root);
                    continue;
                }
                for finding in &report.findings {
                    let level = match finding.severity {
                        Severity::Error => "ERROR",
                        Severity::Warning => "WARN",
                    };
                    let entry = finding
                        .entry_id
                        .as_deref()
                        .map(|id| format!(" {id}"))
                        .unwrap_or_default();
                    println!(
                        "{level} {} {}{}: {}",
                        finding.code, finding.path, entry, finding.message
                    );
                }
            }
        }
    }
}

fn print_usage() {
    println!(
        "Usage: pitfall [validate] [repo ...] [--format human|json]\n\
         Validate repository-local PITFALL doctrine without network access."
    );
}
