use super::Report;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub(super) struct RolesCheck {
    pub(super) scope: String,
    pub(super) role_files: usize,
}

#[derive(Serialize)]
pub(super) struct ProjectReviewCheck {
    pub(super) scope: String,
    pub(super) panel: Option<&'static str>,
    pub(super) declared: bool,
}

pub(super) fn check_project_review(
    report: &mut Report,
    host: &Path,
    project: &Path,
    scope: &str,
    declared: Option<&str>,
) {
    use charter_repo::resolve_review_panel;

    let panel_exists = |root: &Path| {
        root.canonicalize().is_ok_and(|root| {
            super::contained_path(&root, &root, ".roles/ROLE.md").is_ok_and(|path| path.is_file())
        })
    };
    let result = resolve_review_panel(declared, panel_exists(project), panel_exists(host));
    report.project_review.push(ProjectReviewCheck {
        scope: scope.to_owned(),
        panel: result.ok().map(|panel| panel.as_str()),
        declared: declared.is_some(),
    });
    if let Err(issue) = result {
        report.add(issue.level(), scope, "review-panel", issue.action());
    }
}

pub(super) fn check(report: &mut Report, root: &Path, scope: &str) {
    let roles = root.join(".roles");
    if !roles.exists() {
        return;
    }
    let Some(index) = report.path(root, root, ".roles/ROLE.md", scope) else {
        return;
    };
    if !index.is_file() {
        report.add(
            "error",
            scope,
            "roles",
            "Add the missing .roles/ROLE.md review panel index.",
        );
    }

    let files = match role_files(&roles) {
        Ok(files) => files,
        Err(error) => {
            report.add(
                "error",
                scope,
                "roles",
                format!("Cannot read .roles: {error}"),
            );
            return;
        }
    };
    report.roles.push(RolesCheck {
        scope: scope.to_owned(),
        role_files: files.len(),
    });
    for path in files {
        let relative = path.strip_prefix(root).unwrap_or(&path).display();
        let Some(text) = report.read(&path, scope) else {
            continue;
        };
        let Some(fields) = frontmatter(&text) else {
            report.add(
                "warning",
                scope,
                "roles",
                format!("{relative}: add role frontmatter."),
            );
            continue;
        };
        for field in ["name", "slug", "tier"] {
            if fields.get(field).is_none_or(|value| value.is_empty()) {
                report.add(
                    "warning",
                    scope,
                    "roles",
                    format!("{relative}: add the {field} field."),
                );
            }
        }
        if let Some(slug) = fields.get("slug").filter(|value| !value.is_empty()) {
            if !is_slug(slug) {
                report.add(
                    "error",
                    scope,
                    "roles",
                    format!("{relative}: slug must be lowercase kebab-case."),
                );
            }
        }
        if let Some(tier) = fields.get("tier").filter(|value| !value.is_empty()) {
            if let Some(folder) = path.parent().and_then(Path::file_name) {
                if folder != ".roles" && folder != *tier {
                    report.add(
                        "warning",
                        scope,
                        "roles",
                        format!(
                            "{relative}: tier '{tier}' does not match folder '{}'.",
                            folder.to_string_lossy()
                        ),
                    );
                }
            }
        }
    }
}

fn role_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut pending = vec![root.to_owned()];
    let mut paths = Vec::new();
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file()
                && path.extension().is_some_and(|ext| ext == "md")
                && !entry.file_name().eq_ignore_ascii_case("ROLE.md")
                && !entry.file_name().eq_ignore_ascii_case("README.md")
            {
                paths.push(path);
            }
        }
    }
    paths.sort();
    Ok(paths)
}

fn frontmatter(text: &str) -> Option<BTreeMap<&str, &str>> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    let mut fields = BTreeMap::new();
    for line in lines {
        if line.trim() == "---" {
            return (!fields.is_empty()).then_some(fields);
        }
        if let Some((name, value)) = line.split_once(':') {
            fields.insert(name.trim(), value.trim().trim_matches(['"', '\'']));
        }
    }
    None
}

fn is_slug(value: &str) -> bool {
    value.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    })
}
