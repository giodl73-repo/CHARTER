use super::{pending, Report};
use scenarium::{compare_runs, ComparisonReport, RunRecord, RunStatus};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

const MAX_RUN_BYTES: u64 = 1024 * 1024;

#[derive(Serialize)]
pub(super) struct ScenarioCheck {
    pub(super) scope: String,
    pub(super) outcome: &'static str,
    pub(super) baseline_status: RunStatus,
    pub(super) candidate_status: RunStatus,
    pub(super) comparison: ComparisonReport,
}

pub(super) fn check(
    report: &mut Report,
    root: &Path,
    record: &Path,
    scope: &str,
    fields: &BTreeMap<&str, &str>,
) {
    if !fields.keys().any(|key| key.starts_with("SCENARIUM ")) {
        return;
    }
    let directory = record.parent().expect("acceptance record has a parent");
    let baseline = load_run(report, root, directory, scope, fields, "baseline");
    let candidate = load_run(report, root, directory, scope, fields, "candidate");
    let (Some(baseline), Some(candidate)) = (baseline, candidate) else {
        return;
    };

    let comparison = match compare_runs(&baseline, &candidate) {
        Ok(comparison) => comparison,
        Err(error) => {
            report.add(
                "error",
                scope,
                "scenarium",
                format!("Cannot compare SCENARIUM runs: {error}"),
            );
            return;
        }
    };
    let outcome = comparison.status().as_str();
    for (side, status) in [
        ("baseline", baseline.status()),
        ("candidate", candidate.status()),
    ] {
        match status {
            RunStatus::Pass => {}
            RunStatus::Review => report.add("warning", scope, "scenarium",
                format!("SCENARIUM {side} has review findings. Inspect them alongside the {outcome} metric outcome.")),
            RunStatus::Error => report.add("error", scope, "scenarium",
                format!("SCENARIUM {side} has error findings. The metric outcome is {outcome}.")),
        }
    }
    if let Some(expected) = fields
        .get("SCENARIUM expected outcome")
        .copied()
        .filter(|value| !pending(value))
    {
        if expected != outcome {
            report.add(
                "error",
                scope,
                "scenarium",
                format!("Expected the SCENARIUM outcome {expected}, observed {outcome}."),
            );
        }
    }
    report.scenarium.push(ScenarioCheck {
        scope: scope.to_owned(),
        outcome,
        baseline_status: baseline.status(),
        candidate_status: candidate.status(),
        comparison,
    });
}

fn load_run(
    report: &mut Report,
    root: &Path,
    directory: &Path,
    scope: &str,
    fields: &BTreeMap<&str, &str>,
    side: &str,
) -> Option<RunRecord> {
    let key = format!("SCENARIUM {side}");
    let Some(relative) = fields
        .get(key.as_str())
        .copied()
        .filter(|value| !pending(value))
    else {
        report.add(
            "missing",
            scope,
            "scenarium",
            format!("Record {key} as a local run JSON path."),
        );
        return None;
    };
    let path = report.path(root, directory, relative, scope)?;
    match decode_run(&path) {
        Ok(run) => Some(run),
        Err(error) => {
            report.add(
                "error",
                scope,
                "scenarium",
                format!("SCENARIUM {side}: {error}"),
            );
            None
        }
    }
}

fn decode_run(path: &Path) -> Result<RunRecord, Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_RUN_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_RUN_BYTES {
        return Err("run exceeds the 1 MiB input limit".into());
    }
    Ok(RunRecord::from_json(std::str::from_utf8(&bytes)?)?)
}
