use super::{pending, Report};
use serde::Serialize;
use std::fs;
use std::path::Path;

const STATES: [(&str, &[&str]); 3] = [
    (
        "agreement",
        &["proposed", "confirmed", "superseded", "withdrawn"],
    ),
    (
        "delivery",
        &["not-started", "in-progress", "reported-complete", "blocked"],
    ),
    ("owner acceptance", &["pending", "accepted", "declined"]),
];

#[derive(Serialize)]
pub(super) struct PactCheck {
    pub(super) scope: String,
    pub(super) agreements: usize,
    pub(super) pending_acceptance: usize,
}

pub(super) fn check(report: &mut Report, root: &Path, scope: &str) {
    if !root.join(".pact").exists() {
        return;
    }
    let Some(charter) = report.path(root, root, ".pact/CHARTER.md", scope) else {
        return;
    };
    if !charter.is_file() {
        report.add(
            "error",
            scope,
            "pact",
            "Add .pact/CHARTER.md or a pointer to the authoritative charter.",
        );
    }
    let mut summary = PactCheck {
        scope: scope.to_owned(),
        agreements: 0,
        pending_acceptance: 0,
    };
    let Some(work) = report.path(root, root, ".pact/work", scope) else {
        return;
    };
    let entries = match fs::read_dir(&work) {
        Ok(entries) => entries.collect::<Result<Vec<_>, _>>(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    };
    let entries = match entries {
        Ok(mut entries) => {
            entries.sort_by_key(|entry| entry.file_name());
            entries
        }
        Err(error) => {
            report.add(
                "error",
                scope,
                "pact",
                format!("Cannot read .pact/work: {error}"),
            );
            return;
        }
    };

    for entry in entries {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let Some(path) = report.path(root, root, &relative.to_string_lossy(), scope) else {
            continue;
        };
        if !path.is_file() {
            continue;
        }
        let Some(text) = report.read(&path, scope) else {
            continue;
        };
        summary.agreements += 1;
        let normalized = text.to_ascii_lowercase().replace("**", "");
        for (label, choices) in STATES {
            match state(&normalized, label) {
                Some(value) if choices.contains(&value) => {
                    if label == "owner acceptance" && value == "pending" {
                        summary.pending_acceptance += 1;
                    }
                }
                _ => report.add(
                    "warning",
                    scope,
                    "pact",
                    format!(
                        "{}: record {label} separately, using {}.",
                        relative.display(),
                        choices.join(", ")
                    ),
                ),
            }
        }
        if incomplete_promises(&text) {
            report.add("warning", scope, "pact", format!(
                "{}: fill in the observable promise, method or evidence, and result. Mark unavailable evidence explicitly.",
                relative.display()
            ));
        }
    }
    report.pact.push(summary);
}

fn state<'a>(text: &'a str, label: &str) -> Option<&'a str> {
    let prefix = format!("{label}:");
    text.lines()
        .flat_map(|line| line.split(['.', ';']))
        .find_map(|part| {
            part.trim()
                .trim_start_matches("- ")
                .strip_prefix(&prefix)
                .and_then(|value| value.split_whitespace().next())
        })
}

fn incomplete_promises(text: &str) -> bool {
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let mut cells = line.trim().trim_matches('|').split('|').map(str::trim);
        if !line.trim_start().starts_with('|')
            || !matches!(cells.next(), Some("Promise" | "Promise ID"))
        {
            continue;
        }
        let columns = 1 + cells.count();
        lines.next(); // Markdown table separator.
        let mut any = false;
        for row in lines
            .by_ref()
            .take_while(|row| row.trim_start().starts_with('|'))
        {
            any = true;
            let cells: Vec<_> = row.trim().trim_matches('|').split('|').collect();
            if cells.len() != columns
                || cells
                    .iter()
                    .any(|cell| pending(cell) || cell.trim().starts_with("<ID>"))
            {
                return true;
            }
        }
        if !any {
            return true;
        }
    }
    false
}
