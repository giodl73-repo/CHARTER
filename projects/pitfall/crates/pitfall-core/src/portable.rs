//! Supplied regular-file trees; no host filesystem, symlink or permission inspection.
use crate::source::RepositorySource;
use crate::ValidationReport;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

pub const LOGICAL_ROOT: &str = "/workspace";
pub const MAX_FILES: usize = 128;
pub const MAX_FILE_BYTES: usize = 128 * 1024;
pub const MAX_TOTAL_BYTES: usize = 512 * 1024;
pub const MAX_PATH_BYTES: usize = 256;
pub const MAX_FILE_LINES: usize = 4096;
pub const MAX_TOTAL_LINES: usize = 16384;
pub const MAX_LINE_BYTES: usize = 16384;

#[derive(Clone, Debug)]
pub struct SuppliedFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmissionError {
    TooManyFiles,
    FileTooLarge,
    TreeTooLarge,
    TooManyLines,
    LineTooLong,
    UnsupportedPath,
    DuplicatePath,
    CaseAlias,
    FileDirectoryConflict,
}

impl std::fmt::Display for AdmissionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::TooManyFiles => "Supplied-tree limit: 128 files",
            Self::FileTooLarge => "Supplied-file limit: 128 KiB",
            Self::TreeTooLarge => "Supplied-tree byte limit: 512 KiB",
            Self::TooManyLines => "Supplied-tree line budget: 4096 per file, 16384 total",
            Self::LineTooLong => "Supplied-file line budget: 16384 bytes",
            Self::UnsupportedPath => "Use forward-slash relative ordinary file paths, up to 256 UTF-8 bytes; platform-specific paths require the native CLI",
            Self::DuplicatePath => "Duplicate supplied file path",
            Self::CaseAlias => "Case aliases are outside the exact-case supplied-file profile",
            Self::FileDirectoryConflict => "A supplied file cannot also be a directory",
        };
        f.write_str(message)
    }
}

impl std::error::Error for AdmissionError {}

/// Runs all existing rules over supplied bytes. Root is a logical display label.
/// Host filesystem aliases, symlinks, permissions and races are not modeled.
pub fn validate_files(files: Vec<SuppliedFile>) -> Result<ValidationReport, AdmissionError> {
    if files.len() > MAX_FILES {
        return Err(AdmissionError::TooManyFiles);
    }
    let root = PathBuf::from(LOGICAL_ROOT);
    let mut source = SuppliedTree {
        files: BTreeMap::new(),
    };
    let mut names = BTreeSet::new();
    let mut aliases = BTreeMap::new();
    let (mut bytes, mut lines) = (0, 0);
    for file in files {
        admit_file(&file, &mut bytes, &mut lines)?;
        if !names.insert(file.path.clone()) {
            return Err(AdmissionError::DuplicatePath);
        }
        let parts: Vec<_> = file.path.split('/').collect();
        for count in 1..=parts.len() {
            let name = parts[..count].join("/");
            if let Some(previous) = aliases.insert(name.to_ascii_lowercase(), name.clone()) {
                if previous != name {
                    return Err(AdmissionError::CaseAlias);
                }
            }
        }
        if file.path.eq_ignore_ascii_case(".pitfall/PITFALL.md")
            && file.path != ".pitfall/PITFALL.md"
        {
            return Err(AdmissionError::CaseAlias);
        }
        source.files.insert(root.join(&file.path), file.bytes);
    }
    for name in &names {
        let prefix = format!("{name}/");
        if names.iter().any(|other| other.starts_with(&prefix)) {
            return Err(AdmissionError::FileDirectoryConflict);
        }
    }
    source.admit_registry(&root, &aliases)?;
    Ok(crate::validate_source(root, &source))
}

fn admit_file(
    file: &SuppliedFile,
    bytes: &mut usize,
    lines: &mut usize,
) -> Result<(), AdmissionError> {
    if file.path.len() > MAX_PATH_BYTES || !ordinary_path(&file.path, false) {
        return Err(AdmissionError::UnsupportedPath);
    }
    if file.bytes.len() > MAX_FILE_BYTES {
        return Err(AdmissionError::FileTooLarge);
    }
    *bytes += file.bytes.len();
    if *bytes > MAX_TOTAL_BYTES {
        return Err(AdmissionError::TreeTooLarge);
    }
    let file_lines = file.bytes.split(|byte| *byte == b'\n').count();
    *lines += file_lines;
    if file_lines > MAX_FILE_LINES || *lines > MAX_TOTAL_LINES {
        return Err(AdmissionError::TooManyLines);
    }
    if file
        .bytes
        .split(|byte| *byte == b'\n')
        .any(|line| line.len() > MAX_LINE_BYTES)
    {
        return Err(AdmissionError::LineTooLong);
    }
    Ok(())
}

fn ordinary_path(path: &str, link: bool) -> bool {
    if path.is_empty()
        || path
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return false;
    }
    if !link && path.starts_with('/') {
        return false;
    }
    path.split('/').all(|part| {
        if link && (part == "." || part == ".." || part.is_empty()) {
            return true;
        }
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with('.')
            || part.ends_with(' ')
        {
            return false;
        }
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            && !(stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && matches!(stem.as_bytes()[3], b'1'..=b'9'))
    })
}

struct SuppliedTree {
    files: BTreeMap<PathBuf, Vec<u8>>,
}

impl SuppliedTree {
    fn admit_registry(
        &self,
        root: &Path,
        aliases: &BTreeMap<String, String>,
    ) -> Result<(), AdmissionError> {
        let index = root.join(".pitfall/PITFALL.md");
        // Invalid UTF-8 retains the original index-read diagnostic, not a new parser.
        if let Some(text) = self
            .files
            .get(&index)
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
        {
            for row in crate::parse_registry(text) {
                if !ordinary_path(&row.path, true) {
                    return Err(AdmissionError::UnsupportedPath);
                }
                if let Some(path) = crate::lexical_contained_path(root, &index, &row.path) {
                    let relative = crate::relative_display(root, &path);
                    if let Some(canonical) = aliases.get(&relative.to_ascii_lowercase()) {
                        if canonical != &relative {
                            return Err(AdmissionError::CaseAlias);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl RepositorySource for SuppliedTree {
    fn is_file(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }

    fn read_text(&self, path: &Path) -> io::Result<String> {
        let data = self
            .files
            .get(path)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no supplied file"))?;
        String::from_utf8(data.clone()).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            )
        })
    }

    fn resolve(&self, root: &Path, index: &Path, raw: &str) -> Option<PathBuf> {
        crate::lexical_contained_path(root, index, raw)
    }
}
