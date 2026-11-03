use pitfall_core::portable::{validate_files, AdmissionError, SuppliedFile};
use serde_json::Value;

#[test]
fn supplied_tree_matches_all_original_cli_json_reports_with_root_only_relocated() {
    let controls: Value = serde_json::from_str(include_str!(
        "../../../browser/doctrine-workbench/original-cli-controls.json"
    ))
    .expect("frozen original controls");
    for case in controls["cases"].as_array().expect("cases") {
        let files = case["files"]
            .as_array()
            .expect("files")
            .iter()
            .map(|file| SuppliedFile {
                path: file["path"].as_str().expect("path").to_owned(),
                bytes: file["bytes"]
                    .as_array()
                    .expect("bytes")
                    .iter()
                    .map(|byte| u8::try_from(byte.as_u64().expect("byte")).expect("byte range"))
                    .collect(),
            })
            .collect();
        let report = validate_files(files).expect("admitted original tree");
        assert_eq!(
            u8::from(report.has_errors()),
            case["json"]["exit"].as_u64().expect("exit") as u8,
            "{}",
            case["label"]
        );
        let actual = serde_json::to_string_pretty(&vec![report]).expect("serialize") + "\n";
        assert_eq!(
            actual,
            case["json"]["relocated_stdout"].as_str().expect("output"),
            "{}",
            case["label"]
        );
    }
}

fn supplied(path: &str, bytes: Vec<u8>) -> SuppliedFile {
    SuppliedFile {
        path: path.to_owned(),
        bytes,
    }
}

#[test]
fn ambiguous_or_unrepresentable_trees_are_refused_before_validation() {
    for (files, error) in [
        (
            vec![supplied("../outside.md", vec![])],
            AdmissionError::UnsupportedPath,
        ),
        (
            vec![supplied("C:/outside.md", vec![])],
            AdmissionError::UnsupportedPath,
        ),
        (
            vec![supplied("CON.md", vec![])],
            AdmissionError::UnsupportedPath,
        ),
        (
            vec![supplied("a", vec![]), supplied("a", vec![])],
            AdmissionError::DuplicatePath,
        ),
        (
            vec![supplied("a", vec![]), supplied("a/b", vec![])],
            AdmissionError::FileDirectoryConflict,
        ),
        (
            vec![supplied("docs/a.md", vec![]), supplied("DOCS/b.md", vec![])],
            AdmissionError::CaseAlias,
        ),
        (
            vec![supplied(".PITFALL/PITFALL.md", vec![])],
            AdmissionError::CaseAlias,
        ),
    ] {
        assert_eq!(validate_files(files), Err(error));
    }
}

#[test]
fn exact_resource_boundaries_do_not_become_native_success_claims() {
    let file_names = |n| {
        (0..n)
            .map(|i| supplied(&format!("file-{i}"), vec![]))
            .collect()
    };
    assert!(validate_files(file_names(128)).is_ok());
    assert_eq!(
        validate_files(file_names(129)),
        Err(AdmissionError::TooManyFiles)
    );
    let mut chunk = vec![b'x'; 16383];
    chunk.push(b'\n');
    let max = chunk.repeat(8);
    assert!(validate_files(vec![supplied("a", max.clone())]).is_ok());
    let mut too_big = max.clone();
    too_big.push(b'x');
    assert_eq!(
        validate_files(vec![supplied("a", too_big)]),
        Err(AdmissionError::FileTooLarge)
    );
    let tree: Vec<_> = (0..4)
        .map(|i| supplied(&format!("f-{i}"), max.clone()))
        .collect();
    assert!(validate_files(tree.clone()).is_ok());
    let mut extra = tree;
    extra.push(supplied("extra", vec![b'x']));
    assert_eq!(validate_files(extra), Err(AdmissionError::TreeTooLarge));
    assert!(validate_files(vec![supplied("a", vec![b'\n'; 4095])]).is_ok());
    assert_eq!(
        validate_files(vec![supplied("a", vec![b'\n'; 4096])]),
        Err(AdmissionError::TooManyLines)
    );
    let lines: Vec<_> = (0..4)
        .map(|i| supplied(&format!("l-{i}"), vec![b'\n'; 4095]))
        .collect();
    assert!(validate_files(lines.clone()).is_ok());
    let mut extra = lines;
    extra.push(supplied("extra", vec![]));
    assert_eq!(validate_files(extra), Err(AdmissionError::TooManyLines));
    assert!(validate_files(vec![supplied("a", vec![b'x'; 16384])]).is_ok());
    assert_eq!(
        validate_files(vec![supplied("a", vec![b'x'; 16385])]),
        Err(AdmissionError::LineTooLong)
    );
    let path = format!("{}/{}b", "é".repeat(64), "é".repeat(63));
    assert_eq!(path.len(), 256);
    assert!(validate_files(vec![supplied(&path, vec![])]).is_ok());
    assert_eq!(
        validate_files(vec![supplied(&(path + "x"), vec![])]),
        Err(AdmissionError::UnsupportedPath)
    );
    // is_ok above means input admission, not doctrine validity: the index is absent.
    assert!(validate_files(vec![])
        .expect("empty tree admitted")
        .has_errors());
}

#[cfg(unix)]
#[test]
fn native_backend_keeps_symlink_escape_and_canonical_alias_checks() {
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};
    let root = std::env::temp_dir().join(format!(
        "pitfall-native-links-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(root.join("repo/.pitfall")).unwrap();
    fs::write(root.join("outside.md"), "outside").unwrap();
    symlink(root.join("outside.md"), root.join("repo/escape.md")).unwrap();
    let header = "| Namespace | Type | File | Owner |\n|---|---|---|---|\n";
    fs::write(
        root.join("repo/.pitfall/PITFALL.md"),
        format!("{header}| `app` | `pitfalls` | [Escape](../escape.md) | Team |\n"),
    )
    .unwrap();
    let report = pitfall_core::validate_repository(&root.join("repo"));
    assert!(report.findings.iter().any(|f| f.code == "PITFALL005"));
    fs::write(
        root.join("repo/real.md"),
        "## APP-P-01: Visible\n\n**Decision rule:** Fail.\n\n**Test:** supplied\n",
    )
    .unwrap();
    symlink(root.join("repo/real.md"), root.join("repo/alias.md")).unwrap();
    fs::write(root.join("repo/.pitfall/PITFALL.md"),format!("{header}| `app` | `principles` | [Real](../real.md) | Team |\n| `app` | `principles` | [Alias](../alias.md) | Team |\n")).unwrap();
    let report = pitfall_core::validate_repository(&root.join("repo"));
    assert!(report.findings.iter().any(|f| f.code == "PITFALL006"));
    assert_eq!(root.parent(), Some(std::env::temp_dir().as_path()));
    fs::remove_dir_all(root).unwrap();
}
