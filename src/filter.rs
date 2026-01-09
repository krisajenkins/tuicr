use crate::model::DiffFile;
use std::path::{Path, PathBuf};

/// Filter diff files based on provided path patterns.
/// Patterns can be:
/// - Exact file paths: "client/README.md" matches only that file
/// - Directory paths: "server/" or "server" matches all files under server/
pub fn filter_diff_files(files: Vec<DiffFile>, patterns: &[PathBuf]) -> Vec<DiffFile> {
    // If no patterns provided, return all files
    if patterns.is_empty() {
        return files;
    }

    files
        .into_iter()
        .filter(|file| {
            let file_path = file.display_path();
            patterns
                .iter()
                .any(|pattern| path_matches(file_path, pattern))
        })
        .collect()
}

/// Check if a file path matches a pattern.
/// Pattern can be:
/// - An exact file match
/// - A directory (file is under that directory)
fn path_matches(file_path: &Path, pattern: &Path) -> bool {
    // Exact match
    if file_path == pattern {
        return true;
    }

    // Check if file is under the pattern directory
    // This handles both "server" and "server/" patterns
    if file_path.starts_with(pattern) {
        return true;
    }

    // Also check if pattern has no extension and matches the file exactly
    // (handles case where user types "README" to match "README.md")
    if pattern.extension().is_none() {
        if let Some(file_name) = file_path.file_name() {
            if let Some(pattern_name) = pattern.file_name() {
                if file_name == pattern_name {
                    return true;
                }
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{DiffFile, FileStatus};

    fn make_test_file(path: &str) -> DiffFile {
        DiffFile {
            old_path: None,
            new_path: Some(PathBuf::from(path)),
            status: FileStatus::Modified,
            hunks: Vec::new(),
            is_binary: false,
        }
    }

    #[test]
    fn test_no_patterns_returns_all() {
        let files = vec![
            make_test_file("client/README.md"),
            make_test_file("server/main.rs"),
        ];
        let result = filter_diff_files(files.clone(), &[]);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_exact_file_match() {
        let files = vec![
            make_test_file("client/README.md"),
            make_test_file("server/main.rs"),
        ];
        let patterns = vec![PathBuf::from("client/README.md")];
        let result = filter_diff_files(files, &patterns);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].display_path(), &PathBuf::from("client/README.md"));
    }

    #[test]
    fn test_directory_match() {
        let files = vec![
            make_test_file("client/README.md"),
            make_test_file("client/src/main.rs"),
            make_test_file("server/main.rs"),
        ];
        let patterns = vec![PathBuf::from("client")];
        let result = filter_diff_files(files, &patterns);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_directory_with_slash() {
        let files = vec![
            make_test_file("client/README.md"),
            make_test_file("server/main.rs"),
        ];
        let patterns = vec![PathBuf::from("server/")];
        let result = filter_diff_files(files, &patterns);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].display_path(), &PathBuf::from("server/main.rs"));
    }

    #[test]
    fn test_multiple_patterns() {
        let files = vec![
            make_test_file("client/README.md"),
            make_test_file("server/main.rs"),
            make_test_file("docs/guide.md"),
        ];
        let patterns = vec![PathBuf::from("client/README.md"), PathBuf::from("server")];
        let result = filter_diff_files(files, &patterns);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_no_matches() {
        let files = vec![
            make_test_file("client/README.md"),
            make_test_file("server/main.rs"),
        ];
        let patterns = vec![PathBuf::from("nonexistent/")];
        let result = filter_diff_files(files, &patterns);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_nested_directory_structure() {
        let files = vec![
            make_test_file("src/app.rs"),
            make_test_file("src/git/mod.rs"),
            make_test_file("src/git/diff.rs"),
            make_test_file("src/ui/styles.rs"),
            make_test_file("tests/integration.rs"),
        ];
        let patterns = vec![PathBuf::from("src/git")];
        let result = filter_diff_files(files, &patterns);
        assert_eq!(result.len(), 2);
        assert!(
            result
                .iter()
                .any(|f| f.display_path() == &PathBuf::from("src/git/mod.rs"))
        );
        assert!(
            result
                .iter()
                .any(|f| f.display_path() == &PathBuf::from("src/git/diff.rs"))
        );
    }

    #[test]
    fn test_mixed_file_and_directory_patterns() {
        let files = vec![
            make_test_file("Cargo.toml"),
            make_test_file("Cargo.lock"),
            make_test_file("TODO.md"),
            make_test_file("src/app.rs"),
            make_test_file("src/main.rs"),
        ];
        let patterns = vec![PathBuf::from("TODO.md"), PathBuf::from("src/")];
        let result = filter_diff_files(files, &patterns);
        assert_eq!(result.len(), 3);
        assert!(
            result
                .iter()
                .any(|f| f.display_path() == &PathBuf::from("TODO.md"))
        );
        assert!(
            result
                .iter()
                .any(|f| f.display_path() == &PathBuf::from("src/app.rs"))
        );
        assert!(
            result
                .iter()
                .any(|f| f.display_path() == &PathBuf::from("src/main.rs"))
        );
    }

    #[test]
    fn test_root_level_files() {
        let files = vec![
            make_test_file("README.md"),
            make_test_file("LICENSE"),
            make_test_file("src/main.rs"),
        ];
        let patterns = vec![PathBuf::from("README.md")];
        let result = filter_diff_files(files, &patterns);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].display_path(), &PathBuf::from("README.md"));
    }
}
