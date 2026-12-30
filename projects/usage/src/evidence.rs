use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs::{self, File},
    io,
    path::{Component, Path},
};

const RECEIPT_SCHEMA: &str = "charter.usage.receipt.v1";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema: String,
    study_sha256: String,
    plan_sha256: String,
    baseline: Vec<Artifact>,
    retest: Vec<Artifact>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Artifact {
    path: String,
    sha256: String,
}

struct Inputs {
    root: std::path::PathBuf,
    study_sha256: String,
    plan_sha256: String,
    report: charter_usage::Report,
}

pub fn freeze(path: &Path) -> Result<Value, String> {
    let input = fs::read_to_string(path).map_err(|error| file_error(path, error))?;
    charter_usage::frozen_plan(&input)
}

pub fn extend(plan: &Path, template: &Path) -> Result<Value, String> {
    let original = read_plan(plan)?;
    let mut candidate = freeze(template)?;
    let revision = candidate["retest_revision"]
        .as_str()
        .ok_or("the template needs a planned retest revision")?
        .to_owned();
    candidate["retest_revision"] = Value::Null;
    if candidate != original {
        return Err("the template must preserve the frozen baseline plan and start without a planned retest".into());
    }
    candidate["retest_revision"] = Value::String(revision);
    Ok(candidate)
}

pub fn seal(study: &Path, plan: &Path, options: &[OsString]) -> Result<Value, String> {
    let inputs = read_inputs(study, plan)?;
    let (pairs, remainder) = options.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err("every artifact flag needs a relative path".into());
    }
    let mut receipt = Receipt {
        schema: RECEIPT_SCHEMA.into(),
        study_sha256: inputs.study_sha256,
        plan_sha256: inputs.plan_sha256,
        baseline: Vec::new(),
        retest: Vec::new(),
    };
    for [flag, path] in pairs {
        let artifacts = match flag.to_str() {
            Some("--baseline") => &mut receipt.baseline,
            Some("--retest") => &mut receipt.retest,
            _ => return Err("expected --baseline or --retest artifact flag".into()),
        };
        let path = path.to_str().ok_or("artifact paths must be UTF-8")?;
        artifacts.push(Artifact {
            path: path.into(),
            sha256: artifact_hash(&inputs.root, path)?,
        });
    }
    validate_coverage(&receipt, inputs.report.retest.is_some())?;
    serde_json::to_value(receipt).map_err(|error| error.to_string())
}

pub fn verify(study: &Path, plan: &Path, receipt_path: &Path) -> Result<Value, String> {
    let inputs = read_inputs(study, plan)?;
    let bytes = fs::read(receipt_path).map_err(|error| file_error(receipt_path, error))?;
    let receipt: Receipt = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if receipt.schema != RECEIPT_SCHEMA {
        return Err(format!("expected {RECEIPT_SCHEMA}"));
    }
    if receipt.study_sha256 != inputs.study_sha256 || receipt.plan_sha256 != inputs.plan_sha256 {
        return Err("study or frozen plan checksum differs from receipt".into());
    }
    validate_coverage(&receipt, inputs.report.retest.is_some())?;
    for artifact in receipt.baseline.iter().chain(&receipt.retest) {
        if artifact.sha256 != artifact_hash(&inputs.root, &artifact.path)? {
            return Err(format!("artifact checksum mismatch: {}", artifact.path));
        }
    }
    Ok(json!({
        "verification": {
            "plan_matched": true,
            "study_and_plan_checksums_matched": true,
            "baseline_artifacts_verified": receipt.baseline.len(),
            "retest_artifacts_verified": receipt.retest.len(),
            "execution": "runner_attested",
        },
        "report": inputs.report,
    }))
}

fn read_inputs(study: &Path, plan: &Path) -> Result<Inputs, String> {
    let json = fs::read_to_string(study).map_err(|error| file_error(study, error))?;
    let plan_bytes = fs::read(plan).map_err(|error| file_error(plan, error))?;
    let expected: Value = serde_json::from_slice(&plan_bytes).map_err(|error| error.to_string())?;
    if charter_usage::frozen_plan(&json)? != expected {
        return Err("study differs from the frozen plan or expected revisions".into());
    }
    let root = study
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    Ok(Inputs {
        root: root
            .canonicalize()
            .map_err(|error| file_error(root, error))?,
        study_sha256: format!("{:x}", Sha256::digest(json.as_bytes())),
        plan_sha256: format!("{:x}", Sha256::digest(&plan_bytes)),
        report: charter_usage::check(&json)?,
    })
}

fn validate_coverage(receipt: &Receipt, paired: bool) -> Result<(), String> {
    if receipt.baseline.is_empty() || paired == receipt.retest.is_empty() {
        return Err("receipt needs artifacts for exactly the runs present in the study".into());
    }
    for artifacts in [&receipt.baseline, &receipt.retest] {
        let mut paths = BTreeSet::new();
        for artifact in artifacts {
            if !paths.insert(&artifact.path) {
                return Err(format!("duplicate artifact path: {}", artifact.path));
            }
        }
    }
    Ok(())
}

fn artifact_hash(root: &Path, relative: &str) -> Result<String, String> {
    let path = Path::new(relative);
    if relative.contains(['\\', ':'])
        || relative
            .split('/')
            .any(|part| matches!(part, "" | "." | ".."))
        || path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!(
            "use a relative artifact path inside the study folder: {relative}"
        ));
    }
    let source = root.join(path);
    let resolved = source
        .canonicalize()
        .map_err(|error| file_error(&source, error))?;
    if !resolved.starts_with(root) || !resolved.is_file() {
        return Err(format!(
            "artifact must be a file inside the study folder: {relative}"
        ));
    }
    let mut source_file = File::open(&resolved).map_err(|error| file_error(&resolved, error))?;
    let mut hasher = Sha256::new();
    io::copy(&mut source_file, &mut hasher).map_err(|error| file_error(&resolved, error))?;
    Ok(format!("{:x}", hasher.finalize()))
}

fn read_plan(path: &Path) -> Result<Value, String> {
    let bytes = fs::read(path).map_err(|error| file_error(path, error))?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

fn file_error(path: &Path, error: io::Error) -> String {
    format!("{}: {error}", path.display())
}
