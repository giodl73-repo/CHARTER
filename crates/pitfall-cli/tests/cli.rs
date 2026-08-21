use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn valid() -> Self {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("pitfall-cli-{suffix}"));
        fs::create_dir_all(root.join(".pitfall")).expect("create index directory");
        fs::write(
            root.join(".pitfall").join("PITFALL.md"),
            "# Index\n\n| Namespace | Type | File | Owner |\n|---|---|---|---|\n| `app` | `principles` | [Principles](../PRINCIPLES.md) | Team |\n",
        )
        .expect("write index");
        fs::write(
            root.join("PRINCIPLES.md"),
            "# Principles\n\n## APP-P-01: Fail visibly\n\n**Decision rule:** Return an error.\n\n**Test:** tests/errors.rs\n\n**Status:** ACTIVE\n",
        )
        .expect("write doctrine");
        Self { root }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove fixture");
    }
}

fn run_json(root: &PathBuf) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_pitfall"))
        .arg(root)
        .args(["--format", "json"])
        .output()
        .expect("run pitfall")
}

#[test]
fn json_output_is_deterministic_and_valid() {
    let fixture = Fixture::valid();
    let first = run_json(&fixture.root);
    let second = run_json(&fixture.root);
    assert!(first.status.success());
    assert_eq!(first.stdout, second.stdout);
    let reports: Value = serde_json::from_slice(&first.stdout).expect("valid JSON");
    assert_eq!(reports[0]["entries"][0]["id"], "APP-P-01");
    assert_eq!(reports[0]["findings"], serde_json::json!([]));
}

#[test]
fn errors_produce_nonzero_exit_and_structured_findings() {
    let fixture = Fixture::valid();
    fs::remove_file(fixture.root.join("PRINCIPLES.md")).expect("remove doctrine");
    let output = run_json(&fixture.root);
    assert_eq!(output.status.code(), Some(1));
    let reports: Value = serde_json::from_slice(&output.stdout).expect("valid JSON");
    assert_eq!(reports[0]["findings"][0]["code"], "PITFALL007");
    assert_eq!(reports[0]["findings"][0]["severity"], "error");
}
