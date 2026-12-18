use super::Report;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs::File;
use std::io::Read;
use std::path::Path;

const MAX_DESCRIPTOR_BYTES: u64 = 128 * 1024;
const NEUTRAL_PROFILE: &str = "rune.neutral_descriptor_json";

#[derive(Serialize)]
pub(super) struct RuneCheck {
    pub(super) scope: String,
    pub(super) profile: String,
    pub(super) compatible: bool,
}

pub(super) fn check(
    report: &mut Report,
    path: &Path,
    scope: &str,
    kind: Option<&str>,
    profile: Option<&str>,
) {
    let profile = profile
        .filter(|value| !value.is_empty())
        .unwrap_or(NEUTRAL_PROFILE);
    let kind = kind
        .filter(|value| !value.is_empty())
        .unwrap_or("descriptor");
    let result = read_descriptor(path).and_then(|input| {
        let request = json!({"kind": kind, "profile": profile, "input_json": input}).to_string();
        serde_json::from_str::<Value>(&rune_adapters::replay::replay(&request))
            .map_err(|error| error.to_string())
    });
    let compatible = result.as_ref().is_ok_and(|value| value["ok"] == true);
    report.rune.push(RuneCheck {
        scope: scope.to_owned(),
        profile: profile.to_owned(),
        compatible,
    });
    match result {
        Ok(value) if compatible => {
            if let Some(fields) = value["ignored_fields"]
                .as_array()
                .filter(|fields| !fields.is_empty())
            {
                report.add(
                    "warning",
                    scope,
                    "rune-descriptor",
                    format!(
                        "RUNE ignored {} unrecognized field(s): {}",
                        fields.len(),
                        value["ignored_fields"],
                    ),
                );
            }
        }
        Ok(value) => report.add(
            "error",
            scope,
            "rune-descriptor",
            format!(
                "RUNE rejected the descriptor: {}",
                value["diagnostic"]["message"]
                    .as_str()
                    .unwrap_or("no diagnostic returned"),
            ),
        ),
        Err(error) => report.add("error", scope, "rune-descriptor", error),
    }
}

fn read_descriptor(path: &Path) -> Result<String, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_DESCRIPTOR_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| format!("Cannot read the RUNE descriptor: {error}"))?;
    if bytes.len() as u64 > MAX_DESCRIPTOR_BYTES {
        return Err("RUNE descriptor exceeds the 128 KiB input limit.".into());
    }
    String::from_utf8(bytes).map_err(|error| format!("RUNE descriptor must be UTF-8: {error}"))
}
