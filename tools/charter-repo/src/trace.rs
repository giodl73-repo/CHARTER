use super::Report;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use vtrace::PackageReader;

#[derive(Serialize)]
pub(super) struct VtraceCheck {
    pub(super) scope: String,
    pub(super) profile: &'static str,
    pub(super) requirements: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) project_requirement_links: Option<usize>,
    pub(super) evidence_rows: usize,
    pub(super) open_work_packages: Vec<String>,
}

struct LocalPackage<'a>(&'a Path);

impl LocalPackage<'_> {
    fn contained(&self, path: &Path) -> io::Result<PathBuf> {
        let resolved = path.canonicalize()?;
        if !resolved.starts_with(self.0) {
            return Err(io::Error::other("VTRACE path leaves the project"));
        }
        Ok(resolved)
    }
}

impl PackageReader for LocalPackage<'_> {
    fn exists(&self, path: &Path) -> bool {
        self.contained(path).is_ok()
    }

    fn read_to_string(&self, path: &Path) -> io::Result<String> {
        fs::read_to_string(self.contained(path)?)
    }
}

fn table_column(text: &str, column: &str) -> BTreeSet<String> {
    let mut values = BTreeSet::new();
    let mut header = false;
    let mut selected = None;
    let mut index = 0;
    let mut cell = None;
    for event in Parser::new_ext(text, Options::ENABLE_TABLES) {
        match event {
            Event::Start(Tag::Table(_)) => selected = None,
            Event::Start(Tag::TableHead) => {
                header = true;
                index = 0;
            }
            Event::End(TagEnd::TableHead) => header = false,
            Event::Start(Tag::TableRow) => index = 0,
            Event::Start(Tag::TableCell) => cell = Some(String::new()),
            Event::Text(text) | Event::Code(text) => {
                if let Some(cell) = &mut cell {
                    cell.push_str(&text);
                }
            }
            Event::End(TagEnd::TableCell) => {
                let value = cell.take().unwrap_or_default();
                let value = value.trim();
                if header && value == column {
                    selected = Some(index);
                } else if !header && selected == Some(index) && !value.is_empty() {
                    values.insert(value.to_owned());
                }
                index += 1;
            }
            _ => {}
        }
    }
    values
}

fn project_requirement_links(
    report: &mut Report,
    reader: &LocalPackage<'_>,
    package_dir: &Path,
    scope: &str,
) -> Option<usize> {
    let prefixes: &[&str] = match scope {
        "PACT" => &["PACT-R"],
        "RUNE" => &["RUNE-REQ-"],
        "OXIGEN" => &["OX-REQ-"],
        "BASTION" => &[
            "BASTION-REQ-ACQ-",
            "BASTION-REQ-ALLY-",
            "BASTION-REQ-DEL-",
            "BASTION-REQ-DST-",
            "BASTION-REQ-ECO-",
            "BASTION-REQ-HND-",
            "BASTION-REQ-LOG-",
            "BASTION-REQ-RDY-",
            "BASTION-REQ-REL-",
            "BASTION-REQ-SCP-",
            "BASTION-REQ-SRC-",
            "BASTION-REQ-TST-",
            "BASTION-REQ-VTR-",
        ],
        "LEXIS" => &["LEXIS-FR-", "LEXIS-EV-", "LEXIS-GR-", "LEXIS-OUT-"],
        _ => return None,
    };
    let requirements = reader
        .read_to_string(&package_dir.join("REQUIREMENTS.md"))
        .ok()?;
    let ids: BTreeSet<_> = table_column(&requirements, "ID")
        .into_iter()
        .filter(|id| {
            prefixes.iter().any(|prefix| {
                id.strip_prefix(prefix).is_some_and(|suffix| {
                    !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit())
                })
            })
        })
        .collect();
    if ids.is_empty() {
        return None;
    }
    let trace = reader
        .read_to_string(&package_dir.join("TRACE.md"))
        .unwrap_or_default();
    let column = match scope {
        "BASTION" => "Explicit parent requirements",
        _ => "Requirement",
    };
    let linked = table_column(&trace, column);
    for id in ids.difference(&linked) {
        report.add(
            "error",
            scope,
            "vtrace",
            format!("{id} has no {column} row in TRACE.md"),
        );
    }
    Some(ids.intersection(&linked).count())
}

pub(super) fn check(report: &mut Report, root: &Path, scope: &str) {
    let package_dir = root.join("docs/vtrace");
    if !package_dir.exists() {
        return;
    }

    let reader = LocalPackage(root);
    let summary = vtrace::package_summary_with_reader(&reader, root);
    let verification_map = vtrace::has_verification_map_profile(&reader, root);
    let mut project_links = None;
    if summary.requirements == 0 && !verification_map {
        project_links = project_requirement_links(report, &reader, &package_dir, scope);
    }
    if summary.requirements == 0 && !verification_map && project_links.is_none() {
        report.add(
            "warning",
            scope,
            "vtrace",
            "VTRACE recognized no requirement IDs. Check the REQUIREMENTS.md ID convention before relying on trace coverage.",
        );
    }
    report.vtrace.push(VtraceCheck {
        scope: scope.to_owned(),
        profile: if verification_map {
            vtrace::VERIFICATION_MAP_PROFILE
        } else {
            "full"
        },
        requirements: summary.requirements,
        project_requirement_links: project_links,
        evidence_rows: summary.evidence_rows,
        open_work_packages: summary.open_work_packages,
    });
    for finding in vtrace::run_checks_with_reader(&reader, root) {
        let level = match finding.level.as_str() {
            "ERROR" => "error",
            "WARN" | "WARNING" => "warning",
            _ => "info",
        };
        let relative = finding.path.strip_prefix(root).unwrap_or(&finding.path);
        report.add(
            level,
            scope,
            "vtrace",
            format!(
                "{}:{}: {}",
                relative.display(),
                finding.line,
                finding.message
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::table_column;

    #[test]
    fn trace_links_use_exact_cells_in_the_requirement_column() {
        let trace = "| Need | Requirement | Notes |
| --- | --- | --- |
| NEED-001 | `RUNE-REQ-010` | RUNE-REQ-001 |

| Design | Notes |
| --- | --- |
| RUNE-REQ-002 | RUNE-REQ-003 |
";
        assert_eq!(
            table_column(trace, "Requirement")
                .into_iter()
                .collect::<Vec<_>>(),
            ["RUNE-REQ-010"]
        );
    }
}
