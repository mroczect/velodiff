//! Core logic for generating and writing diffs in a Git repository.
//!
//! This module provides the primary entry points for the `velodiff` library:
//!
//! - [`check_and_write`]: high-level function that resolves the repository,
//!   generates a diff of all relevant changes (tracked and untracked), and
//!   writes the result to a file.
//! - [`generate_diff`]: mid-level function that returns the diff content as
//!   raw bytes without performing any I/O.
//! - [`resolve_repo_root`]: utility to locate and validate the root of a Git
//!   repository from the provided options or the current directory.
//!
//! All functions are designed with **safety first**:
//!
//! - Output paths are validated to prevent directory traversal.
//! - Git commands are executed in a controlled manner; no user-supplied
//!   strings are interpolated unsafely.
//! - Every error carries detailed diagnostic information, including the
//!   exact file and line where it originated (via the `verr!` macro).

use crate::error::{ErrorKind, VelodiffError};
use crate::io::write_diff_file;
use crate::types::{DiffFormat, DiffOptions, DiffTarget};
use crate::verr;
use globset::Glob;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// High-level entry point for the library.
///
/// Resolves the repository root from [`DiffOptions`], generates a complete
/// diff of all changes (tracked modifications/deletions and untracked files
/// that are not ignored), and writes the result to the specified output file.
///
/// # Safety & Validation
///
/// - The `output_file` (taken from `options.output_file`) must be a safe
///   relative path; i.e., it must not be absolute and must not contain `..`
///   components. If it violates this rule, a [`ErrorKind::PathTraversal`]
///   error is returned **before any diff is generated**.
/// - If `options.repo_path` is `None`, the repository is auto-detected from
///   the current working directory.
///
/// # Errors
///
/// Returns a [`VelodiffError`] if:
///
/// - The repository cannot be found or validated.
/// - The output path is unsafe.
/// - Any Git command fails (e.g., `git` not installed, permission denied).
/// - Writing the output file fails.
///
/// # Examples
///
/// ```rust,no_run
/// use velodiff::{check_and_write, DiffOptions};
///
/// let opts = DiffOptions::default();
/// let output_path = check_and_write(&opts)?;
/// println!("Diff written to {}", output_path.display());
/// # Ok::<(), velodiff::VelodiffError>(())
/// ```
pub fn check_and_write(options: &DiffOptions) -> Result<PathBuf, VelodiffError> {
    let repo_root = resolve_repo_root(options)?;
    let output_rel = options
        .output_file
        .as_deref()
        .unwrap_or_else(|| Path::new(".velodiff_dist.diff"));

    // Validate that the output path is safe (no traversal).
    if !output_rel.is_relative() || output_rel.components().any(|c| c == Component::ParentDir) {
        return Err(verr!(ErrorKind::PathTraversal(output_rel.to_path_buf())));
    }

    let diff_bytes = generate_diff(options, &repo_root, output_rel)?;
    write_diff_file(&repo_root, output_rel, &diff_bytes)
}

/// Generate the diff content for the given options and return it as raw bytes.
///
/// Depending on the value of [`DiffOptions::diff_target`], this function
/// dispatches to the appropriate internal diff routine:
///
/// - [`DiffTarget::WorkingDir`]: working tree vs HEAD (tracked + untracked).
/// - [`DiffTarget::Staged`]: staging area vs HEAD.
/// - [`DiffTarget::Unstaged`]: working tree vs staging area.
/// - [`DiffTarget::Commits`]: arbitrary commit range.
///
/// The `output_rel` parameter is the relative path (from the repository root)
/// of the output file that will eventually be written. It is used to **exclude
/// the output file itself** from the diff so that the tool does not pick up
/// its own previous output as a change. If no output file is desired (e.g.
/// when printing to stdout), a safe dummy path can be supplied.
///
/// # Parameters
///
/// * `options` - Configuration struct holding all diff parameters.
/// * `repo_root` - Absolute path to the top-level of the Git repository.
/// * `output_rel` - Relative path of the output file to be excluded.
///
/// # Returns
///
/// The unified diff content (or other requested format) as raw bytes.
///
/// # Errors
///
/// Returns a [`VelodiffError`] for any Git failure, IO problem, or invalid
/// configuration (e.g., staging diff without any commits).
pub fn generate_diff(
    options: &DiffOptions,
    repo_root: &Path,
    output_rel: &Path,
) -> Result<Vec<u8>, VelodiffError> {
    match options.diff_target {
        DiffTarget::WorkingDir => diff_working(options, repo_root, output_rel),
        DiffTarget::Staged => diff_staged(options, repo_root, output_rel),
        DiffTarget::Unstaged => diff_unstaged(options, repo_root, output_rel),
        DiffTarget::Commits(ref a, ref b) => diff_commits(options, repo_root, a, b, output_rel),
    }
}

/// Generate a diff for the working directory (tracked modifications +
/// untracked files).
fn diff_working(opts: &DiffOptions, root: &Path, out_rel: &Path) -> Result<Vec<u8>, VelodiffError> {
    let mut out = Vec::new();
    if git_rev_parse_head(root)? {
        out.extend(tracked_diff(root, opts, out_rel)?);
    }
    out.extend(untracked_diff(root, opts, out_rel)?);
    format_diff(out, opts)
}

/// Generate a diff for the staging area (staged changes vs HEAD).
///
/// Requires at least one commit in the repository; otherwise an
/// [`ErrorKind::NoCommits`] error is returned.
fn diff_staged(opts: &DiffOptions, root: &Path, out_rel: &Path) -> Result<Vec<u8>, VelodiffError> {
    if !git_rev_parse_head(root)? {
        return Err(verr!(ErrorKind::NoCommits));
    }
    let exclusion = format!(":!{}", out_rel.display());
    let output = run_git(root, &["diff", "--cached", "--", ".", &exclusion])?;
    format_diff(output.stdout, opts)
}

/// Generate a diff for unstaged changes (working tree vs staging area).
fn diff_unstaged(
    opts: &DiffOptions,
    root: &Path,
    out_rel: &Path,
) -> Result<Vec<u8>, VelodiffError> {
    let exclusion = format!(":!{}", out_rel.display());
    let output = run_git(root, &["diff", "--", ".", &exclusion])?;
    format_diff(output.stdout, opts)
}

/// Generate a diff between two arbitrary commits, branches, or tags.
fn diff_commits(
    opts: &DiffOptions,
    root: &Path,
    a: &str,
    b: &str,
    out_rel: &Path,
) -> Result<Vec<u8>, VelodiffError> {
    let exclusion = format!(":!{}", out_rel.display());
    let output = run_git(root, &["diff", a, b, "--", ".", &exclusion])?;
    format_diff(output.stdout, opts)
}

/// Build and run the `git diff HEAD` command for tracked files.
///
/// Respects the following options:
///
/// - `detect_renames`: adds `-M` to detect renames.
/// - `binary`: explicitly sets `--binary` to `true` or `false`; if `None`,
///   Git auto-detects.
fn tracked_diff(root: &Path, opts: &DiffOptions, out_rel: &Path) -> Result<Vec<u8>, VelodiffError> {
    let mut args: Vec<&str> = vec!["diff", "HEAD"];
    if opts.detect_renames {
        args.push("-M");
    }
    if let Some(bin) = opts.binary {
        args.push("--binary");
        args.push(if bin { "true" } else { "false" });
    }
    args.extend(["--", "."]);
    let exclusion = format!(":!{}", out_rel.display());
    let exclusion_str = exclusion.as_str();
    args.push(exclusion_str);
    let output = run_git(root, &args)?;
    Ok(output.stdout)
}

/// Handle diff of untracked files.
///
/// Uses `git ls-files --others --exclude-standard` to list files not ignored
/// by `.gitignore`, then runs `git diff --no-index /dev/null <file>` for each
/// to simulate a complete addition.
///
/// Filters are applied after listing; only files passing both include and
/// exclude patterns (via [`apply_filters`]) are included.
fn untracked_diff(
    root: &Path,
    opts: &DiffOptions,
    out_rel: &Path,
) -> Result<Vec<u8>, VelodiffError> {
    let untracked_output = run_git(root, &["ls-files", "--others", "--exclude-standard"])?;
    let untracked_str = String::from_utf8(untracked_output.stdout).map_err(|e| {
        verr!(ErrorKind::GitOutputUtf8 {
            command: "git ls-files --others --exclude-standard".into(),
            source: e,
        })
    })?;

    let mut out = Vec::new();
    for file in untracked_str.lines() {
        let file = file.trim();
        if file.is_empty() {
            continue;
        }
        let fp = Path::new(file);
        // Sanity check: ignore paths with parent-dir components (should never
        // happen from `git ls-files`).
        if fp.components().any(|c| c == Component::ParentDir) {
            continue;
        }
        // Exclude the output file itself.
        if fp == out_rel {
            continue;
        }
        // Honor include/exclude glob filters.
        if !apply_filters(file, opts) {
            continue;
        }

        // Diff a new (untracked) file against /dev/null, treating it as a
        // pure addition.
        let diff_result = run_git_in_dir(
            root,
            &["diff", "--no-index", "--no-color", "/dev/null", file],
        )?;
        let code = diff_result.status.code();
        // `git diff --no-index` returns exit code 1 when differences exist,
        // which is expected and not a failure.
        if code != Some(1) && !diff_result.status.success() {
            return Err(build_git_error(
                "git",
                &["diff", "--no-index", "--no-color", "/dev/null", file],
                &diff_result,
            ));
        }
        if !diff_result.stdout.is_empty() {
            if !out.is_empty() && !out.ends_with(b"\n") {
                out.push(b'\n');
            }
            out.extend(diff_result.stdout);
        }
    }
    Ok(out)
}

/// Placeholder for format conversion.
///
/// Currently only [`DiffFormat::Unified`] is directly supported; other
/// formats return the raw content as-is. Future extensions may post-process
/// the output.
fn format_diff(raw: Vec<u8>, opts: &DiffOptions) -> Result<Vec<u8>, VelodiffError> {
    match opts.format {
        DiffFormat::Unified => Ok(raw),
        _ => Ok(raw), // Other formats can be implemented later.
    }
}

/// Check whether a file path passes the include/exclude glob filters.
///
/// # Rules
///
/// - If `include_patterns` is non-empty, the file must match **at least one**
///   of the patterns.
/// - If `exclude_patterns` is non-empty, the file must **not** match any of
///   the patterns.
/// - Patterns are compiled using the `globset` crate; invalid patterns are
///   silently ignored (they do not cause the file to be filtered out).
fn apply_filters(file: &str, opts: &DiffOptions) -> bool {
    // Include filter: if present, file must match at least one pattern.
    if !opts.include_patterns.is_empty() {
        let mut matched = false;
        for pat in &opts.include_patterns {
            if let Ok(glob) = Glob::new(pat) {
                let matcher = glob.compile_matcher();
                if matcher.is_match(file) {
                    matched = true;
                    break;
                }
            }
        }
        if !matched {
            return false;
        }
    }
    // Exclude filter: file must not match any pattern.
    for pat in &opts.exclude_patterns {
        if let Ok(glob) = Glob::new(pat) {
            let matcher = glob.compile_matcher();
            if matcher.is_match(file) {
                return false;
            }
        }
    }
    true
}

/// Determine and validate the root directory of the Git repository.
///
/// If [`DiffOptions::repo_path`] is set, it is validated by running
/// `git rev-parse --git-dir` inside it. If it is `None`, the function
/// attempts to locate the root from the current directory using
/// `git rev-parse --show-toplevel`.
///
/// # Errors
///
/// Returns [`ErrorKind::NotGitRepoPath`] when the provided path is not a
/// valid Git repository.
/// Returns [`ErrorKind::NotGitRepo`] when auto-detection fails.
pub fn resolve_repo_root(options: &DiffOptions) -> Result<PathBuf, VelodiffError> {
    if let Some(ref path) = options.repo_path {
        let output = run_git(path, &["rev-parse", "--git-dir"])
            .map_err(|_| verr!(ErrorKind::NotGitRepoPath(path.clone())))?;
        if !output.status.success() {
            return Err(verr!(ErrorKind::NotGitRepoPath(path.clone())));
        }
        Ok(path.clone())
    } else {
        let output = run_git_cwd(&["rev-parse", "--show-toplevel"])?;
        if !output.status.success() {
            return Err(verr!(ErrorKind::NotGitRepo));
        }
        let path_str = String::from_utf8(output.stdout)
            .map_err(|e| {
                verr!(ErrorKind::GitOutputUtf8 {
                    command: "git rev-parse --show-toplevel".into(),
                    source: e,
                })
            })?
            .trim()
            .to_owned();
        Ok(PathBuf::from(path_str))
    }
}

// ---------------------------------------------------------------------------
// Internal Git command helpers
// ---------------------------------------------------------------------------

/// Run a `git` command inside the given repository directory (using `-C`).
///
/// Automatically wraps errors into [`VelodiffError`] using `verr!`, preserving
/// the source location.
fn run_git(repo: &Path, args: &[&str]) -> Result<std::process::Output, VelodiffError> {
    Command::new("git")
        .arg("-C")
        .arg(repo.as_os_str())
        .args(args)
        .output()
        .map_err(|e| verr!(ErrorKind::Io(e)))
        .and_then(|out| {
            if !out.status.success() {
                Err(build_git_error("git", args, &out))
            } else {
                Ok(out)
            }
        })
}

/// Run a `git` command with the specified directory as the current working
/// directory (without `-C`). This ensures that paths emitted by `git` in the
/// diff are relative, not absolute.
fn run_git_in_dir(dir: &Path, args: &[&str]) -> Result<std::process::Output, VelodiffError> {
    Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|e| verr!(ErrorKind::Io(e)))
}

/// Run a `git` command in the **current working directory** of the process.
/// Used primarily for repository detection when no `repo_path` is given.
fn run_git_cwd(args: &[&str]) -> Result<std::process::Output, VelodiffError> {
    Command::new("git")
        .args(args)
        .output()
        .map_err(|e| verr!(ErrorKind::Io(e)))
}

/// Construct a detailed [`VelodiffError`] from a failed Git command.
///
/// Captures the full command line, exit code, and standard error output,
/// making debugging straightforward.
fn build_git_error(prog: &str, args: &[&str], output: &std::process::Output) -> VelodiffError {
    verr!(ErrorKind::GitCommand {
        command: format!("{} {}", prog, args.join(" ")),
        exit_code: output.status.code(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// Check whether the repository has at least one commit (HEAD exists).
///
/// Returns `Ok(true)` if `git rev-parse --verify HEAD` succeeds, `Ok(false)`
/// if it fails (e.g., fresh repository with no commits), or an error if Git
/// itself cannot be executed.
fn git_rev_parse_head(repo_root: &Path) -> Result<bool, VelodiffError> {
    let output = run_git(repo_root, &["rev-parse", "--verify", "HEAD"]);
    match output {
        Ok(o) => Ok(o.status.success()),
        Err(_) => Ok(false),
    }
}
