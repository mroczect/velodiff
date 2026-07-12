---
title: "CLI Usage"
desc: "Complete reference for the velodiff command‑line interface – subcommands, options, examples, and exit codes"
author: "mroczect"
repo_url: "https://github.com/mroczect/velodiff"
license: "GPL-3.0"
---

# CLI Usage

Velodiff ships as a single binary, `velodiff`, with two subcommands: **`check`** (writes diff to a file) and **`diff`** (prints diff to stdout). This page covers every available option, provides examples for common workflows, and explains exit codes and error handling.

---

## Global Options

The binary supports the standard `--help` and `--version` flags:

```bash
velodiff --help
velodiff --version
```

- `--help` prints detailed help for the top‑level command or any subcommand.
- `--version` prints the version number and exits immediately.

---

## Subcommand: `check`

Writes the diff to a file. If no output file is specified, the default `.velodiff_dist.diff` inside the repository root is used.

```bash
velodiff check [OPTIONS]
```

### Options

| Option            | Type                                                        | Default               | Description                                      |
| ----------------- | ----------------------------------------------------------- | --------------------- | ------------------------------------------------ |
| `--target`        | `working`, `staged`, `unstaged`                             | `working`             | Comparison target. See [Targets](#diff-targets). |
| `--format`        | `unified`, `context`, `normal`, `stat`, `unified-with-stat` | `unified`             | Output format. See [Formats](#diff-formats).     |
| `--include`       | comma‑separated globs                                       | (empty)               | Include only files matching these patterns.      |
| `--exclude`       | comma‑separated globs                                       | (empty)               | Exclude files matching these patterns.           |
| `--no-gitignore`  | flag                                                        | false                 | Ignore `.gitignore` rules.                       |
| `--no-renames`    | flag                                                        | false                 | Disable rename/copy detection.                   |
| `--context-lines` | integer                                                     | 3                     | Context lines for `context` format.              |
| `--binary`        | `true` or `false`                                           | (auto)                | Force binary or text diff.                       |
| `--output`        | path                                                        | `.velodiff_dist.diff` | Output file (relative to repo root).             |
| `--repo`          | path                                                        | (auto‑detect)         | Path to the repository root.                     |

### Examples

```bash
# Default: working directory, unified diff, output to .velodiff_dist.diff
velodiff check

# Staged changes, custom output file
velodiff check --target staged --output staged.patch

# Only Rust files, exclude tests
velodiff check --include 'src/**.rs' --exclude '**/tests/**'

# Ignore .gitignore, disable rename detection
velodiff check --no-gitignore --no-renames

# Force binary diff mode
velodiff check --binary true
```

---

## Subcommand: `diff`

Prints the diff directly to standard output. No file is written.

```bash
velodiff diff [OPTIONS]
```

The options are identical to `check` except that `--output` is not available (because the diff goes to stdout). Every other flag (`--target`, `--format`, `--include`, `--exclude`, `--no-gitignore`, `--no-renames`, `--context-lines`, `--binary`, `--repo`) works exactly as described above.

### Examples

```bash
# Display all working‑tree changes
velodiff diff

# Review staged changes before committing
velodiff diff --target staged

# Pipe to a file or another tool
velodiff diff > changes.patch
velodiff diff --target staged | delta
```

---

## Diff Targets

The `--target` flag selects what to compare.

| Value      | Enum variant | Description                                                                                                       |
| ---------- | ------------ | ----------------------------------------------------------------------------------------------------------------- |
| `working`  | `WorkingDir` | Working tree vs `HEAD` (default). Includes tracked modifications and untracked files not ignored by `.gitignore`. |
| `staged`   | `Staged`     | Staging area vs `HEAD`. Requires at least one commit.                                                             |
| `unstaged` | `Unstaged`   | Working tree vs staging area. Useful for seeing changes not yet staged.                                           |

The `Commits` variant (compare two arbitrary commits/branches) is currently only available via the library API.

---

## Diff Formats

The `--format` flag controls the output format.

| Value               | Description                                              |
| ------------------- | -------------------------------------------------------- |
| `unified`           | Standard unified diff (default).                         |
| `context`           | Context diff with `--context-lines` lines of context.    |
| `normal`            | Original diff format.                                    |
| `stat`              | Diffstat summary (files changed, insertions, deletions). |
| `unified-with-stat` | Unified diff followed by a diffstat summary.             |

Currently only `unified` is fully implemented; other formats fall back to the raw unified diff. Full format support is planned for a future release.

---

## Filter Patterns

Patterns follow `globset` syntax (similar to `.gitignore`). Multiple patterns are separated by commas. If include patterns are given, only files matching at least one of them appear. Exclude patterns take precedence.

```bash
# Only documentation files
velodiff diff --include 'docs/**.md,README.md'

# Exclude log files and build artifacts
velodiff diff --exclude '**.log,target/**'
```

Invalid patterns are silently ignored – they do not cause errors.

---

## Exit Codes

| Code | Meaning                                                                                                              |
| ---- | -------------------------------------------------------------------------------------------------------------------- |
| `0`  | Success. Diff generated or printed without errors.                                                                   |
| `1`  | Error. The exact error message is printed to stderr, including the source location (file and line) from the library. |

Error messages follow the format `[src/core.rs:87] Git command failed ...`. This gives you and the maintainers precise information about where the problem occurred.

---

## Environment

Velodiff does not read any environment variables at runtime. All configuration is passed via command‑line flags. However, the underlying `git` command may use environment variables such as `HOME`, `GIT_DIR`, and `GIT_WORK_TREE`; their standard Git behaviour applies.

---

## Shell Completion

Velodiff does not ship built‑in shell completions yet. However, because the CLI is built with `clap`, you can generate completion scripts for Bash, Zsh, Fish, and other shells using `clap_complete` or by running:

```bash
# Example for Bash (requires clap_complete installed separately)
velodiff --generate bash
```

This feature will be included in a future release. For now, you can generate completions manually if needed.

---

## Common Workflows

### Pre‑commit review

```bash
# See what you are about to commit
velodiff diff --target staged
```

### Capture all pending changes before cleaning

```bash
velodiff check --output backup.patch
```

### Integrate with CI

```bash
# In a CI pipeline, fail if the working directory has changes
velodiff check --output /dev/null
if [ $? -ne 0 ]; then
    echo "Working tree is not clean"
    exit 1
fi
```

### Diff a repository located elsewhere

```bash
velodiff diff --repo /path/to/other/project
```

---

## Troubleshooting

### `velodiff: command not found`

The binary is not in your `PATH`. Either install it globally or use the full path to the executable.

### `Not in a git repository`

The current directory (or the path given with `--repo`) is not inside a Git repository. Navigate to a Git working tree or specify a valid `--repo`.

### `No commits in repository, cannot diff`

The `--target staged` option requires at least one commit. For fresh repositories, use `--target working` to include untracked files.

### `Path traversal detected: ../somewhere`

The `--output` path contained `..` or was absolute. Provide a simple relative path inside the repository (e.g., `my_diff.patch`).

### `Git command failed`

Velodiff prints the exact Git command that failed, the exit code, and the captured stderr. Use this information to debug Git‑level issues (e.g., missing permissions, corrupted repository).

---

## See Also

- [Quick Start](quick-start.html) for a hands‑on introduction.
- [Configuration](configuration.html) for the full `DiffOptions` reference.
- [Library Usage](libary_usage.html) for using velodiff as a Rust dependency.
- [Full API Reference](full_api_reference.html) for function signatures and error types.
