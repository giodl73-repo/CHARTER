use charter_search::{check, Plan, Report, Results};
use serde::de::DeserializeOwned;
use std::{env, fs, path::Path, process::ExitCode};

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let json = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    serde_json::from_slice(json).map_err(|error| format!("{}: {error}", path.display()))
}

fn run() -> Result<Report, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [plan, results] = args.as_slice() else {
        return Err("Usage: charter-search PLAN.json RESULTS.json".into());
    };
    let plan = read::<Plan>(Path::new(plan))?;
    let results = read::<Results>(Path::new(results))?;
    check(&plan, &results)
}

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&report).expect("Search report serializes")
            );
            ExitCode::from(u8::from(!report.passed))
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
