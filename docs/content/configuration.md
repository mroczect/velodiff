---
title: "Configuration"
desc: "Complete reference for velodiff configuration – DiffOptions, DiffTarget, DiffFormat, filter patterns, and CLI options"
author: "mroczect"
repo_url: "https://github.com/mroczect/velodiff"
license: "GPL-3.0"
---

# Configuration

Velodiff is configured through a single struct, `DiffOptions`, when used as a library. The CLI exposes every field via long‑named flags. This page documents every available setting, its default value, and its effect on diff generation.

---

## `DiffOptions` Struct

This is the central configuration type. All fields are public; you can construct it directly or start from the `Default` implementation.

```rust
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

| Field               | Type              | Default                       | Description                                                                                                                                          |
| ------------------- | ----------------- | ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `repo_path`         | `Option<PathBuf>` | `None`                        | Path to the repository root. When `None`, velodiff auto‑detects the repository from the current working directory.                                   |
| `output_file`       | `Option<PathBuf>` | `Some(".velodiff_dist.diff")` | Relative path (from the repo root) where the diff will be written. Must be a safe relative path (no `..` components). If `None`, no file is written. |
| `diff_target`       | `DiffTarget`      | `WorkingDir`                  | Specifies what to compare. See [DiffTarget](#difftarget-enum).                                                                                       |
| `format`            | `DiffFormat`      | `Unified`                     | Output format. See [DiffFormat](#diffformat-enum).                                                                                                   |
| `include_patterns`  | `Vec<String>`     | `[]` (include all)            | Glob patterns that files must match to be included. If non‑empty, only matching files appear.                                                        |
| `exclude_patterns`  | `Vec<String>`     | `[]` (exclude none)           | Glob patterns that exclude matching files. Exclusions take precedence over inclusions.                                                               |
| `respect_gitignore` | `bool`            | `true`                        | When `true`, `.gitignore` rules (and other Git exclusion mechanisms) are respected. Untracked files ignored by Git are omitted from the diff.        |
| `detect_renames`    | `bool`            | `true`                        | When `true`, passes `-M` to `git diff` to detect renames and copies.                                                                                 |
| `context_lines`     | `usize`           | `3`                           | Number of context lines for context‑format diffs (only relevant when `format` is `Context`).                                                         |
| `binary`            | `Option<bool>`    | `None`                        | Force binary (`true`) or text (`false`) diff mode. When `None`, Git auto‑detects based on file content.                                              |

---

## `DiffTarget` Enum

```rust
pub enum DiffTarget {
    WorkingDir,
    Staged,
    Unstaged,
    Commits(String, String),
}
```

| Variant         | CLI `--target` | Description                                                                                                                          |
| --------------- | -------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `WorkingDir`    | `working`      | Compare the working tree against `HEAD`. Includes tracked modifications and untracked files not ignored by Git. This is the default. |
| `Staged`        | `staged`       | Compare the staging area against `HEAD`. Requires at least one commit in the repository.                                             |
| `Unstaged`      | `unstaged`     | Compare the working tree against the staging area (i.e., changes not yet staged).                                                    |
| `Commits(a, b)` | (library only) | Compare two arbitrary commits, branches, or tags. `a` and `b` are passed directly to `git diff`.                                     |

---

## `DiffFormat` Enum

```rust
pub enum DiffFormat {
    Unified,
    Context,
    Normal,
    Stat,
    UnifiedWithStat,
}
```

| Variant           | CLI `--format`      | Description                                                      |
| ----------------- | ------------------- | ---------------------------------------------------------------- |
| `Unified`         | `unified`           | Standard unified diff (default).                                 |
| `Context`         | `context`           | Context diff with `context_lines` lines of surrounding context.  |
| `Normal`          | `normal`            | Original (normal) diff format.                                   |
| `Stat`            | `stat`              | Only diffstat summary: files changed, insertions, and deletions. |
| `UnifiedWithStat` | `unified-with-stat` | Unified diff followed by a diffstat summary.                     |

Currently, only `Unified` is fully implemented. Other formats return the raw unified diff as a fallback. Full format support is planned for a future release.

---

## Filter Patterns (Include / Exclude)

Include and exclude patterns use **globset** syntax, which is compatible with `.gitignore` patterns but also supports brace expansion and other features.

### Include Patterns

When `include_patterns` is non‑empty, only files matching **at least one** pattern will appear in the diff. All other files (except the output file itself) are ignored.

```rust
// Only Rust source files
include_patterns: vec!["src/**.rs".into()]

// Only Markdown and YAML files
include_patterns: vec!["**.md".into(), "**.yaml".into()]
```

### Exclude Patterns

Files matching **any** exclude pattern are removed from the diff, even if they also match an include pattern.

```rust
// Exclude all test directories
exclude_patterns: vec!["**/tests/**".into()]

// Exclude generated code and log files
exclude_patterns: vec!["**/generated/**".into(), "**.log".into()]
```

### Interaction with `.gitignore`

If `respect_gitignore` is `true` (the default), Git's own exclusion rules are applied first. The include/exclude patterns then further filter the remaining files. If `respect_gitignore` is `false`, every file in the working tree is considered for diffing, subject only to the include/exclude patterns and the output file exclusion.

### Important Notes

- The output file specified by `output_file` is **always excluded** from the diff, regardless of filter patterns. This prevents the tool from capturing its own previous output.
- Invalid glob patterns are silently ignored. They do not cause the operation to fail, but they also do not match any file.
- Patterns are matched against relative paths from the repository root (e.g., `src/main.rs`, not `/absolute/path/src/main.rs`).

---

## Default Configuration

The `Default` implementation for `DiffOptions` provides sensible values that work for the most common use case: generate a unified diff of all working‑tree changes (tracked + untracked, `.gitignore` respected) and write it to `.velodiff_dist.diff`.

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

## CLI Options Mapping

Every `DiffOptions` field is exposed as a command‑line flag. The following table maps each option to its corresponding `velodiff check` or `velodiff diff` argument.

| `DiffOptions` Field | CLI Flag(s)                              | Notes                                                                |
| ------------------- | ---------------------------------------- | -------------------------------------------------------------------- |
| `repo_path`         | `--repo <PATH>`                          |                                                                      |
| `output_file`       | `--output <PATH>` (`check` only)         | Default: `.velodiff_dist.diff`. Not available for `diff` subcommand. |
| `diff_target`       | `--target <working\|staged\|unstaged>`   | Default: `working`. `Commits` is not yet exposed via CLI.            |
| `format`            | `--format <unified\|context\|...>`       | Default: `unified`.                                                  |
| `include_patterns`  | `--include <PATTERNS>` (comma‑separated) | Example: `--include 'src/**.rs,*.md'`.                               |
| `exclude_patterns`  | `--exclude <PATTERNS>` (comma‑separated) | Example: `--exclude '**/tests/**'`.                                  |
| `respect_gitignore` | `--no-gitignore` (negation flag)         | Add `--no-gitignore` to set `respect_gitignore` to `false`.          |
| `detect_renames`    | `--no-renames` (negation flag)           | Add `--no-renames` to set `detect_renames` to `false`.               |
| `context_lines`     | `--context-lines <N>`                    | Default: `3`.                                                        |
| `binary`            | `--binary <true\|false>`                 | Omit for auto‑detection.                                             |

### CLI Examples

```bash
# Full example with multiple options
velodiff check \
  --target working \
  --format unified \
  --include 'src/**.rs' \
  --exclude 'src/generated/**' \
  --output my_diff.patch \
  --repo /home/user/project

# Disable .gitignore and rename detection
velodiff diff --target staged --no-gitignore --no-renames
```

---

## Configuration File (Future)

Support for a `.velodiff.toml` configuration file is planned. When implemented, the file will be placed in the repository root and will allow setting defaults for `include_patterns`, `exclude_patterns`, `format`, and other options. CLI flags will override file settings. The `ErrorKind::Config` variant is already reserved for this purpose.

---

## Runtime Requirements

- **Git** must be installed and available in `PATH`. Velodiff invokes `git` commands internally and does not use a Git library.
- The working directory (or the path supplied via `--repo`) must be inside a Git repository. Velodiff validates this before any diff operation.
- **Unix‑only** – the tool uses `/dev/null` as the empty file reference and is not compatible with Windows in the current version.
