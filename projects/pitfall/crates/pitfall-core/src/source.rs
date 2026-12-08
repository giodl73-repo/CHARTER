use std::io;
use std::path::{Path, PathBuf};

pub(crate) trait RepositorySource {
    fn is_file(&self, path: &Path) -> bool;
    fn read_text(&self, path: &Path) -> io::Result<String>;
    fn resolve(&self, root: &Path, index: &Path, raw: &str) -> Option<PathBuf>;
}

pub(crate) struct NativeFilesystem;

impl RepositorySource for NativeFilesystem {
    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn read_text(&self, path: &Path) -> io::Result<String> {
        std::fs::read_to_string(path)
    }

    fn resolve(&self, root: &Path, index: &Path, raw: &str) -> Option<PathBuf> {
        super::contained_path(root, index, raw)
    }
}
