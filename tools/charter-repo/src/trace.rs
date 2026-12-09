use super::Report;
use serde::Serialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use vtrace::PackageReader;

#[derive(Serialize)]
pub(super) struct VtraceCheck {
    pub(super) scope: String,
    pub(super) profile: &'static str,
    pub(super) requirements: usize,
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

pub(super) fn check(report: &mut Report, root: &Path, scope: &str) {
    let package_dir = root.join("docs/vtrace");
    if !package_dir.exists() {
        return;
    }

    let reader = LocalPackage(root);
    let summary = vtrace::package_summary_with_reader(&reader, root);
    let verification_map = vtrace::has_verification_map_profile(&reader, root);
    if summary.requirements == 0 && !verification_map {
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
