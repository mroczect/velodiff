---
title: "Quick Start"
desc: "Get started with velodiff in minutes – library and CLI examples covering the most common use cases"
author: "mroczect"
repo_url: "https://github.com/mroczect/velodiff"
license: "GPL-3.0"
---

# Quick Start

This guide walks you through the essential steps for using **velodiff**, both as a Rust library and as a command-line tool. By the end you will be able to generate diffs of all pending changes in any Git repository.

---

## Prerequisites

- **Git** must be installed and available in your `PATH`.
- For the **library**: Rust toolchain (edition 2021 or later) and a project using Cargo.
- For the **CLI**: Linux or macOS. The binary uses `/dev/null` internally and is tested on Unix-like systems.

---

## Library Quick Start

### 1. Add the Dependency

Add velodiff to your `Cargo.toml`. The library is not yet published on crates.io, so use a Git dependency:

```toml
[dependencies]
velodiff = { git = "https://github.com/mroczect/velodiff.git", tag = "v0.1.0" }
```

For local development you may use a path dependency:

```toml
velodiff = { path = "../velodiff" }
```

### 2. Generate a Default Diff

The simplest way to get a diff is to call `check_and_write` with default options. It will auto-detect the repository root, produce a unified diff of all working-tree changes (tracked modifications and untracked files not ignored by `.gitignore`), and write the result to `.velodiff_dist.diff`.

```rust
use velodiff::{check_and_write, DiffOptions};

fn main() -> Result<(), velodiff::VelodiffError> {
    let opts = DiffOptions::default();
    let output_path = check_and_write(&opts)?;
    println!("Diff written to {}", output_path.display());
    Ok(())
}
```

### 3. Customise the Diff

Use the `DiffOptions` struct to control the diff target, filters, and more.

```rust
use velodiff::{check_and_write, DiffOptions, DiffTarget};

let opts = DiffOptions {
    diff_target: DiffTarget::Staged,         // staging area vs HEAD
    include_patterns: vec!["src/**.rs".into()],
    exclude_patterns: vec!["**/tests/**".into()],
    output_file: Some(std::path::PathBuf::from("staged_rust.patch")),
    ..Default::default()
};
let path = check_and_write(&opts)?;
```

### 4. Get Diff as Raw Bytes (No File Write)

If you need the diff content in memory instead of writing it to disk, use `generate_diff`.

```rust
use velodiff::{generate_diff, resolve_repo_root, DiffOptions};

let opts = DiffOptions::default();
let repo_root = resolve_repo_root(&opts)?;
// The second argument is a relative path to exclude from the diff.
// Use a dummy name if you are not writing an output file.
let diff_bytes = generate_diff(&opts, &repo_root, std::path::Path::new(".velodiff_tmp"))?;
// Process `diff_bytes` (for example, send it over the network).
```

---

## CLI Quick Start

### Installation

If you have not yet installed the CLI, follow the instructions on the [Installation](installation.html) page. After installation the `velodiff` command should be available:

```bash
velodiff --version
```

### Basic Commands

```bash
# Write a diff of the working directory to the default output file
velodiff check

# Print the diff directly to stdout
velodiff diff
```

### Choosing a Diff Target

The `--target` flag selects what to compare.

```bash
velodiff check --target working    # working tree vs HEAD (default)
velodiff check --target staged     # staging area vs HEAD
velodiff check --target unstaged   # working tree vs staging area
```

### Filtering Files

Include or exclude files with glob patterns. Multiple patterns are separated by commas.

```bash
# Only Rust source files
velodiff diff --include 'src/**.rs'

# Exclude all Markdown files and everything under tests/
velodiff diff --exclude '**.md,**/tests/**'

# Combine include and exclude
velodiff diff --include 'src/**' --exclude 'src/generated/**'
```

### Additional Options

| Flag                  | Description                                          |
| --------------------- | ---------------------------------------------------- |
| `--output <PATH>`     | Write to a custom file (relative to repo root).      |
| `--repo <PATH>`       | Specify the repository root (otherwise auto-detect). |
| `--no-gitignore`      | Ignore `.gitignore` rules and include all files.     |
| `--no-renames`        | Disable rename and copy detection.                   |
| `--binary true/false` | Force binary or text diff mode.                      |
| `--context-lines <N>` | Context lines for context format (future use).       |

Example:

```bash
velodiff check --repo ~/projects/myapp --output changes.patch --no-gitignore
```

---

## Common Workflows

### Review what you are about to commit

```bash
velodiff diff --target staged
```

### See all changes since the last commit, including new files

```bash
velodiff diff
```

### Export a patch of only the documentation changes

```bash
velodiff check --include 'docs/**' --output doc-changes.patch
```

### Integrate into a CI pipeline (library example)

```rust
let opts = DiffOptions {
    output_file: Some(PathBuf::from("ci_diff.patch")),
    ..Default::default()
};
check_and_write(&opts)?;
// Publish `ci_diff.patch` as a build artifact.
```

---

## Next Steps

- Read the [Configuration](configuration.html) reference for a detailed description of every `DiffOptions` field.
- Explore the [Library Usage](libary_usage.html) guide for advanced patterns like custom filters and commit-range diffs.
- See the [CLI Usage](cli_usage.html) page for a complete command reference.
- Refer to the [Full API Reference](full_api_reference.html) for function signatures and error types.

For troubleshooting, check the [Installation](installation.html) page or open an issue on the [GitHub repository](https://github.com/mroczect/velodiff).
