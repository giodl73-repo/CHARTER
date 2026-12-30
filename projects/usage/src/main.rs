#[cfg(not(target_arch = "wasm32"))]
mod evidence;

use std::{env, fs, path::Path, process::ExitCode};

const USAGE: &str = "Usage:
  charter-usage STUDY.json
  charter-usage freeze TEMPLATE.json
  charter-usage extend PLAN.json RETEST_TEMPLATE.json
  charter-usage seal STUDY.json PLAN.json --baseline ARTIFACT [--retest ARTIFACT] ...
  charter-usage verify STUDY.json PLAN.json RECEIPT.json";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let result = match args.as_slice() {
        [path] if path != "--help" && path != "-h" => check(Path::new(path)),
        #[cfg(not(target_arch = "wasm32"))]
        [command, path] if command == "freeze" => evidence::freeze(Path::new(path)),
        #[cfg(not(target_arch = "wasm32"))]
        [command, plan, template] if command == "extend" => {
            evidence::extend(Path::new(plan), Path::new(template))
        }
        #[cfg(not(target_arch = "wasm32"))]
        [command, study, plan, options @ ..] if command == "seal" => {
            evidence::seal(Path::new(study), Path::new(plan), options)
        }
        #[cfg(not(target_arch = "wasm32"))]
        [command, study, plan, receipt] if command == "verify" => {
            evidence::verify(Path::new(study), Path::new(plan), Path::new(receipt))
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result
        .and_then(|report| serde_json::to_string_pretty(&report).map_err(|error| error.to_string()))
    {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn check(path: &Path) -> Result<serde_json::Value, String> {
    let input = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let report = charter_usage::check(&input)?;
    serde_json::to_value(report).map_err(|error| error.to_string())
}
