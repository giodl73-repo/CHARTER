pub mod portable;
mod source;

use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DoctrineKind {
    Principles,
    Invariants,
    Pitfalls,
}

impl DoctrineKind {
    fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "principles" => Some(Self::Principles),
            "invariants" => Some(Self::Invariants),
            "pitfalls" => Some(Self::Pitfalls),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DoctrineStatus {
    Proposed,
    Active,
    Open,
    Enforced,
    Verified,
    Partial,
    Mitigated,
    Solved,
    Superseded,
    Retired,
}

impl DoctrineStatus {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_uppercase().as_str() {
            "PROPOSED" => Some(Self::Proposed),
            "ACTIVE" => Some(Self::Active),
            "OPEN" => Some(Self::Open),
            "ENFORCED" => Some(Self::Enforced),
            "VERIFIED" => Some(Self::Verified),
            "PARTIAL" => Some(Self::Partial),
            "MITIGATED" => Some(Self::Mitigated),
            "SOLVED" => Some(Self::Solved),
            "SUPERSEDED" => Some(Self::Superseded),
            "RETIRED" => Some(Self::Retired),
            _ => None,
        }
    }

    fn valid_for(self, kind: DoctrineKind) -> bool {
        match kind {
            DoctrineKind::Principles => matches!(
                self,
                Self::Proposed | Self::Active | Self::Superseded | Self::Retired
            ),
            DoctrineKind::Invariants => matches!(
                self,
                Self::Open | Self::Enforced | Self::Verified | Self::Partial | Self::Superseded
            ),
            DoctrineKind::Pitfalls => matches!(
                self,
                Self::Open | Self::Mitigated | Self::Solved | Self::Superseded
            ),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RegistryEntry {
    pub namespace: String,
    pub kind: DoctrineKind,
    pub path: String,
    pub owner: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DoctrineEntry {
    pub namespace: String,
    pub kind: DoctrineKind,
    pub path: String,
    pub id: String,
    pub title: String,
    pub format: EntryFormat,
    pub status: Option<DoctrineStatus>,
    pub status_raw: Option<String>,
    pub fields: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryFormat {
    Heading,
    Table,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Finding {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ValidationReport {
    pub root: String,
    pub registry: Vec<RegistryEntry>,
    pub entries: Vec<DoctrineEntry>,
    pub findings: Vec<Finding>,
}

impl ValidationReport {
    pub fn has_errors(&self) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.severity == Severity::Error)
    }
}

pub fn validate_repository(root: &Path) -> ValidationReport {
    let root = root.canonicalize().unwrap_or_else(|_| absolute_path(root));
    validate_source(root, &source::NativeFilesystem)
}

fn validate_source(root: PathBuf, source: &impl source::RepositorySource) -> ValidationReport {
    let mut report = ValidationReport {
        root: display_path(&root),
        registry: Vec::new(),
        entries: Vec::new(),
        findings: Vec::new(),
    };
    let index = root.join(".pitfall").join("PITFALL.md");
    if !source.is_file(&index) {
        report.findings.push(finding(
            Severity::Error,
            "PITFALL001",
            "missing .pitfall/PITFALL.md",
            ".pitfall/PITFALL.md",
            None,
        ));
        return report;
    }

    let index_text = match source.read_text(&index) {
        Ok(text) => text,
        Err(error) => {
            report.findings.push(finding(
                Severity::Error,
                "PITFALL002",
                format!("cannot read doctrine index: {error}"),
                ".pitfall/PITFALL.md",
                None,
            ));
            return report;
        }
    };
    let raw_registry = parse_registry(&index_text);
    if raw_registry.is_empty() {
        report.findings.push(finding(
            Severity::Error,
            "PITFALL003",
            "no doctrine registry rows found",
            ".pitfall/PITFALL.md",
            None,
        ));
        return report;
    }

    let mut seen_paths = BTreeSet::new();
    let mut seen_ids = BTreeSet::new();
    for raw in raw_registry {
        let Some(kind) = DoctrineKind::parse(&raw.kind) else {
            report.findings.push(finding(
                Severity::Error,
                "PITFALL004",
                format!("unsupported doctrine type '{}'", raw.kind),
                ".pitfall/PITFALL.md",
                None,
            ));
            continue;
        };
        let Some(joined) = source.resolve(&root, &index, &raw.path) else {
            report.findings.push(finding(
                Severity::Error,
                "PITFALL005",
                "doctrine path escapes repository root",
                raw.path,
                None,
            ));
            continue;
        };
        let relative = relative_display(&root, &joined);
        if !seen_paths.insert(joined.clone()) {
            report.findings.push(finding(
                Severity::Error,
                "PITFALL006",
                "duplicate doctrine registry path",
                relative,
                None,
            ));
            continue;
        }
        report.registry.push(RegistryEntry {
            namespace: raw.namespace.clone(),
            kind,
            path: relative.clone(),
            owner: raw.owner,
        });
        if !source.is_file(&joined) {
            report.findings.push(finding(
                Severity::Error,
                "PITFALL007",
                "linked doctrine file does not exist",
                relative,
                None,
            ));
            continue;
        }
        let text = match source.read_text(&joined) {
            Ok(text) => text,
            Err(error) => {
                report.findings.push(finding(
                    Severity::Error,
                    "PITFALL008",
                    format!("cannot read doctrine file: {error}"),
                    relative,
                    None,
                ));
                continue;
            }
        };
        let parsed = parse_entries(&text);
        if parsed.is_empty() {
            report.findings.push(finding(
                Severity::Error,
                "PITFALL009",
                "no stable doctrine entry IDs found",
                relative,
                None,
            ));
            continue;
        }
        for parsed_entry in parsed {
            let key = (raw.namespace.clone(), parsed_entry.id.clone());
            if !seen_ids.insert(key) {
                report.findings.push(finding(
                    Severity::Error,
                    "PITFALL010",
                    format!(
                        "duplicate entry '{}' in namespace '{}'",
                        parsed_entry.id, raw.namespace
                    ),
                    relative.clone(),
                    Some(parsed_entry.id.clone()),
                ));
            }
            validate_entry(
                kind,
                parsed_entry.format,
                &relative,
                &parsed_entry.id,
                &parsed_entry.fields,
                &mut report.findings,
            );
            let status_raw = parsed_entry.fields.get("status").cloned();
            let status = status_raw
                .as_deref()
                .and_then(|value| parse_status(value, kind));
            warn_recommended_context(
                kind,
                &relative,
                &parsed_entry.id,
                &parsed_entry.fields,
                &mut report.findings,
            );
            warn_retention_quality(
                kind,
                status,
                &relative,
                &parsed_entry.id,
                &parsed_entry.fields,
                &mut report.findings,
            );
            if !has_field(&parsed_entry.fields, "evidence")
                && !has_field(&parsed_entry.fields, "test")
                && !has_field(&parsed_entry.fields, "test required")
            {
                report.findings.push(finding(
                    Severity::Warning,
                    "PITFALL101",
                    "no Evidence or Test field",
                    relative.clone(),
                    Some(parsed_entry.id.clone()),
                ));
            }
            report.entries.push(DoctrineEntry {
                namespace: raw.namespace.clone(),
                kind,
                path: relative.clone(),
                id: parsed_entry.id,
                title: parsed_entry.title,
                format: parsed_entry.format,
                status,
                status_raw,
                fields: parsed_entry.fields,
            });
        }
    }
    report
}

struct RawRegistryEntry {
    namespace: String,
    kind: String,
    path: String,
    owner: String,
}

struct RawDoctrineEntry {
    id: String,
    title: String,
    format: EntryFormat,
    fields: BTreeMap<String, String>,
}

fn parse_registry(text: &str) -> Vec<RawRegistryEntry> {
    static ROW: OnceLock<Regex> = OnceLock::new();
    let regex = ROW.get_or_init(|| {
        Regex::new(
            r"(?i)^\|\s*`?([a-z0-9-]+)`?\s*\|\s*`?([a-z]+)`?\s*\|\s*\[[^\]]+\]\(([^)]+)\)\s*\|\s*([^|]+?)\s*\|$",
        )
        .expect("registry regex is valid")
    });
    text.lines()
        .filter_map(|line| regex.captures(line.trim()))
        .map(|captures| RawRegistryEntry {
            namespace: captures[1].to_ascii_lowercase(),
            kind: captures[2].to_ascii_lowercase(),
            path: captures[3].trim().to_owned(),
            owner: captures[4].trim().to_owned(),
        })
        .collect()
}

fn parse_entries(text: &str) -> Vec<RawDoctrineEntry> {
    static ENTRY: OnceLock<Regex> = OnceLock::new();
    static LABEL: OnceLock<Regex> = OnceLock::new();
    let entry_regex = ENTRY.get_or_init(|| {
        Regex::new(r"^#{2,4}\s+([A-Z][A-Z0-9]*(?:-[A-Z][A-Z0-9]*)*-\d+)\s*(?::|—|-)\s*(.+)$")
            .expect("entry regex is valid")
    });
    let label_regex = LABEL.get_or_init(|| {
        Regex::new(r"(?i)^\*\*([^*:]+)(?::\*\*|\*\*:)\s*(.*)$").expect("label regex is valid")
    });
    let mut entries = Vec::new();
    let mut current: Option<RawDoctrineEntry> = None;
    let mut current_label: Option<String> = None;
    for line in text.lines() {
        if let Some(captures) = entry_regex.captures(line) {
            if let Some(entry) = current.take() {
                entries.push(entry);
            }
            current = Some(RawDoctrineEntry {
                id: captures[1].to_owned(),
                title: captures[2].trim().to_owned(),
                format: EntryFormat::Heading,
                fields: BTreeMap::new(),
            });
            current_label = None;
            continue;
        }
        if let (Some(entry), Some(captures)) = (current.as_mut(), label_regex.captures(line.trim()))
        {
            let label = captures[1].trim().to_ascii_lowercase();
            entry
                .fields
                .insert(label.clone(), captures[2].trim().to_owned());
            current_label = Some(label);
        } else if line.trim().is_empty() {
            current_label = None;
        } else if let (Some(entry), Some(label)) = (current.as_mut(), current_label.as_ref()) {
            if let Some(value) = entry.fields.get_mut(label) {
                if !value.is_empty() {
                    value.push(' ');
                }
                value.push_str(line.trim());
            }
        }
    }
    if let Some(entry) = current {
        entries.push(entry);
    }
    if entries.is_empty() {
        parse_invariant_tables(text)
    } else {
        entries
    }
}

fn parse_invariant_tables(text: &str) -> Vec<RawDoctrineEntry> {
    static ID: OnceLock<Regex> = OnceLock::new();
    let id_regex = ID.get_or_init(|| {
        Regex::new(r"^[A-Z][A-Z0-9]*(?:-[A-Z][A-Z0-9]*)*-\d+$").expect("table ID regex is valid")
    });
    let lines: Vec<_> = text.lines().collect();
    let mut entries = Vec::new();
    let mut index = 0;
    while index + 1 < lines.len() {
        let headers = table_cells(lines[index]);
        let separator = table_cells(lines[index + 1]);
        if headers.is_empty()
            || separator.len() != headers.len()
            || !separator
                .iter()
                .all(|cell| cell.trim().chars().all(|ch| ch == '-' || ch == ':'))
        {
            index += 1;
            continue;
        }
        let normalized: Vec<_> = headers
            .iter()
            .map(|header| header.trim().to_ascii_lowercase())
            .collect();
        let Some(id_column) = normalized.iter().position(|header| header == "id") else {
            index += 1;
            continue;
        };
        let Some(statement_column) = normalized
            .iter()
            .position(|header| matches!(header.as_str(), "invariant" | "claim"))
        else {
            index += 1;
            continue;
        };
        let Some(status_column) = normalized.iter().position(|header| header == "status") else {
            index += 1;
            continue;
        };
        index += 2;
        while index < lines.len() {
            let cells = table_cells(lines[index]);
            if cells.len() != headers.len() {
                break;
            }
            let id = cells[id_column].trim().trim_matches('`');
            if id_regex.is_match(id) {
                let statement = cells[statement_column].trim().to_owned();
                let mut fields = BTreeMap::new();
                fields.insert("claim".to_owned(), statement.clone());
                fields.insert("status".to_owned(), cells[status_column].trim().to_owned());
                if let Some(notes_column) = normalized.iter().position(|header| header == "notes") {
                    fields.insert("evidence".to_owned(), cells[notes_column].trim().to_owned());
                }
                entries.push(RawDoctrineEntry {
                    id: id.to_owned(),
                    title: statement,
                    format: EntryFormat::Table,
                    fields,
                });
            }
            index += 1;
        }
    }
    entries
}

fn table_cells(line: &str) -> Vec<&str> {
    let trimmed = line.trim();
    if !trimmed.starts_with('|') || !trimmed.ends_with('|') {
        return Vec::new();
    }
    trimmed[1..trimmed.len() - 1].split('|').collect()
}

fn validate_entry(
    kind: DoctrineKind,
    format: EntryFormat,
    path: &str,
    entry_id: &str,
    fields: &BTreeMap<String, String>,
    findings: &mut Vec<Finding>,
) {
    if kind == DoctrineKind::Invariants && format == EntryFormat::Table {
        for (alternatives, label) in [
            (&["claim"][..], "Invariant"),
            (&["status"][..], "Status"),
            (&["evidence"][..], "Notes or evidence"),
        ] {
            if !alternatives.iter().any(|name| has_field(fields, name)) {
                findings.push(finding(
                    Severity::Error,
                    "PITFALL012",
                    format!("compact invariant requires {label}"),
                    path.to_owned(),
                    Some(entry_id.to_owned()),
                ));
            }
        }
        return;
    }
    let requirements: &[(&[&str], &str)] = match kind {
        DoctrineKind::Principles => &[(&["decision rule", "test"], "Decision rule or Test")],
        DoctrineKind::Invariants => &[
            (&["claim", "invariant"], "Claim or Invariant"),
            (
                &["why it matters", "why it must hold"],
                "Why it matters or Why it must hold",
            ),
            (&["status"], "Status"),
            (&["test", "enforcement"], "Test or Enforcement"),
        ],
        DoctrineKind::Pitfalls => &[
            (&["pattern", "description"], "Pattern or Description"),
            (
                &[
                    "structural solution",
                    "structural solution required",
                    "countermeasure",
                ],
                "Structural solution or Countermeasure",
            ),
            (&["status"], "Status"),
        ],
    };
    for (alternatives, label) in requirements {
        if !alternatives.iter().any(|name| has_field(fields, name)) {
            findings.push(finding(
                Severity::Error,
                "PITFALL012",
                format!("{kind:?} requires {label}"),
                path.to_owned(),
                Some(entry_id.to_owned()),
            ));
        }
    }
}

fn warn_recommended_context(
    kind: DoctrineKind,
    path: &str,
    entry_id: &str,
    fields: &BTreeMap<String, String>,
    findings: &mut Vec<Finding>,
) {
    if kind != DoctrineKind::Pitfalls {
        return;
    }
    let recommended: &[(&[&str], &str)] = &[
        (&["domain", "applicability"], "Domain or Applicability"),
        (
            &[
                "why it is hard to catch",
                "why it's hard to catch",
                "detection difficulty",
            ],
            "Why it is hard to catch or Detection difficulty",
        ),
    ];
    for (alternatives, label) in recommended {
        if !alternatives.iter().any(|name| has_field(fields, name)) {
            findings.push(finding(
                Severity::Warning,
                "PITFALL102",
                format!("recommended context missing: {label}"),
                path.to_owned(),
                Some(entry_id.to_owned()),
            ));
        }
    }
}

fn warn_retention_quality(
    kind: DoctrineKind,
    status: Option<DoctrineStatus>,
    path: &str,
    entry_id: &str,
    fields: &BTreeMap<String, String>,
    findings: &mut Vec<Finding>,
) {
    if kind != DoctrineKind::Pitfalls
        || !matches!(
            status,
            Some(DoctrineStatus::Solved | DoctrineStatus::Superseded)
        )
    {
        return;
    }
    let anchors = [
        "evidence",
        "test",
        "test required",
        "superseded by",
        "translation note",
        "migration note",
        "replacement",
    ];
    if anchors.iter().any(|name| has_field(fields, name)) {
        return;
    }
    findings.push(finding(
        Severity::Warning,
        "PITFALL103",
        "solved or superseded pitfall lacks retention evidence, test, or translation note",
        path.to_owned(),
        Some(entry_id.to_owned()),
    ));
}

fn parse_status(value: &str, kind: DoctrineKind) -> Option<DoctrineStatus> {
    let upper = value.trim().to_ascii_uppercase();
    if kind == DoctrineKind::Invariants
        && upper.contains("ENFORCED")
        && (upper.contains("OPEN") || upper.contains("PARTIAL"))
    {
        return Some(DoctrineStatus::Partial);
    }
    let token = upper
        .split(|character: char| !character.is_ascii_alphabetic())
        .next()
        .unwrap_or_default();
    DoctrineStatus::parse(token).filter(|status| status.valid_for(kind))
}

fn has_field(fields: &BTreeMap<String, String>, name: &str) -> bool {
    fields
        .get(name)
        .is_some_and(|value| !value.trim().is_empty())
}

fn lexical_contained_path(root: &Path, index: &Path, raw: &str) -> Option<PathBuf> {
    let mut path = index.parent()?.to_path_buf();
    for component in Path::new(raw).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => path.push(part),
            Component::ParentDir => {
                if !path.pop() || !path.starts_with(root) {
                    return None;
                }
            }
            Component::Prefix(_) | Component::RootDir => return None,
        }
    }
    if !path.starts_with(root) {
        return None;
    }
    Some(path)
}

fn contained_path(root: &Path, index: &Path, raw: &str) -> Option<PathBuf> {
    let path = lexical_contained_path(root, index, raw)?;
    if path.exists() {
        let canonical = path.canonicalize().ok()?;
        canonical.starts_with(root).then_some(canonical)
    } else {
        Some(path)
    }
}

fn relative_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .map(display_path)
        .unwrap_or_else(|_| display_path(path))
}

fn display_path(path: &Path) -> String {
    let value = path.to_string_lossy();
    value
        .strip_prefix(r"\\?\")
        .unwrap_or(&value)
        .replace('\\', "/")
}

fn absolute_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn finding(
    severity: Severity,
    code: &str,
    message: impl Into<String>,
    path: impl Into<String>,
    entry_id: Option<String>,
) -> Finding {
    Finding {
        severity,
        code: code.to_owned(),
        message: message.into(),
        path: path.into(),
        entry_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture {
        root: PathBuf,
    }

    impl Fixture {
        fn valid() -> Self {
            let suffix = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock after epoch")
                .as_nanos();
            let root = std::env::temp_dir().join(format!("pitfall-{suffix}"));
            fs::create_dir_all(root.join(".pitfall")).expect("create index directory");
            fs::create_dir_all(root.join("design")).expect("create design directory");
            fs::write(
                root.join(".pitfall").join("PITFALL.md"),
                "# Index\n\n| Namespace | Type | File | Owner |\n|---|---|---|---|\n| `app` | `pitfalls` | [Pitfalls](../design/PITFALLS.md) | Team |\n",
            )
            .expect("write index");
            fs::write(
                root.join("design").join("PITFALLS.md"),
                "# Pitfalls\n\n## APP-PF-01: Hidden fallback\n\n**Pattern:** Failure becomes success.\n\n**Domain:** Error handling.\n\n**Why it is hard to catch:** The result looks successful.\n\n**Structural solution:** Return a typed error.\n\n**Status:** SOLVED\n\n**Test:** tests/errors.rs\n",
            )
            .expect("write doctrine");
            Self { root }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.root).expect("remove fixture");
        }
    }

    #[test]
    fn valid_repository_is_typed_and_clean() {
        let fixture = Fixture::valid();
        let report = validate_repository(&fixture.root);
        assert!(!report.has_errors());
        assert!(report.findings.is_empty());
        assert_eq!(report.registry[0].kind, DoctrineKind::Pitfalls);
        assert_eq!(report.entries[0].status, Some(DoctrineStatus::Solved));
        assert_eq!(
            report.entries[0].fields["structural solution"],
            "Return a typed error."
        );
    }

    #[test]
    fn missing_linked_file_is_structured() {
        let fixture = Fixture::valid();
        fs::remove_file(fixture.root.join("design").join("PITFALLS.md")).expect("remove doctrine");
        let report = validate_repository(&fixture.root);
        assert!(report.has_errors());
        assert_eq!(report.findings[0].code, "PITFALL007");
    }

    #[test]
    fn missing_fields_are_reported() {
        let fixture = Fixture::valid();
        fs::write(
            fixture.root.join("design").join("PITFALLS.md"),
            "# Pitfalls\n\n## APP-PF-01: Vague\n",
        )
        .expect("write invalid doctrine");
        let report = validate_repository(&fixture.root);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.message.contains("Pattern")));
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.message.contains("Status")));
    }

    #[test]
    fn duplicate_ids_are_reported() {
        let fixture = Fixture::valid();
        let index = fixture.root.join(".pitfall").join("PITFALL.md");
        let mut text = fs::read_to_string(&index).expect("read index");
        text.push_str("| `app` | `pitfalls` | [More](../design/MORE.md) | Team |\n");
        fs::write(index, text).expect("extend index");
        fs::copy(
            fixture.root.join("design").join("PITFALLS.md"),
            fixture.root.join("design").join("MORE.md"),
        )
        .expect("copy doctrine");
        let report = validate_repository(&fixture.root);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "PITFALL010"));
    }

    #[test]
    fn escaping_path_is_rejected() {
        let fixture = Fixture::valid();
        fs::write(
            fixture.root.join(".pitfall").join("PITFALL.md"),
            "# Index\n\n| Namespace | Type | File | Owner |\n|---|---|---|---|\n| `app` | `pitfalls` | [Outside](../../outside.md) | Team |\n",
        )
        .expect("write escaping index");
        let report = validate_repository(&fixture.root);
        assert_eq!(report.findings[0].code, "PITFALL005");
    }

    #[test]
    fn multiline_fields_are_preserved() {
        let fixture = Fixture::valid();
        fs::write(
            fixture.root.join("design").join("PITFALLS.md"),
            "# Pitfalls\n\n## APP-PF-01 — Hidden fallback\n\n**Pattern:** Failure becomes\nsuccess.\n\n**Domain:** Error handling.\n\n**Why it's hard to catch:** The result\nlooks successful.\n\n**Structural solution required:** Return a typed\nerror.\n\n**Status:** SOLVED in validation\n\n**Test required:** tests/errors.rs\n",
        )
        .expect("write multiline doctrine");
        let report = validate_repository(&fixture.root);
        assert!(!report.has_errors(), "{:?}", report.findings);
        assert_eq!(
            report.entries[0].fields["pattern"],
            "Failure becomes success."
        );
        assert_eq!(report.entries[0].status, Some(DoctrineStatus::Solved));
    }

    #[test]
    fn compact_invariant_tables_are_supported() {
        let fixture = Fixture::valid();
        fs::write(
            fixture.root.join(".pitfall").join("PITFALL.md"),
            "# Index\n\n| Namespace | Type | File | Owner |\n|---|---|---|---|\n| `app` | `invariants` | [Invariants](../design/INVARIANTS.md) | Team |\n",
        )
        .expect("write invariant index");
        fs::write(
            fixture.root.join("design").join("INVARIANTS.md"),
            "# Invariants\n\n| ID | Domain | Invariant | Status | Notes |\n|---|---|---|---|---|\n| APP-I-1 | API | Errors remain visible. | HOLDS | integration test |\n",
        )
        .expect("write compact invariants");
        let report = validate_repository(&fixture.root);
        assert!(!report.has_errors(), "{:?}", report.findings);
        assert_eq!(report.entries[0].format, EntryFormat::Table);
        assert_eq!(report.entries[0].status, None);
        assert_eq!(report.entries[0].status_raw.as_deref(), Some("HOLDS"));
    }

    #[test]
    fn solved_pitfalls_without_retention_anchor_are_warned() {
        let fixture = Fixture::valid();
        fs::write(
            fixture.root.join("design").join("PITFALLS.md"),
            "# Pitfalls\n\n## APP-PF-01: Hidden fallback\n\n**Pattern:** Failure becomes success.\n\n**Domain:** Error handling.\n\n**Why it is hard to catch:** The result looks successful.\n\n**Structural solution:** Return a typed error.\n\n**Status:** SOLVED\n",
        )
        .expect("write doctrine without retention anchor");
        let report = validate_repository(&fixture.root);
        assert!(!report.has_errors(), "{:?}", report.findings);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "PITFALL103"));
    }

    #[test]
    fn superseded_pitfalls_can_keep_translation_notes() {
        let fixture = Fixture::valid();
        fs::write(
            fixture.root.join("design").join("PITFALLS.md"),
            "# Pitfalls\n\n## APP-PF-01: Hidden fallback\n\n**Pattern:** Failure becomes success.\n\n**Domain:** Error handling.\n\n**Why it is hard to catch:** The result looks successful.\n\n**Structural solution:** Replaced by the typed error boundary.\n\n**Status:** SUPERSEDED\n\n**Translation note:** APP-PF-02 preserves the same failure memory under the new parser architecture.\n",
        )
        .expect("write superseded doctrine");
        let report = validate_repository(&fixture.root);
        assert!(!report.has_errors(), "{:?}", report.findings);
        assert!(!report
            .findings
            .iter()
            .any(|finding| finding.code == "PITFALL103"));
        assert_eq!(report.entries[0].status, Some(DoctrineStatus::Superseded));
    }
}
