#![forbid(unsafe_code)]
use pitfall_core::portable::{validate_files, SuppliedFile};
use pitfall_core::{Severity, ValidationReport};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

pub const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_REPORT_BYTES: usize = 1024 * 1024;
pub const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    path: String,
    bytes: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    label: String,
    files: Vec<File>,
}

#[derive(Serialize)]
struct Response {
    kind: &'static str,
    label: String,
    native_exit: u8,
    errors: usize,
    warnings: usize,
    native_json_stdout: String,
    native_human_stdout: String,
    native_stderr: &'static str,
    scope: &'static str,
}

pub fn refusal(code: &str, message: &str) -> String {
    serde_json::json!({"kind":"refusal","code":code,"message":message}).to_string()
}

fn human(report: &ValidationReport) -> String {
    if report.findings.is_empty() {
        return format!("OK {}\n", report.root);
    }
    let mut output = String::new();
    for finding in &report.findings {
        let level = match finding.severity {
            Severity::Error => "ERROR",
            Severity::Warning => "WARN",
        };
        let entry = finding
            .entry_id
            .as_ref()
            .map(|id| format!(" {id}"))
            .unwrap_or_default();
        output.push_str(&format!(
            "{level} {} {}{}: {}\n",
            finding.code, finding.path, entry, finding.message
        ));
    }
    output
}

fn evaluate(request: Request) -> Result<String, (&'static str, String)> {
    if request.label.len() > 256 {
        return Err(("LabelLimit", "Label limit: 256 UTF-8 bytes".into()));
    }
    let files = request
        .files
        .into_iter()
        .map(|file| SuppliedFile {
            path: file.path,
            bytes: file.bytes,
        })
        .collect();
    let report = validate_files(files).map_err(|error| ("TreeAdmission", error.to_string()))?;
    let native_human_stdout = human(&report);
    let native_exit = u8::from(report.has_errors());
    let errors = report
        .findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count();
    let warnings = report.findings.len() - errors;
    let native_json_stdout = serde_json::to_string_pretty(&vec![report])
        .map_err(|_| ("Encoding", "Native JSON encoding failed".into()))?
        + "\n";
    if native_json_stdout.len() > MAX_REPORT_BYTES || native_human_stdout.len() > MAX_REPORT_BYTES {
        return Err((
            "ReportLimit",
            "Complete native report limit: 1 MiB; no partial output".into(),
        ));
    }
    let response = Response {
        kind: "report", label: request.label, native_exit, errors, warnings,
        native_json_stdout, native_human_stdout, native_stderr: "",
        scope: "Supplied regular-file tree only, logical root /workspace. No host symlink/alias/permission inspection, evidence verification, test execution, publication, review authority or adopter readiness. Raw and typed statuses remain owner declarations.",
    };
    let output = serde_json::to_string(&response)
        .map_err(|_| ("Encoding", "Response encoding failed".into()))?;
    if output.len() > MAX_RESPONSE_BYTES {
        return Err((
            "ResponseLimit",
            "Complete response limit: 4 MiB; no partial output".into(),
        ));
    }
    Ok(output)
}

#[wasm_bindgen]
pub fn check(request_json: &str) -> String {
    if request_json.len() > MAX_REQUEST_BYTES {
        return refusal("RequestLimit", "Request limit: 4 MiB");
    }
    match serde_json::from_str::<Request>(request_json) {
        Ok(request) => evaluate(request).unwrap_or_else(|(code, message)| refusal(code, &message)),
        Err(_) => refusal(
            "RequestShape",
            "Expected only label and files; each file has path and byte array",
        ),
    }
}
