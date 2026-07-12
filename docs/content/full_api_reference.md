---
title: "Full API Reference"
desc: "Comprehensive reference for every public type, function, macro, and module in the velodiff library"
author: "mroczect"
repo_url: "https://github.com/mroczect/velodiff"
license: "GPL-3.0"
---

# Full API Reference

This document describes every public item in the `velodiff` library. It is generated from the source code and covers modules, types, functions, macros, and error handling. For usage guides and configuration details, refer to the other documentation pages.

---

## Modules

The library exposes the following modules. Their public contents are re‑exported at the crate root for convenience.

### `core`

High‑level logic for diff generation and writing. Contains `check_and_write`, `generate_diff`, and `resolve_repo_root`.

### `error`

Error types and the `verr!` macro. Contains `ErrorKind` and `VelodiffError`.

### `io`

Safe file writing and path validation utilities. Contains `write_diff_file` and `is_safe_relative`.

### `types`

Configuration types. Contains `DiffOptions`, `DiffTarget`, `DiffFormat`.

---

## Re‑exported Items

All public items are also available directly from the crate root.

```rust
pub use core::{check_and_write, generate_diff, resolve_repo_root};
pub use error::{ErrorKind, VelodiffError};
pub use types::{DiffFormat, DiffOptions, DiffTarget};
```

---

## Types

### `DiffTarget`

Specifies what to compare when generating a diff.

```rust
#[derive(Debug, Clone)]
pub enum DiffTarget {
    WorkingDir,
    Staged,
    Unstaged,
    Commits(String, String),
}
```

| Variant         | Description                                                                                      |
| --------------- | ------------------------------------------------------------------------------------------------ |
| `WorkingDir`    | Compare the working tree against `HEAD`.                                                         |
| `Staged`        | Compare the staging area against `HEAD`. Requires at least one commit.                           |
| `Unstaged`      | Compare the working tree against the staging area.                                               |
| `Commits(a, b)` | Compare two arbitrary commits, branches, or tags. `a` and `b` are passed directly to `git diff`. |

---

### `DiffFormat`

Controls the output format of the diff.

```rust
#[derive(Debug, Clone)]
pub enum DiffFormat {
    Unified,
    Context,
    Normal,
    Stat,
    UnifiedWithStat,
}
```

| Variant           | Description                                                   |
| ----------------- | ------------------------------------------------------------- |
| `Unified`         | Standard unified diff (default).                              |
| `Context`         | Context diff with `context_lines` lines of context.           |
| `Normal`          | Original (normal) diff format.                                |
| `Stat`            | Diffstat summary only (files changed, insertions, deletions). |
| `UnifiedWithStat` | Unified diff followed by a diffstat summary.                  |

> Currently only `Unified` is fully implemented. Other formats fall back to raw unified diff.

---

### `DiffOptions`

Full configuration for a diff operation. All fields are public and can be constructed directly or via `Default`.

```rust
#[derive(Debug, Clone)]
pub struct DiffOptions {
    pub repo_path: Option<PathBuf>,
    pub output_file: Option<PathBuf>,
    pub diff_target: DiffTarget,
    pub format: DiffFormat,
    pub include_patterns: Vec<String>,
    pub exclude_patterns: Vec<String>,
    pub respect_gitignore: bool,
    pub detect_renames: bool,
    pub context_lines: usize,
    pub binary: Option<bool>,
}
```

| Field               | Type              | Default                       | Description                                                                         |
| ------------------- | ----------------- | ----------------------------- | ----------------------------------------------------------------------------------- |
| `repo_path`         | `Option<PathBuf>` | `None`                        | Path to the repository root. Auto‑detected if `None`.                               |
| `output_file`       | `Option<PathBuf>` | `Some(".velodiff_dist.diff")` | Relative path for output file. Must be safe (no `..`).                              |
| `diff_target`       | `DiffTarget`      | `WorkingDir`                  | What to compare.                                                                    |
| `format`            | `DiffFormat`      | `Unified`                     | Desired output format.                                                              |
| `include_patterns`  | `Vec<String>`     | `[]`                          | Glob patterns to include. Empty means all files.                                    |
| `exclude_patterns`  | `Vec<String>`     | `[]`                          | Glob patterns to exclude. Takes precedence over includes.                           |
| `respect_gitignore` | `bool`            | `true`                        | Follow `.gitignore` rules when listing untracked files.                             |
| `detect_renames`    | `bool`            | `true`                        | Enable Git rename/copy detection (`-M`).                                            |
| `context_lines`     | `usize`           | `3`                           | Number of context lines for context format.                                         |
| `binary`            | `Option<bool>`    | `None`                        | Force binary (`Some(true)`) or text (`Some(false)`) diff. `None` means auto‑detect. |

`Default` implementation:

```rust
impl Default for DiffOptions {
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
```

---

## Functions

### `check_and_write`

High‑level entry point. Resolves the repository root, generates a diff, and writes it to a file.

```rust
pub fn check_and_write(options: &DiffOptions) -> Result<PathBuf, VelodiffError>
```

**Parameters:**

- `options`: Reference to a `DiffOptions` struct that configures the diff.

**Returns:**

- `Ok(PathBuf)` – the absolute path of the written file.
- `Err(VelodiffError)` – if the repository cannot be found, the output path is unsafe, a Git command fails, or the file cannot be written.

**Safety and validation:**

- The output path is validated against `PathTraversal` before any write occurs.
- If `output_file` is `None`, it defaults to `.velodiff_dist.diff`.

**Example:**

```rust
use velodiff::{check_and_write, DiffOptions};

let opts = DiffOptions::default();
let output_path = check_and_write(&opts)?;
println!("Diff written to {}", output_path.display());
```

---

### `generate_diff`

Generates the diff content as raw bytes without writing to disk.

```rust
pub fn generate_diff(
    options: &DiffOptions,
    repo_root: &Path,
    output_rel: &Path,
) -> Result<Vec<u8>, VelodiffError>
```

**Parameters:**

- `options`: Diff configuration.
- `repo_root`: Absolute path to the repository root (usually obtained from `resolve_repo_root`).
- `output_rel`: Relative path of the output file (used to exclude itself from the diff). Use a dummy non‑existent path if not writing a file.

**Returns:**

- `Ok(Vec<u8>)` – the diff content as raw bytes (typically unified diff text).
- `Err(VelodiffError)` – if any Git command fails or configuration is invalid.

**Example:**

```rust
use velodiff::{generate_diff, resolve_repo_root, DiffOptions};

let opts = DiffOptions::default();
let root = resolve_repo_root(&opts)?;
let diff = generate_diff(&opts, &root, Path::new("dummy"))?;
std::fs::write("/tmp/my.patch", &diff)?;
```

---

### `resolve_repo_root`

Locates and validates the repository root.

```rust
pub fn resolve_repo_root(options: &DiffOptions) -> Result<PathBuf, VelodiffError>
```

**Parameters:**

- `options`: Diff configuration. If `repo_path` is set, it is validated with `git rev-parse --git-dir`. Otherwise, auto‑detects from the current directory.

**Returns:**

- `Ok(PathBuf)` – absolute path to the repository root.
- `Err(VelodiffError)` – `NotGitRepoPath` if the provided path is invalid, or `NotGitRepo` if auto‑detection fails.

**Example:**

```rust
let root = velodiff::resolve_repo_root(&opts)?;
println!("Repository root: {}", root.display());
```

---

## I/O Module

### `write_diff_file`

Writes diff content to a file inside the repository root after validating the path.

```rust
pub fn write_diff_file(
    repo_root: &Path,
    output_filename: &Path,
    diff_content: &[u8],
) -> Result<PathBuf, VelodiffError>
```

**Parameters:**

- `repo_root`: Absolute path to the repository root.
- `output_filename`: Relative path (from `repo_root`) for the output file. Must be safe.
- `diff_content`: The bytes to write.

**Returns:**

- `Ok(PathBuf)` – the absolute path of the written file.
- `Err(VelodiffError)` – `UnsafeOutputPath` if the path is not safe, or an `Io` error on write failure.

---

### `is_safe_relative`

Checks whether a path is safe for use as a relative output path (no `..` and not absolute).

```rust
pub fn is_safe_relative(path: &Path) -> bool
```

**Parameters:**

- `path`: The path to validate.

**Returns:**

- `true` if the path is relative and contains no `..` components.

**Example:**

```rust
use velodiff::io::is_safe_relative;

assert!(is_safe_relative(Path::new("output.diff")));
assert!(!is_safe_relative(Path::new("../escape.diff")));
```

---

## Error Handling

### `ErrorKind`

Enum of all possible error variants.

```rust
#[derive(Error, Debug)]
pub enum ErrorKind {
    Io(#[from] std::io::Error),
    NotGitRepo,
    PathTraversal(PathBuf),
    UnsafeOutputPath(PathBuf),
    GitCommand { command: String, exit_code: Option<i32>, stderr: String },
    GitOutputUtf8 { command: String, source: std::string::FromUtf8Error },
    PathError { file: PathBuf, message: String },
    NotGitRepoPath(PathBuf),
    Glob(#[from] globset::Error),
    PatchApplyFailed { stderr: String },
    NoCommits,
    UnknownDiffTarget,
}
```

| Variant             | Description                                                                                  |
| ------------------- | -------------------------------------------------------------------------------------------- |
| `Io`                | Wraps a `std::io::Error`.                                                                    |
| `NotGitRepo`        | Current directory is not a Git repository.                                                   |
| `PathTraversal`     | Output path contains `..` or is absolute.                                                    |
| `UnsafeOutputPath`  | Output path fails `is_safe_relative`.                                                        |
| `GitCommand`        | Git process returned a non‑zero exit code. Contains the full command, exit code, and stderr. |
| `GitOutputUtf8`     | Git output contained invalid UTF‑8.                                                          |
| `PathError`         | Generic path‑related error with a message.                                                   |
| `NotGitRepoPath`    | User‑supplied path is not a Git repository.                                                  |
| `Glob`              | Invalid glob pattern (from `globset`).                                                       |
| `PatchApplyFailed`  | (Future) Patch apply error.                                                                  |
| `NoCommits`         | Repository has no commits; required for staged/commit diffs.                                 |
| `UnknownDiffTarget` | Internal error for unexpected diff targets.                                                  |

---

### `VelodiffError`

Primary error type that wraps an `ErrorKind` with a source location.

```rust
#[derive(Debug)]
pub struct VelodiffError {
    pub kind: ErrorKind,
    pub location: &'static str,
}
```

**Fields:**

- `kind`: The specific error variant.
- `location`: File and line where the error was created (e.g., `"src/core.rs:42"`).

**Display format:**

```
[src/core.rs:42] Not in a git repository
```

`Display` and `Error` traits are implemented. The source of the error is `self.kind` for chain inspection.

---

### `verr!` Macro

Constructs a `VelodiffError` while capturing the source location automatically.

```rust
macro_rules! verr {
    ($kind:expr) => {
        VelodiffError {
            kind: $kind,
            location: concat!(file!(), ":", line!()),
        }
    };
}
```

**Usage:**

```rust
use velodiff::verr;
use velodiff::error::ErrorKind;

return Err(verr!(ErrorKind::NotGitRepo));
```

The `From<ErrorKind>` implementation also uses `verr!`, but the location will be the conversion call site, not the original. Prefer `verr!` directly for precise tracking.

---

## Internal Helpers (Private, but Documented for Understanding)

These functions are not part of the public API, but are essential to the library's operation. They are listed here to help contributors and advanced users understand the diff generation pipeline.

### Git Command Execution

- `run_git(repo, args)`: Runs a `git` command inside a repository using `-C`. Returns `Output` or a detailed `GitCommand` error.
- `run_git_in_dir(dir, args)`: Runs a `git` command with `dir` as the current directory, ensuring relative paths in diff output.
- `run_git_cwd(args)`: Runs a `git` command in the process's current working directory. Used for repository detection.
- `build_git_error(prog, args, output)`: Constructs a `GitCommand` error from a failed `Output`.

### Diff Dispatch

- `diff_working`, `diff_staged`, `diff_unstaged`, `diff_commits`: Internal dispatchers for each `DiffTarget` variant.
- `tracked_diff`: Builds the `git diff HEAD` command with optional rename, binary flags, and path exclusion.
- `untracked_diff`: Runs `git ls-files --others --exclude-standard` and then `git diff --no-index /dev/null <file>` for each untracked file, respecting filters.

### Filtering

- `apply_filters(file, opts)`: Returns `true` if the file passes the include/exclude glob patterns. Invalid patterns are silently ignored.

### Formatting

- `format_diff(raw, opts)`: Currently returns the raw bytes unchanged for all formats. Future releases may add actual format conversion.

### Head Detection

- `git_rev_parse_head(repo_root)`: Returns `Ok(true)` if `HEAD` exists, `Ok(false)` if the repository has no commits yet.

---

## Filter Patterns

Include and exclude patterns use the `globset` crate syntax. Patterns are matched against relative paths from the repository root.

- If `include_patterns` is non‑empty, a file must match at least one pattern.
- If `exclude_patterns` is non‑empty, a file must not match any pattern.
- Exclude takes precedence over include.
- Invalid patterns are silently ignored (they do not cause an error).

---

## Safety and Validation

- **Path traversal prevention:** The output file path is checked for `..` and absolute paths in `check_and_write` and `write_diff_file`.
- **No unsafe code:** The entire library uses only safe Rust.
- **Command safety:** Git commands are invoked with fixed argument lists; user‑supplied strings (like commit hashes) are passed as separate arguments, not interpolated into a shell command.

---

## Thread Safety

The library does not spawn threads or share mutable state. `DiffOptions` and all public types implement `Send` and `Sync` (through their contained types). You can safely share them across threads with `Arc`. However, simultaneous diff operations on the same repository may lead to race conditions in the filesystem; the library does not perform any locking.

---

## Versioning

The library follows Semantic Versioning. The current version is **0.1.0**. The public API may change in minor versions until 1.0.0 is reached.

---

## See Also

- [Library Usage](libary_usage.html) for real‑world examples and integration patterns.
- [Configuration](configuration.html) for a field‑by‑field guide to `DiffOptions`.
- [CLI Usage](cli_usage.html) for the command‑line interface reference.
- [Quick Start](quick-start.html) for a hands‑on introduction.
