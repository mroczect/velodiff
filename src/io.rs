//! I/O utilities for the `velodiff` library.
//!
//! This module provides safe file-writing operations and path validation
//! helpers. The primary purpose is to ensure that the diff output can only
//! be written to a location inside the repository, preventing accidental or
//! malicious writes outside the working tree.

use crate::error::{ErrorKind, VelodiffError};
use crate::verr;
use std::path::{Component, Path, PathBuf};

/// Writes the given diff content to an output file inside the repository
/// root.
///
/// The output file path is first validated to be a safe relative path (no
/// `..` components and not absolute). If validation fails, an
/// [`ErrorKind::UnsafeOutputPath`] error is returned immediately without
/// touching the filesystem.
///
/// # Parameters
///
/// * `repo_root` – The absolute path of the repository root directory.
/// * `output_filename` – The relative path (from `repo_root`) of the file
///   to write. Must be a safe relative path.
/// * `diff_content` – The raw bytes to write into the file.
///
/// # Returns
///
/// On success, the absolute path of the written file is returned.
///
/// # Errors
///
/// Returns a [`VelodiffError`] if:
/// - `output_filename` is not a safe relative path (see
///   [`is_safe_relative`]).
/// - The filesystem write operation fails (e.g., permission denied, disk
///   full).
pub fn write_diff_file(
    repo_root: &Path,
    output_filename: &Path,
    diff_content: &[u8],
) -> Result<PathBuf, VelodiffError> {
    if !is_safe_relative(output_filename) {
        return Err(verr!(ErrorKind::UnsafeOutputPath(
            output_filename.to_path_buf()
        )));
    }

    let output_path = repo_root.join(output_filename);
    std::fs::write(&output_path, diff_content).map_err(|e| verr!(ErrorKind::Io(e)))?;
    Ok(output_path)
}

/// Checks whether a path is safe for use as a relative output path.
///
/// A safe relative path is one that:
/// - Is relative (does not start with a root component such as `/` or a
///   Windows drive letter).
/// - Does not contain any `..` (parent directory) components.
///
/// This prevents writing to arbitrary locations outside of a base directory
/// (typically the repository root).
///
/// # Parameters
///
/// * `path` – The path to validate.
///
/// # Returns
///
/// `true` if the path meets the safety criteria, `false` otherwise.
///
/// # Examples
///
/// ```
/// use velodiff::io::is_safe_relative;
/// use std::path::Path;
///
/// assert!(is_safe_relative(Path::new("output.diff")));
/// assert!(is_safe_relative(Path::new("subdir/output.diff")));
/// assert!(!is_safe_relative(Path::new("../escape.diff")));
/// assert!(!is_safe_relative(Path::new("/absolute/path.diff")));
/// ```
pub fn is_safe_relative(path: &Path) -> bool {
    path.is_relative() && path.components().all(|c| c != Component::ParentDir)
}
