---
title: "Library Usage"
desc: "Complete guide to using velodiff as a Rust library – integration, configuration, diff generation, error handling, and advanced patterns"
author: "mroczect"
repo_url: "https://github.com/mroczect/velodiff"
license: "GPL-3.0"
---

# Library Usage

Velodiff can be embedded directly into your Rust application. This guide walks through adding the dependency, constructing a configuration, generating diffs, and handling errors. It covers every public function and type in the library, with practical examples for real-world workflows.

---

## Adding the Dependency

Include velodiff in your `Cargo.toml` as a Git dependency. The crate is not yet published on crates.io.

```toml
[dependencies]
velodiff = { git = "https://github.com/mroczect/velodiff.git", tag = "v0.1.0" }
```

For local development you may use a path dependency:

```toml
velodiff = { path = "../velodiff" }
```

Run `cargo build` to fetch and compile the library. Then import the public API in your source files.

```rust
use velodiff::{
    check_and_write, generate_diff, resolve_repo_root,
    DiffOptions, DiffTarget, DiffFormat,
    VelodiffError, ErrorKind,
};
```

---

## Core API Overview

The library exposes three main functions and a few supporting types.

| Function            | Purpose                                                                                                                                                                                                    |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `check_and_write`   | High‑level entry point. Resolves the repository root, generates a diff of all relevant changes, validates the output path, and writes the result to a file. Returns the absolute path of the written file. |
| `generate_diff`     | Generates the diff content as raw bytes (`Vec<u8>`) without any file I/O. Useful for streaming, embedding, or custom output handling.                                                                      |
| `resolve_repo_root` | Locates and validates the repository root from `DiffOptions`. Returns the absolute path.                                                                                                                   |

All functions return `Result<T, VelodiffError>`. The error type contains a kind (`ErrorKind`) and a source location (file and line) captured automatically by the internal `verr!` macro.

---

## Configuration via `DiffOptions`

Every aspect of diff generation is controlled by the `DiffOptions` struct. You can start from the `Default` implementation and override only the fields you need.

```rust
let opts = DiffOptions::default();
```

### Commonly used fields

```rust
let opts = DiffOptions {
    repo_path: Some(PathBuf::from("/path/to/repo")),
    output_file: Some(PathBuf::from("my_diff.patch")),
    diff_target: DiffTarget::Staged,
    format: DiffFormat::Unified,
    include_patterns: vec!["src/**.rs".into()],
    exclude_patterns: vec!["**/tests/**".into()],
    respect_gitignore: true,
    detect_renames: true,
    context_lines: 3,
    binary: None,
};
```

For a full field‑by‑field reference, see the [Configuration](configuration.html) page.

---

## Basic Examples

### 1. Generate and write a default diff

```rust
use velodiff::{check_and_write, DiffOptions};

fn main() -> Result<(), velodiff::VelodiffError> {
    let opts = DiffOptions::default();
    let output_path = check_and_write(&opts)?;
    println!("Diff written to {}", output_path.display());
    Ok(())
}
```

This auto‑detects the repository root, compares the working tree against `HEAD`, and writes the unified diff to `.velodiff_dist.diff`.

### 2. Diff staging area

```rust
use velodiff::{check_and_write, DiffOptions, DiffTarget};

let opts = DiffOptions {
    diff_target: DiffTarget::Staged,
    output_file: Some(PathBuf::from("staged.patch")),
    ..Default::default()
};
let path = check_and_write(&opts)?;
```

### 3. Compare two arbitrary commits

```rust
use velodiff::{check_and_write, DiffOptions, DiffTarget};

let opts = DiffOptions {
    diff_target: DiffTarget::Commits(
        "abc1234".into(),  // from
        "def5678".into(),  // to
    ),
    ..Default::default()
};
let path = check_and_write(&opts)?;
```

The `Commits` variant accepts any string that `git diff` understands: commit hashes, branch names, or tag names.

---

## Filtering Files

Include and exclude patterns use `globset` syntax. They are applied after Git's own ignore rules (when `respect_gitignore` is `true`).

### Include only certain files

When `include_patterns` is non‑empty, only files matching at least one pattern appear in the diff.

```rust
let opts = DiffOptions {
    include_patterns: vec![
        "src/**.rs".into(),
        "Cargo.toml".into(),
    ],
    ..Default::default()
};
```

### Exclude unwanted files

Exclusions take precedence over inclusions. The output file is always excluded automatically.

```rust
let opts = DiffOptions {
    exclude_patterns: vec![
        "**/generated/**".into(),
        "*.log".into(),
    ],
    ..Default::default()
};
```

### Combining include and exclude

```rust
let opts = DiffOptions {
    include_patterns: vec!["docs/**.md".into()],
    exclude_patterns: vec!["docs/internal/**".into()],
    ..Default::default()
};
```

Invalid glob patterns are silently ignored; they do not cause errors.

---

## Working Without a File (In‑Memory Diff)

Use `generate_diff` when you need the diff bytes in memory rather than on disk.

```rust
use velodiff::{generate_diff, resolve_repo_root, DiffOptions};

let opts = DiffOptions::default();
let repo_root = resolve_repo_root(&opts)?;
// The second argument is a relative path that will be excluded from the diff.
// Since we are not writing a file, pass a dummy name that does not exist.
let dummy = std::path::Path::new(".velodiff_tmp_nonexistent");
let diff_bytes = generate_diff(&opts, &repo_root, dummy)?;

// Now use diff_bytes: send over network, store in a database, etc.
std::fs::write("/tmp/debug.patch", &diff_bytes).ok();
```

Note that `generate_diff` requires the repository root and the relative path of the output file (used for exclusion). If you are not writing a file, use a path that does not match any real file.

---

## Error Handling

Every function returns `Result<T, VelodiffError>`. The error type carries:

- `kind: ErrorKind` – the specific error variant (e.g., `NotGitRepo`, `GitCommand`, `PathTraversal`).
- `location: &'static str` – the file and line where the error originated (e.g., `"src/core.rs:87"`).

### Displaying errors

The `Display` implementation prints both:

```
[src/core.rs:87] Git command failed
  command: git diff --cached -- . :!.velodiff_dist.diff
  exit code: 128
  stderr: fatal: not a git repository ...
```

### Matching on error kind

```rust
match check_and_write(&opts) {
    Ok(path) => println!("Success: {}", path.display()),
    Err(e) => match e.kind {
        ErrorKind::NotGitRepo => eprintln!("Not in a git repository."),
        ErrorKind::NoCommits => eprintln!("Repository has no commits yet."),
        ErrorKind::PathTraversal(ref p) => eprintln!("Unsafe path: {}", p.display()),
        _ => eprintln!("{}", e),
    },
}
```

### Creating errors with location (for library consumers)

You can use the `verr!` macro to create `VelodiffError` values that capture your own call site. This is useful if you are wrapping velodiff's functions.

```rust
use velodiff::verr;
use velodiff::error::ErrorKind;

fn my_custom_check(opts: &DiffOptions) -> Result<(), velodiff::VelodiffError> {
    if some_bad_condition {
        return Err(verr!(ErrorKind::NotGitRepo));
    }
    check_and_write(opts)?;
    Ok(())
}
```

---

## Utility Functions

### Resolving the repository root

`resolve_repo_root` returns the absolute path of the repository root, performing validation if a specific path was given.

```rust
let repo_root = resolve_repo_root(&opts)?;
println!("Repository root: {}", repo_root.display());
```

### Path safety validation

The `io` module provides `is_safe_relative` to check whether a path is relative and does not contain `..` components.

```rust
use velodiff::io::is_safe_relative;

assert!(is_safe_relative(Path::new("output.diff")));
assert!(!is_safe_relative(Path::new("../escape.diff")));
```

---

## Integration Patterns

### CI/CD pipeline

```rust
let opts = DiffOptions::default();
let output = check_and_write(&opts)?;
// Upload `output` as a build artifact, or fail if diff is not empty:
if std::fs::metadata(&output)?.len() > 0 {
    eprintln!("Working tree has uncommitted changes.");
    std::process::exit(1);
}
```

### Pre‑commit hook

```rust
let opts = DiffOptions {
    diff_target: DiffTarget::Staged,
    output_file: None,  // no file, just check
    ..Default::default()
};
let repo_root = resolve_repo_root(&opts)?;
let diff = generate_diff(&opts, &repo_root, Path::new("dummy"))?;
if diff.is_empty() {
    println!("Nothing to commit.");
} else {
    println!("Changes staged:\n{}", String::from_utf8_lossy(&diff));
}
```

### Backup current state before risky operation

```rust
let opts = DiffOptions {
    output_file: Some(PathBuf::from(format!("backup_{}.patch", timestamp()))),
    ..Default::default()
};
check_and_write(&opts)?;
```

---

## Thread Safety

Velodiff does not perform any internal locking or spawning of threads. All functions run synchronously and only call external processes (`git`) via `std::process::Command`. As a result, `DiffOptions` and all public types can be shared between threads using `Arc` if needed. However, running concurrent diff operations on the same repository may lead to race conditions in the Git working tree – velodiff does not serialise these accesses.

---

## Performance Considerations

- Velodiff invokes `git` subprocesses for the actual diff computation. The overhead is dominated by Git's own performance.
- For large repositories, consider limiting the diff scope with `include_patterns` to reduce the amount of data processed.
- The library buffers the entire diff in memory before writing to disk. For exceptionally large diffs, use `generate_diff` and stream the bytes yourself.

---

## Next Steps

- See the [Full API Reference](full_api_reference.html) for a detailed description of every function, struct, and enum.
- Consult the [Configuration](configuration.html) page for the complete field reference.
- Read the [CLI Usage](cli_usage.html) if you are also interested in the command‑line tool.
