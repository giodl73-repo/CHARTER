#![forbid(unsafe_code)]

mod bick;
mod guide;
mod membership;
mod pact;
mod roles;
mod rune;
mod scenario;
mod signals;
mod trace;

use pitfall_core::{DoctrineKind, DoctrineStatus, Severity};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str =
    "Usage: charter-repo setup <directory>\n       charter-repo check <directory> [--json]\n       charter-repo bick <workspace-or-manifest> [--json] [--enforce] [--discover [--exclude <relative-path>]...]";
const TEMPLATES: &[(&str, &str)] = &[
    (
        "README.md",
        include_str!("../../../templates/repo-starter/README.md"),
    ),
    (
        "AGENTS.md",
        include_str!("../../../templates/repo-starter/AGENTS.md"),
    ),
    (
        "ACCEPTANCE.md",
        include_str!("../../../templates/repo-starter/ACCEPTANCE.md"),
    ),
    (
        ".roles/ROLE.md",
        include_str!("../../../templates/repo-starter/.roles/ROLE.md"),
    ),
];

fn contained_path(root: &Path, directory: &Path, relative: &str) -> io::Result<PathBuf> {
    let relative = Path::new(relative);
    let path = directory.join(relative);
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir))
    {
        return Err(io::Error::other(format!(
            "Expected a contained relative path: {}",
            relative.display()
        )));
    }
    for ancestor in path.ancestors().take_while(|parent| *parent != root) {
        match fs::symlink_metadata(ancestor) {
            Ok(_) if !ancestor.canonicalize()?.starts_with(root) => {
                return Err(io::Error::other(format!(
                    "Path leaves the repository: {}",
                    path.display()
                )));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(path)
}

fn setup(directory: &Path) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let root = directory.canonicalize()?;
    let mut files = Vec::new();
    for (name, contents) in TEMPLATES {
        let path = contained_path(&root, &root, name)?;
        if path.exists() && !path.is_file() {
            return Err(io::Error::other(format!(
                "Expected a regular file at {}",
                path.display()
            )));
        }
        let parent = path.parent().expect("starter path has a parent");
        if parent.exists() && !parent.is_dir() {
            return Err(io::Error::other(format!(
                "Expected a directory at {}",
                parent.display()
            )));
        }
        files.push((path, contents));
    }

    for (path, contents) in files {
        fs::create_dir_all(path.parent().expect("starter path has a parent"))?;
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(contents.as_bytes())?;
                println!("Added {}", path.display());
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                println!("Kept {}", path.display())
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct Finding {
    level: &'static str,
    scope: String,
    rule: &'static str,
    action: String,
}

#[derive(Serialize)]
struct PitfallCheck {
    scope: String,
    entries: usize,
    open_pitfalls: Vec<String>,
}

#[derive(Default, Serialize)]
struct Report {
    findings: Vec<Finding>,
    counts: BTreeMap<&'static str, usize>,
    pitfall: Vec<PitfallCheck>,
    roles: Vec<roles::RolesCheck>,
    project_review: Vec<roles::ProjectReviewCheck>,
    project_membership: Vec<membership::MembershipCheck>,
    pact: Vec<pact::PactCheck>,
    rune: Vec<rune::RuneCheck>,
    signals: Vec<signals::SignalsCheck>,
    scenarium: Vec<scenario::ScenarioCheck>,
    vtrace: Vec<trace::VtraceCheck>,
}

impl Report {
    fn add(
        &mut self,
        level: &'static str,
        scope: &str,
        rule: &'static str,
        action: impl Into<String>,
    ) {
        self.findings.push(Finding {
            level,
            scope: scope.into(),
            rule,
            action: action.into(),
        });
        *self.counts.entry(level).or_default() += 1;
    }

    fn path(&mut self, root: &Path, base: &Path, relative: &str, scope: &str) -> Option<PathBuf> {
        match contained_path(root, base, relative) {
            Ok(path) => Some(path),
            Err(error) => {
                self.add("error", scope, "path", error.to_string());
                None
            }
        }
    }

    fn read(&mut self, path: &Path, scope: &str) -> Option<String> {
        match fs::read_to_string(path) {
            Ok(text) => Some(text.trim_start_matches('\u{feff}').to_owned()),
            Err(error) => {
                self.add(
                    "error",
                    scope,
                    "read",
                    format!("{}: {error}", path.display()),
                );
                None
            }
        }
    }

    fn entry_point(&mut self, root: &Path, directory: &Path, relative: &str, scope: &str) {
        if let Some(path) = self.path(root, directory, relative, scope) {
            if !path.is_file() {
                self.add(
                    "missing",
                    scope,
                    "entry-point",
                    format!("Add {relative} or point reviewers to the equivalent convention."),
                );
            }
        }
    }

    fn pitfall(&mut self, directory: &Path, scope: &str) {
        if !directory.join(".pitfall").exists() {
            return;
        }
        // The native validator constrains registry references. Check the
        // registry file itself before handing the directory to it.
        if self
            .path(directory, directory, ".pitfall/PITFALL.md", scope)
            .is_none()
        {
            return;
        }
        let report = pitfall_core::validate_repository(directory);
        let mut open_pitfalls: Vec<_> = report
            .entries
            .iter()
            .filter(|entry| {
                entry.kind == DoctrineKind::Pitfalls && entry.status == Some(DoctrineStatus::Open)
            })
            .map(|entry| entry.id.clone())
            .collect();
        open_pitfalls.sort();
        self.pitfall.push(PitfallCheck {
            scope: scope.into(),
            entries: report.entries.len(),
            open_pitfalls,
        });
        for finding in report.findings {
            let level = match finding.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            };
            let entry = finding
                .entry_id
                .map_or_else(String::new, |id| format!(" ({id})"));
            self.add(
                level,
                scope,
                "pitfall",
                format!(
                    "{} {}{}: {}",
                    finding.code, finding.path, entry, finding.message,
                ),
            );
        }
    }

    fn acceptance(&mut self, root: &Path, directory: &Path, scope: &str, fallback: &str) {
        let Some(path) = self.path(root, directory, "ACCEPTANCE.md", scope) else {
            return;
        };
        let path = if path.is_file() {
            path
        } else {
            let Some(alternate) = self.path(root, root, fallback, scope) else {
                return;
            };
            alternate
        };
        if !path.is_file() {
            self.add(
                "missing",
                scope,
                "acceptance",
                "Copy the CHARTER acceptance template and link existing checks.",
            );
            return;
        }
        let Some(text) = self.read(&path, scope) else {
            return;
        };
        let fields: BTreeMap<_, _> = text
            .lines()
            .filter_map(|line| line.split_once(':'))
            .map(|(key, value)| (key.trim(), value.trim()))
            .collect();
        for name in [
            "Tested revision",
            "Reviewer and review date",
            "Decision and open evidence",
        ] {
            if pending(fields.get(name).copied().unwrap_or_default()) {
                self.add(
                    "missing",
                    scope,
                    "record-field",
                    format!("Record {} in ACCEPTANCE.md.", name.to_lowercase()),
                );
            }
        }
        for label in ["One useful task", "One failure and recovery"] {
            let row = text
                .lines()
                .filter_map(|line| line.strip_prefix('|'))
                .find_map(|line| {
                    let (name, values) = line.split_once('|')?;
                    (name.trim() == label).then_some(values)
                });
            let complete = row.is_some_and(|row| {
                let cells: Vec<_> = row.trim_end().trim_end_matches('|').split('|').collect();
                cells.len() == 3 && cells.iter().all(|cell| !pending(cell))
            });
            if !complete {
                self.add(
                    "missing",
                    scope,
                    "verification",
                    format!(
                        "Record steps, expected result, and observed evidence for {}.",
                        label.to_lowercase()
                    ),
                );
            }
        }

        if let Some(target) = fields.get("Guide") {
            guide::check(self, root, directory, scope, target);
        }

        scenario::check(self, root, &path, scope, &fields);

        if fields.keys().any(|name| name.starts_with("RUNE ")) {
            let descriptor = fields.get("RUNE descriptor").copied().unwrap_or_default();
            let descriptor_path = if pending(descriptor) {
                None
            } else {
                self.path(
                    root,
                    path.parent().expect("record has a parent"),
                    descriptor,
                    scope,
                )
            };
            if let Some(descriptor_path) = descriptor_path.filter(|path| path.is_file()) {
                rune::check(
                    self,
                    &descriptor_path,
                    scope,
                    fields.get("RUNE kind").copied(),
                    fields.get("RUNE profile").copied(),
                );
            } else {
                self.add(
                    "missing",
                    scope,
                    "rune-descriptor",
                    "Link a local RUNE descriptor relative to the acceptance record.",
                );
            }
            for name in ["RUNE validation evidence", "RUNE runtime evidence"] {
                if pending(fields.get(name).copied().unwrap_or_default()) {
                    self.add(
                        "missing",
                        scope,
                        "rune-evidence",
                        format!(
                            "Record {} separately in ACCEPTANCE.md.",
                            name.to_lowercase()
                        ),
                    );
                }
            }
        }
    }
}

fn pending(value: &str) -> bool {
    let value = value.trim();
    let marker = value.trim_end_matches('.');
    value.is_empty()
        || marker.eq_ignore_ascii_case("pending")
        || marker.eq_ignore_ascii_case("pending replay")
}

#[cfg(test)]
mod acceptance_tests {
    use super::pending;

    #[test]
    fn recognizes_pending_placeholders_in_acceptance_records() {
        for placeholder in ["", "Pending", " Pending. ", "Pending replay."] {
            assert!(pending(placeholder), "{placeholder:?}");
        }
        assert!(!pending("Replay passed. First-time adoption is pending."));
    }
}

#[derive(Deserialize)]
struct Catalog {
    schema: String,
    projects: Vec<serde_json::Value>,
    membership_contract: Option<membership::MembershipContract>,
}

fn check(root: &Path) -> Report {
    let mut report = Report::default();
    report.entry_point(root, root, "README.md", "root");
    if !root.join(".roles").exists() {
        report.entry_point(root, root, ".roles/ROLE.md", "root");
    }
    roles::check(&mut report, root, "root");
    pact::check(&mut report, root, "root");
    signals::check(&mut report, root, "root");
    trace::check(&mut report, root, "root");
    report.acceptance(root, root, "root", "docs/acceptance.md");
    report.pitfall(root, "root");

    let Some(path) = report.path(root, root, "projects/catalog.json", "catalog") else {
        return report;
    };
    if !path.exists() {
        return report;
    }
    let Some(text) = report.read(&path, "catalog") else {
        return report;
    };
    let catalog: Catalog = match serde_json::from_str(&text) {
        Ok(catalog) => catalog,
        Err(error) => {
            report.add(
                "error",
                "catalog",
                "json",
                format!("Fix the catalog format: {error}"),
            );
            return report;
        }
    };
    if catalog.schema != "portfolio.project-catalog.v1" {
        report.add(
            "error",
            "catalog",
            "schema",
            "Use portfolio.project-catalog.v1 with a projects list.",
        );
        return report;
    }

    if catalog
        .membership_contract
        .as_ref()
        .is_some_and(|contract| contract.schema != membership::SCHEMA)
    {
        report.add(
            "error",
            "catalog",
            "membership",
            "Use charter.project-membership.v1.",
        );
        return report;
    }

    let mut ids = BTreeSet::new();
    for entry in catalog.projects {
        let Some(id) = entry
            .get("id")
            .and_then(|value| value.as_str())
            .filter(|id| !id.trim().is_empty())
        else {
            report.add(
                "error",
                "catalog",
                "project-id",
                "Give every entry a stable project ID.",
            );
            continue;
        };
        if !ids.insert(id.to_lowercase()) {
            report.add(
                "error",
                id,
                "project-id",
                "Keep only one entry per project ID.",
            );
            continue;
        }
        let relative = entry
            .get("path")
            .and_then(|value| value.as_str())
            .unwrap_or_default();
        let Some(directory) = report.path(root, root, relative, id) else {
            continue;
        };
        if !directory.is_dir() {
            report.add(
                "error",
                id,
                "project-path",
                "Correct the catalog path or restore the registered project directory.",
            );
            continue;
        }
        let declared_panel = entry
            .get("review_panel")
            .map(|value| value.as_str().unwrap_or_default());
        roles::check_project_review(&mut report, root, &directory, id, declared_panel);
        report.entry_point(root, &directory, "README.md", id);
        let fallback = format!("projects/acceptance/{}.md", id.to_ascii_lowercase());
        report.acceptance(root, &directory, id, &fallback);
        if directory != root {
            match directory.canonicalize() {
                Ok(resolved) => {
                    report.pitfall(&resolved, id);
                    roles::check(&mut report, &resolved, id);
                    pact::check(&mut report, &resolved, id);
                    signals::check(&mut report, &resolved, id);
                    trace::check(&mut report, &resolved, id);
                }
                Err(error) => report.add("error", id, "project-path", error.to_string()),
            }
        }
        if let Some(contract) = &catalog.membership_contract {
            contract.check(&mut report, root, &directory, id, &entry, &fallback);
        }
    }
    report
}

fn run() -> Result<u8, Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [command, path, flags @ ..] = args.as_slice() {
        if command == "bick" {
            let mut json = false;
            let mut enforce = false;
            let mut discover = false;
            let mut exclusions = Vec::new();
            let mut flags = flags.iter();
            while let Some(flag) = flags.next() {
                if flag == "--json" && !json {
                    json = true;
                } else if flag == "--enforce" && !enforce {
                    enforce = true;
                } else if flag == "--discover" && !discover {
                    discover = true;
                } else if flag == "--exclude" {
                    let Some(path) = flags.next() else {
                        eprintln!("{USAGE}");
                        return Ok(2);
                    };
                    exclusions.push(Path::new(path));
                } else {
                    eprintln!("{USAGE}");
                    return Ok(2);
                }
            }
            if discover {
                return bick::discover(Path::new(path), json, enforce, &exclusions);
            }
            if !exclusions.is_empty() {
                eprintln!("{USAGE}");
                return Ok(2);
            }
            return bick::run(Path::new(path), json, enforce);
        }
    }
    match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            return Ok(0);
        }
        [command, directory] if command == "setup" => {
            setup(Path::new(directory))?;
            return Ok(0);
        }
        _ => {}
    }

    let (directory, json) = match args.as_slice() {
        [command, directory] if command == "check" => (directory, false),
        [command, directory, flag] if command == "check" && flag == OsStr::new("--json") => {
            (directory, true)
        }
        _ => {
            eprintln!("{USAGE}");
            return Ok(2);
        }
    };
    let root = Path::new(directory).canonicalize()?;
    if !root.is_dir() {
        return Err(io::Error::other("Repository path is not a directory").into());
    }
    let report = check(&root);
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for check in &report.scenarium {
            println!(
                "SCENARIUM {}: {} metrics, baseline {:?}, candidate {:?}.",
                check.scope, check.outcome, check.baseline_status, check.candidate_status
            );
        }
        for check in &report.signals {
            println!(
                "SIGNALS {}: {} populated decision sections.",
                check.scope, check.sections_present
            );
        }
        for check in &report.pact {
            println!(
                "PACT {}: {} local work agreements, {} explicitly pending owner acceptance.",
                check.scope, check.agreements, check.pending_acceptance
            );
        }
        for check in &report.rune {
            let status = if check.compatible {
                "compatible"
            } else {
                "rejected"
            };
            println!("RUNE {}: {} ({status}).", check.scope, check.profile);
        }
        for check in &report.vtrace {
            if let Some(links) = check.project_requirement_links {
                println!("VTRACE {}: {links} project requirement links.", check.scope);
            }
            if check.profile == vtrace::VERIFICATION_MAP_PROFILE {
                println!("VTRACE {}: verification map profile.", check.scope);
                continue;
            }
            println!(
                "VTRACE {}: {} requirements, {} evidence rows, {} open work packages.",
                check.scope,
                check.requirements,
                check.evidence_rows,
                check.open_work_packages.len()
            );
        }
        for check in &report.roles {
            println!(
                "ROLES {}: {} individual role file(s).",
                check.scope, check.role_files
            );
        }
        for check in &report.pitfall {
            println!(
                "PITFALL {}: {} doctrine entries, {} open pitfalls.",
                check.scope,
                check.entries,
                check.open_pitfalls.len()
            );
            if !check.open_pitfalls.is_empty() {
                println!("  Open: {}", check.open_pitfalls.join(", "));
            }
        }
        for item in &report.findings {
            println!(
                "{}: {} [{}] {}",
                item.level, item.scope, item.rule, item.action
            );
        }
        println!(
            "{} finding(s). Review the evidence for correctness and release readiness.",
            report.findings.len()
        );
    }
    Ok(u8::from(report.counts.contains_key("error")))
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("charter-repo: {error}");
            ExitCode::FAILURE
        }
    }
}
