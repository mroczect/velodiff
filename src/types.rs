//! Type definitions for the `velodiff` library.
//!
//! This module defines the core configuration and target types used
//! throughout the library. All types are designed to be constructed
//! manually or through the provided `Default` implementation, giving
//! users full control over diff generation.

use std::path::PathBuf;

/// Desired output format for a diff.
///
/// This enum controls how the raw diff data is presented after
/// generation. Currently, most formats beyond [`Unified`] are reserved
/// for future implementation; the library currently passes through the
/// raw unified diff for all variants.
#[derive(Debug, Clone)]
pub enum DiffFormat {
    /// Standard unified diff (default).
    Unified,
    /// Context diff with `n` lines of surrounding context.
    Context,
    /// Original (normal) diff format.
    Normal,
    /// Only display a diffstat summary (files changed, insertions, deletions).
    Stat,
    /// Unified diff followed by a diffstat summary.
    UnifiedWithStat,
}

/// Specifies what should be compared when generating a diff.
///
/// Each variant maps to a different set of Git objects:
///
/// * [`WorkingDir`] – the working tree vs `HEAD` (or the index if no `HEAD`).
/// * [`Staged`] – the staging area vs `HEAD`.
/// * [`Unstaged`] – the working tree vs the staging area.
/// * [`Commits`] – two arbitrary commits, branches, or tags.
#[derive(Debug, Clone)]
pub enum DiffTarget {
    /// Compare the working directory against `HEAD`.
    WorkingDir,
    /// Compare the staging area against `HEAD`.
    Staged,
    /// Compare the working directory against the staging area.
    Unstaged,
    /// Compare two arbitrary commits. The inner strings can be commit
    /// hashes, branch names, or tag names.
    Commits(String, String),
}

/// Full configuration for a diff operation.
///
/// This struct holds every parameter that controls diff generation.
/// Fields are public so users can construct the struct directly or use
/// the `Default` implementation for sensible defaults.
#[derive(Debug, Clone)]
pub struct DiffOptions {
    /// Path to the repository root. If `None`, the repository is
    /// auto-detected from the current working directory.
    pub repo_path: Option<PathBuf>,
    /// Relative path (from the repository root) where the diff output
    /// will be written. Must be a safe relative path; see
    /// [`crate::io::is_safe_relative`]. If `None`, no file is written
    /// (used when printing to stdout). Default: `.velodiff_dist.diff`.
    pub output_file: Option<PathBuf>,
    /// Which Git objects to compare. Default: [`DiffTarget::WorkingDir`].
    pub diff_target: DiffTarget,
    /// Output format for the diff. Default: [`DiffFormat::Unified`].
    pub format: DiffFormat,
    /// List of glob patterns that files must match to be included.
    /// An empty list includes everything (subject to exclude filters
    /// and `.gitignore`).
    pub include_patterns: Vec<String>,
    /// List of glob patterns that will exclude matching files from the
    /// diff, even if they match an include pattern.
    pub exclude_patterns: Vec<String>,
    /// When `true`, Git's `.gitignore` rules are respected when
    /// determining untracked files. Default: `true`.
    pub respect_gitignore: bool,
    /// When `true`, `git diff` will try to detect renamed and copied
    /// files. Default: `true`.
    pub detect_renames: bool,
    /// Number of context lines for context-format diffs. Only relevant
    /// when `format` is [`DiffFormat::Context`]. Default: `3`.
    pub context_lines: usize,
    /// Explicitly treat files as binary (`Some(true)`) or text
    /// (`Some(false)`). When `None`, Git auto-detects based on file
    /// content. Default: `None`.
    pub binary: Option<bool>,
}

impl Default for DiffOptions {
    /// Returns a `DiffOptions` with sensible defaults:
    ///
    /// * `repo_path`: auto-detect
    /// * `output_file`: `.velodiff_dist.diff`
    /// * `diff_target`: working directory vs HEAD
    /// * `format`: unified diff
    /// * `include_patterns`: empty (include all)
    /// * `exclude_patterns`: empty (exclude none)
    /// * `respect_gitignore`: `true`
    /// * `detect_renames`: `true`
    /// * `context_lines`: 3
    /// * `binary`: auto-detect
    fn default() -> Self {
        Self {
            repo_path: None,
            output_file: Some(PathBuf::from(".velodiff_dist.diff")),
            diff_target: DiffTarget::WorkingDir,
            format: DiffFormat::Unified,
            include_patterns: vec![],
            exclude_patterns: vec![],
            respect_gitignore: true,
            detect_renames: true,
            context_lines: 3,
            binary: None,
        }
    }
}
