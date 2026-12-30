use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("charter-usage-{}-{stamp}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, data: impl AsRef<[u8]>) {
        fs::write(self.0.join(path), data).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_charter-usage"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn success(&self, args: &[&str]) -> Vec<u8> {
        let result = self.run(args);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        result.stdout
    }

    fn failure(&self, args: &[&str], message: &str) {
        let result = self.run(args);
        assert!(!result.status.success());
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stderr.contains(message), "{stderr}");
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn verifies_frozen_assignments_revisions_and_retained_files() {
    let ws = Workspace::new();
    let study = include_str!("../examples/study.json");
    let mut template: Value = serde_json::from_str(study).unwrap();
    template["baseline"]["rows"] = serde_json::json!([]);
    template["retest"]["rows"] = serde_json::json!([]);
    ws.write("template.json", template.to_string());
    let mut baseline_template = template.clone();
    baseline_template["retest"] = Value::Null;
    ws.write("baseline-template.json", baseline_template.to_string());
    ws.write(
        "baseline-plan.json",
        ws.success(&["freeze", "baseline-template.json"]),
    );
    ws.write(
        "plan.json",
        ws.success(&["extend", "baseline-plan.json", "template.json"]),
    );
    ws.failure(
        &["extend", "plan.json", "template.json"],
        "start without a planned retest",
    );
    ws.write("study.json", study);
    ws.write("before.txt", "baseline observation");
    ws.write("after.txt", "retest observation");
    let seal = [
        "seal",
        "study.json",
        "plan.json",
        "--baseline",
        "before.txt",
        "--retest",
        "after.txt",
    ];
    let verify = ["verify", "study.json", "plan.json", "receipt.json"];
    ws.write("receipt.json", ws.success(&seal));
    let report: Value = serde_json::from_slice(&ws.success(&verify)).unwrap();
    assert_eq!(report["verification"]["baseline_artifacts_verified"], 1);
    assert_eq!(report["verification"]["retest_artifacts_verified"], 1);
    assert_eq!(report["verification"]["execution"], "runner_attested");
    assert_eq!(report["report"]["recovered"][0], "mobile-1");

    ws.write(
        "study.json",
        study.replace("fixture-after", "wrong revision"),
    );
    ws.failure(&verify, "differs from the frozen plan");
    ws.write(
        "study.json",
        study.replace("390px, entry from home", "desktop"),
    );
    ws.failure(&seal, "differs from the frozen plan");
    let mut missing: Value = serde_json::from_str(study).unwrap();
    missing["retest"]["rows"] = serde_json::json!([]);
    ws.write("study.json", missing.to_string());
    ws.failure(&seal, "missing assignments");
    ws.write(
        "study.json",
        study.replace("\"rating\": 9", "\"rating\": 8"),
    );
    ws.failure(&verify, "checksum differs from receipt");
    ws.write("study.json", study);

    ws.write("after.txt", "changed observation");
    ws.failure(&verify, "artifact checksum mismatch");
    fs::remove_file(ws.0.join("after.txt")).unwrap();
    ws.failure(&verify, "after.txt");
    ws.failure(&seal[..5], "artifacts for exactly the runs present");
    ws.failure(
        &[
            "seal",
            "study.json",
            "plan.json",
            "--baseline",
            "../outside.txt",
        ],
        "relative artifact path",
    );
}
