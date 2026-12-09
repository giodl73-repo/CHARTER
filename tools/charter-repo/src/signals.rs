use super::{pending, Report};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

const SECTIONS: [(&str, &str); 6] = [
    (
        "Decision",
        "State the question and the present decision or decision owner.",
    ),
    (
        "Status quo",
        "Describe what happens if the team makes no change.",
    ),
    (
        "Proposed change",
        "Describe the change and why it might improve the outcome.",
    ),
    (
        "Evidence",
        "Name the observations and their source or explicitly record that evidence is unavailable.",
    ),
    (
        "Open questions",
        "Name the remaining uncertainties or explicitly record that none are known.",
    ),
    (
        "Revisit when",
        "Record the evidence, threshold, or event that should reopen the decision.",
    ),
];

#[derive(Serialize)]
pub(super) struct SignalsCheck {
    pub(super) scope: String,
    pub(super) sections_present: usize,
}

pub(super) fn check(report: &mut Report, root: &Path, scope: &str) {
    if !root.join(".signals").exists() {
        return;
    }
    let Some(record) = report.path(root, root, ".signals/DECISION.md", scope) else {
        return;
    };
    if !record.is_file() {
        report.add(
            "warning",
            scope,
            "signals",
            "Add .signals/DECISION.md or leave SIGNALS opt-in until a decision is ready.",
        );
        return;
    }
    let Some(text) = report.read(&record, scope) else {
        return;
    };

    let sections = decision_sections(&text);
    let mut present = 0;
    for (name, action) in SECTIONS {
        if sections
            .get(&name.to_ascii_lowercase())
            .is_some_and(|body| !pending(body))
        {
            present += 1;
        } else {
            report.add(
                "warning",
                scope,
                "signals",
                format!(".signals/DECISION.md · {name}. {action}"),
            );
        }
    }
    report.signals.push(SignalsCheck {
        scope: scope.to_owned(),
        sections_present: present,
    });
}

fn decision_sections(text: &str) -> BTreeMap<String, String> {
    let mut sections: BTreeMap<String, String> = BTreeMap::new();
    let mut current = None;
    let mut fence = None;
    for line in text.lines() {
        let line = line.trim();
        let marker = line.chars().next().filter(|c| matches!(c, '`' | '~'));
        if let Some(character) = marker {
            let count = line.chars().take_while(|c| *c == character).count();
            if count >= 3 {
                match fence {
                    None => fence = Some((character, count)),
                    Some((open, length))
                        if character == open
                            && count >= length
                            && line.chars().skip(count).all(char::is_whitespace) =>
                    {
                        fence = None
                    }
                    _ => {}
                }
                continue;
            }
        }
        if fence.is_some() {
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            current = Some(heading.trim().to_ascii_lowercase());
        } else if let Some(heading) = &current {
            if !line.is_empty() {
                let value = sections.entry(heading.clone()).or_default();
                if !value.is_empty() {
                    value.push(' ');
                }
                value.push_str(line);
            }
        }
    }
    sections
}
