use super::{contained_path, Report};
use charter_repo::{membership_gaps, MembershipFacts};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MembershipContract {
    pub(super) schema: String,
    #[serde(default)]
    required_project_files: Vec<String>,
}

#[derive(Serialize)]
pub(super) struct MembershipCheck {
    scope: String,
    passed: bool,
    gaps: Vec<&'static str>,
    missing_files: Vec<String>,
}

pub(super) const SCHEMA: &str = "charter.project-membership.v1";

fn https_url(value: &Value) -> bool {
    value
        .as_str()
        .and_then(|value| value.strip_prefix("https://"))
        .is_some_and(|address| {
            let authority = address.split(['/', '?', '#']).next().unwrap_or_default();
            !authority.is_empty() && !address.chars().any(char::is_whitespace)
        })
}

impl MembershipContract {
    pub(super) fn check(
        &self,
        report: &mut Report,
        root: &Path,
        directory: &Path,
        id: &str,
        entry: &Value,
        fallback: &str,
    ) {
        let is_file =
            |base, relative| contained_path(root, base, relative).is_ok_and(|path| path.is_file());
        let missing_files = self
            .required_project_files
            .iter()
            .filter(|path| !is_file(directory, path))
            .cloned()
            .collect::<Vec<_>>();
        let facts = MembershipFacts {
            label_present: entry
                .get("label")
                .and_then(Value::as_str)
                .is_some_and(|label| !label.trim().is_empty()),
            source_declared: entry.get("source").is_some_and(https_url),
            workbench_declared: entry
                .get("workbench")
                .is_some_and(|value| value.is_null() || https_url(value)),
            readme_present: is_file(directory, "README.md"),
            review_panel_resolved: report
                .project_review
                .last()
                .is_some_and(|review| review.scope == id && review.panel.is_some()),
            acceptance_record_present: is_file(directory, "ACCEPTANCE.md")
                || is_file(root, fallback),
            required_files_present: missing_files.is_empty(),
            project_checks_passed: !report
                .findings
                .iter()
                .any(|finding| finding.scope == id && finding.level == "error"),
        };
        let gaps = membership_gaps(&facts);
        if !gaps.is_empty() {
            let mut action = format!("Membership contract gaps: {}.", gaps.join(", "));
            if !missing_files.is_empty() {
                action.push_str(&format!(" Required files: {}.", missing_files.join(", ")));
            }
            report.add("error", id, "membership", action);
        }
        report.project_membership.push(MembershipCheck {
            scope: id.to_owned(),
            passed: gaps.is_empty(),
            gaps,
            missing_files,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_catalog_url_shape_without_accessing_the_network() {
        assert!(https_url(&json!("https://example.com/project")));
        assert!(!https_url(&json!("https:///project")));
        assert!(!https_url(&json!("https://example.com/my project")));
        assert!(!https_url(&Value::Null));
    }
}
