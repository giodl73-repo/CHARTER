use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path, process::Command};

#[derive(Deserialize)]
#[serde(untagged)]
enum Expectation {
    Report { expect: BTreeMap<String, Value> },
    Error { error: String },
}

#[derive(Deserialize)]
struct Case {
    study: String,
    #[serde(flatten)]
    expectation: Expectation,
}

#[test]
fn fixture_corpus_matches_cli_contract() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let cases: Vec<Case> =
        serde_json::from_slice(&fs::read(fixtures.join("cases.json")).unwrap()).unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let run = Command::new(env!("CARGO_BIN_EXE_charter-usage"))
            .arg(fixtures.join(&case.study))
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&run.stderr);
        match case.expectation {
            Expectation::Report { expect } => {
                assert!(run.status.success(), "{}: {stderr}", case.study);
                let report: Value = serde_json::from_slice(&run.stdout).unwrap();
                for (pointer, expected) in expect {
                    let actual = report.pointer(&pointer);
                    let matches = match (actual.and_then(Value::as_f64), expected.as_f64()) {
                        (Some(a), Some(b)) => a == b,
                        _ => actual == Some(&expected),
                    };
                    assert!(
                        matches,
                        "{} {pointer}: expected {expected}, got {actual:?}",
                        case.study
                    );
                }
            }
            Expectation::Error { error } => {
                assert!(
                    !run.status.success(),
                    "{} accepted an invalid fixture",
                    case.study
                );
                assert!(stderr.contains(&error), "{}: {stderr}", case.study);
            }
        }
    }
}
