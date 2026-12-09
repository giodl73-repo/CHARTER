//! Client-neutral rules for CHARTER repository and project records.

/// The panel accountable for reviewing a cataloged project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewPanel {
    Project,
    Host,
}

impl ReviewPanel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Host => "host",
        }
    }
}

/// Why project review ownership could not be resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewPanelIssue {
    UnknownDeclaration,
    MissingProjectIndex,
    MissingHostIndex,
    UndeclaredOwner,
}

impl ReviewPanelIssue {
    pub fn level(self) -> &'static str {
        match self {
            Self::UndeclaredOwner => "missing",
            _ => "error",
        }
    }

    pub fn action(self) -> &'static str {
        match self {
            Self::UnknownDeclaration => "Set review_panel to project or host.",
            Self::MissingProjectIndex => "Restore the declared project's .roles/ROLE.md index.",
            Self::MissingHostIndex => "Restore the declared host's .roles/ROLE.md index.",
            Self::UndeclaredOwner =>
                "Restore the project role index or explicitly declare its host panel in the catalog.",
        }
    }
}

/// Evaluate catalog ownership using facts supplied by the client.
/// A project index establishes the legacy default. Host ownership is explicit.
pub fn resolve_review_panel(
    declared: Option<&str>,
    project_index_exists: bool,
    host_index_exists: bool,
) -> Result<ReviewPanel, ReviewPanelIssue> {
    match declared {
        Some("project") if project_index_exists => Ok(ReviewPanel::Project),
        Some("project") => Err(ReviewPanelIssue::MissingProjectIndex),
        Some("host") if host_index_exists => Ok(ReviewPanel::Host),
        Some("host") => Err(ReviewPanelIssue::MissingHostIndex),
        Some(_) => Err(ReviewPanelIssue::UnknownDeclaration),
        None if project_index_exists => Ok(ReviewPanel::Project),
        None => Err(ReviewPanelIssue::UndeclaredOwner),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership_is_explicit_or_inferred_from_a_project_index() {
        assert_eq!(
            resolve_review_panel(None, true, true),
            Ok(ReviewPanel::Project)
        );
        assert_eq!(
            resolve_review_panel(Some("host"), true, true),
            Ok(ReviewPanel::Host)
        );
        assert_eq!(
            resolve_review_panel(None, false, true),
            Err(ReviewPanelIssue::UndeclaredOwner)
        );
    }

    #[test]
    fn an_invalid_or_broken_declaration_is_an_issue() {
        assert_eq!(
            resolve_review_panel(Some("project"), false, true),
            Err(ReviewPanelIssue::MissingProjectIndex)
        );
        assert_eq!(
            resolve_review_panel(Some("host"), true, false),
            Err(ReviewPanelIssue::MissingHostIndex)
        );
        assert_eq!(
            resolve_review_panel(Some("other"), true, true),
            Err(ReviewPanelIssue::UnknownDeclaration)
        );
    }
}

/// Facts a client gathers from one catalog member and its project scope.
pub struct MembershipFacts {
    pub label_present: bool,
    pub source_declared: bool,
    pub workbench_declared: bool,
    pub readme_present: bool,
    pub review_panel_resolved: bool,
    pub acceptance_record_present: bool,
    pub required_files_present: bool,
    pub project_checks_passed: bool,
}

/// Evaluate the structural membership contract without running project code.
pub fn membership_gaps(facts: &MembershipFacts) -> Vec<&'static str> {
    [
        (facts.label_present, "catalog-label"),
        (facts.source_declared, "catalog-source"),
        (facts.workbench_declared, "workbench-declaration"),
        (facts.readme_present, "project-readme"),
        (facts.review_panel_resolved, "review-panel"),
        (facts.acceptance_record_present, "acceptance-record"),
        (facts.required_files_present, "host-required-files"),
        (facts.project_checks_passed, "project-structural-checks"),
    ]
    .into_iter()
    .filter_map(|(met, code)| (!met).then_some(code))
    .collect()
}
