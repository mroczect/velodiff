//! Error types for the `velodiff` library.
//!
//! This module defines a two-layer error architecture that provides both
//! detailed error kinds and automatic source location tracking, inspired
//! by the error reporting style of the Zig programming language.
//!
//! # Architecture
//!
//! - **[`ErrorKind`]**: An enum of all possible error variants, each with a
//!   user-friendly `Display` implementation via `thiserror`. This type
//!   represents the *what* of an error.
//! - **[`VelodiffError`]**: A struct that wraps an [`ErrorKind`] together with
//!   a `location` field (file and line number) that records *where* the
//!   error was created. This is the primary error type returned by all
//!   public functions in the library.
//!
//! # Automatic Location Tracking
//!
//! The [`verr!`] macro constructs a [`VelodiffError`] while automatically
//! capturing the source location using `file!()` and `line!()`. This ensures
//! that every error returned by the library pinpoints its origin, greatly
//! aiding debugging. Example usage:
//!
//! ```rust
//! use velodiff::verr;
//! use velodiff::error::ErrorKind;
//!
//! fn example() -> Result<(), velodiff::error::VelodiffError> {
//!     // This error will carry the exact line number of this call.
//!     return Err(verr!(ErrorKind::NotGitRepo));
//! }
//! ```
//!
//! When the error is displayed, it appears as:
//! ```text
//! [src/core.rs:42] Not in a git repository
//! ```

use std::fmt;
use std::path::PathBuf;
use thiserror::Error;

/// The set of all possible error kinds produced by the `velodiff` library.
///
/// Each variant carries detailed information about the failure. This type
/// implements [`std::error::Error`] via `thiserror` and can be used on its
/// own, though it is typically wrapped inside a [`VelodiffError`] to include
/// source location.
///
/// # Variants
///
/// | Variant | Meaning |
/// |---|---|
/// | [`Io`](ErrorKind::Io) | An underlying I/O error (e.g., file not found, permission denied). |
/// | [`NotGitRepo`](ErrorKind::NotGitRepo) | The current directory (or provided path) is not inside a Git repository. |
/// | [`PathTraversal`](ErrorKind::PathTraversal) | The output file path contains `..` or is absolute, which is forbidden for security. |
/// | [`UnsafeOutputPath`](ErrorKind::UnsafeOutputPath) | The output path is not a safe relative path (e.g., empty, root). |
/// | [`GitCommand`](ErrorKind::GitCommand) | A `git` process exited with a non-zero status. Captures the full command, exit code, and stderr. |
/// | [`GitOutputUtf8`](ErrorKind::GitOutputUtf8) | The output of a `git` command contained invalid UTF-8. |
/// | [`PathError`](ErrorKind::PathError) | A generic error related to a specific path, with an explanatory message. |
/// | [`NotGitRepoPath`](ErrorKind::NotGitRepoPath) | A user-supplied path is not a valid Git repository. |
/// | [`Glob`](ErrorKind::Glob) | A glob pattern failed to compile (e.g., invalid syntax). |
/// | [`PatchApplyFailed`](ErrorKind::PatchApplyFailed) | A patch failed to apply (future use). |
/// | [`NoCommits`](ErrorKind::NoCommits) | The repository has no commits, making some diff operations impossible. |
/// | [`UnknownDiffTarget`](ErrorKind::UnknownDiffTarget) | An unrecognized diff target was specified (future use). |
#[derive(Error, Debug)]
pub enum ErrorKind {
    /// An I/O error occurred (e.g., file not found, permission denied).
    /// Automatically converted from `std::io::Error` via the `?` operator.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// The current directory (or provided path) is not inside a Git repository.
    #[error("Not in a git repository")]
    NotGitRepo,

    /// The output file path contains `..` or is absolute.
    /// This is prevented for security reasons to avoid writing outside
    /// the repository.
    #[error("Path traversal detected: {0}")]
    PathTraversal(PathBuf),

    /// The output path is not a safe relative path.
    /// Typically returned when the path fails validation in
    /// [`crate::io::is_safe_relative`].
    #[error("Unsafe output path: {0}")]
    UnsafeOutputPath(PathBuf),

    /// A `git` process exited with a non-zero exit code.
    ///
    /// Contains the full command string, the exit code, and the captured
    /// standard error stream to help diagnose the problem.
    #[error(
        "Git command failed\n  command: {command}\n  exit code: {exit_code:?}\n  stderr: {stderr}"
    )]
    GitCommand {
        /// The full command that was executed (e.g., `git diff HEAD`).
        command: String,
        /// The exit code of the failed command, or `None` if the process
        /// was terminated by a signal.
        exit_code: Option<i32>,
        /// The captured standard error output of the command.
        stderr: String,
    },

    /// The output of a `git` command could not be interpreted as valid UTF-8.
    ///
    /// This typically occurs when a file name or commit message contains
    /// non-UTF-8 bytes on a Unix system. The variant holds the command that
    /// produced the output and the underlying [`FromUtf8Error`].
    #[error("Git output not valid UTF-8\n  command: {command}\n  source: {source}")]
    GitOutputUtf8 {
        /// The command that produced the invalid output.
        command: String,
        /// The error from `String::from_utf8`.
        source: std::string::FromUtf8Error,
    },

    /// A path-related error with a custom message.
    #[error("Path error for {file}: {message}")]
    PathError {
        /// The path that caused the error.
        file: PathBuf,
        /// A human-readable explanation.
        message: String,
    },

    /// A user-specified path is not a valid Git repository.
    #[error("Provided path is not a git repository: {0}")]
    NotGitRepoPath(PathBuf),

    /// A glob pattern failed to compile.
    /// Automatically converted from `globset::Error` via the `?` operator.
    #[error("Glob pattern error: {0}")]
    Glob(#[from] globset::Error),

    /// A patch failed to apply (future use for patch management features).
    #[error("Patch application failed: {stderr}")]
    PatchApplyFailed {
        /// The error output from `git apply`.
        stderr: String,
    },

    /// The repository has no commits, which is required for some diff
    /// operations such as staging or commit-range diffs.
    #[error("No commits in repository, cannot diff")]
    NoCommits,

    /// An unrecognized diff target was specified (reserved for future use).
    #[error("Unknown diff target")]
    UnknownDiffTarget,
}

/// The primary error type for the `velodiff` library.
///
/// Combines an [`ErrorKind`] with the source location (file and line) where
/// the error was created. This location is captured automatically by the
/// [`verr!`] macro, so users never need to supply it manually.
///
/// # Display Format
///
/// The `Display` implementation prints:
/// ```text
/// [<file>:<line>] <ErrorKind message>
/// ```
///
/// For example:
/// ```text
/// [src/core.rs:87] Git command failed
///   command: git diff --cached -- . :!.velodiff_dist.diff
///   exit code: 128
///   stderr: fatal: not a git repository ...
/// ```
///
/// # Example
///
/// ```rust
/// use velodiff::verr;
/// use velodiff::error::{VelodiffError, ErrorKind};
///
/// fn might_fail() -> Result<(), VelodiffError> {
///     Err(verr!(ErrorKind::NotGitRepo))
/// }
///
/// match might_fail() {
///     Err(e) => println!("{}", e), // prints location and message
///     _ => {}
/// }
/// ```
#[derive(Debug)]
pub struct VelodiffError {
    /// The specific kind of error that occurred.
    pub kind: ErrorKind,
    /// The source location (file and line) where the error was created.
    /// This is automatically filled by the [`verr!`] macro.
    pub location: &'static str,
}

impl fmt::Display for VelodiffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.location, self.kind)
    }
}

impl std::error::Error for VelodiffError {
    /// Returns the underlying [`ErrorKind`] as the source error, enabling
    /// error chain inspection.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.kind.source()
    }
}

/// Constructs a [`VelodiffError`] while automatically capturing the source
/// location using `file!()` and `line!()`.
///
/// This is the recommended way to create errors inside the library. It
/// ensures that every error returned carries precise information about
/// where it originated.
///
/// # Usage
///
/// ```rust
/// use velodiff::verr;
/// use velodiff::error::ErrorKind;
///
/// fn do_something() -> Result<(), velodiff::error::VelodiffError> {
///     if true {
///         return Err(verr!(ErrorKind::NotGitRepo));
///     }
///     Ok(())
/// }
/// ```
///
/// The macro can also accept an expression that evaluates to an `ErrorKind`:
///
/// ```rust
/// # use velodiff::verr;
/// # use velodiff::error::ErrorKind;
/// let path = std::path::PathBuf::from("bad");
/// let err = verr!(ErrorKind::PathTraversal(path));
/// ```
#[macro_export]
macro_rules! verr {
    ($kind:expr) => {
        $crate::error::VelodiffError {
            kind: $kind,
            location: concat!(file!(), ":", line!()),
        }
    };
}

/// Convenience conversion from [`ErrorKind`] to [`VelodiffError`].
///
/// This implementation uses the [`verr!`] macro internally, so the resulting
/// error will carry the location of the conversion call site, not the
/// original error creation site. For precise location tracking, prefer
/// creating errors directly with [`verr!`].
impl From<ErrorKind> for VelodiffError {
    fn from(kind: ErrorKind) -> Self {
        verr!(kind)
    }
}
