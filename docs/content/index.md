---
title: "Velodiff – Safe Git Diff Generator"
desc: "Velodiff is a Rust library and CLI tool for generating git diffs that respect .gitignore, with strong safety guarantees and detailed error reporting."
author: "mroczect"
repo_url: "https://github.com/mroczect/velodiff"
license: "GPL-3.0"
---

# Velodiff

**A fast, safe, and configurable Git diff generator with `.gitignore` support.**

Velodiff produces unified diffs of changes in a Git working tree relative to the last commit (or any reference). It is available both as a **Rust library** and as a **standalone command-line tool**.

---

## Why Velodiff?

- **Respects `.gitignore`** – only files that Git would track are included; ignored files are automatically excluded.
- **Multiple diff targets** – compare the working directory, staging area, unstaged changes, or any two commits.
- **Flexible filtering** – include or exclude files with glob patterns (e.g., `src/**.rs`).
- **Safe by default** – output paths are validated to prevent directory traversal; no file can be written outside the repository.
- **Detailed error reporting** – every error carries the exact source file and line number where it occurred, inspired by the Zig programming language.
- **Zero unsafe code** – the entire codebase is pure safe Rust.
- **No commits required** – works even in freshly initialized repositories with no history.
- **Unix-native** – uses `/dev/null` as the empty reference for new files.
- **Dual distribution** – use it as a dependency in your Rust project, or install the pre‑compiled binary.

---

## Quick Start

### Library

Add the dependency to your `Cargo.toml`:

```toml
[dependencies]
velodiff = { git = "https://github.com/mroczect/velodiff.git", tag = "v0.1.0" }
```

Generate a diff with default settings:

```rust
use velodiff::{check_and_write, DiffOptions};

fn main() -> Result<(), velodiff::VelodiffError> {
    let opts = DiffOptions::default();
    let output_path = check_and_write(&opts)?;
    println!("Diff written to {}", output_path.display());
    Ok(())
}
```

### CLI

```bash
velodiff check                           # write diff to .velodiff_dist.diff
velodiff diff --target staged            # print staged changes to stdout
velodiff diff --include 'src/**.rs'      # only Rust source files
```

---

## Feature Overview

| Feature                   | Description                                        |
| ------------------------- | -------------------------------------------------- |
| `WorkingDir` diff         | Shows tracked modifications and untracked files.   |
| `Staged` diff             | Compare staging area against HEAD.                 |
| `Unstaged` diff           | Compare working tree against the index.            |
| `Commits(a, b)` diff      | Compare two arbitrary commits, branches, or tags.  |
| Include/exclude globs     | Fine‑grained control over which files appear.      |
| `.gitignore` integration  | Uses `git ls-files --exclude-standard` internally. |
| Path traversal prevention | Output file path is validated before any write.    |
| Error location tracking   | `[src/core.rs:42]` appears in every error message. |
| Rename detection          | Passes `-M` to `git diff` when enabled.            |
| Binary handling           | Can force binary or text mode.                     |

---

## Documentation

- **[Installation](installation.html)** – how to install the library and CLI.
- **[Quick Start](quick-start.html)** – a step‑by‑step guide for first time users.
- **[Configuration](configuration.html)** – full reference of `DiffOptions` and its fields.
- **[Library Usage](libary_usage.html)** – examples and patterns for using velodiff as a dependency.
- **[CLI Usage](cli_usage.html)** – complete command‑line reference.
- **[Full API Reference](full_api_reference.html)** – detailed documentation of every public function and type.
- **[About](about.html)** – project philosophy and design decisions.
- **[License](license.html)** – GPL‑3.0 terms.

---

## Project Status

Velodiff is in **active development**. The core diff generation is stable and tested. Future releases may add:

- Patch application and validation.
- Configuration file support (`.velodiff.toml`).
- More output formats (context, stat, etc.).
- Windows support (currently Unix-only due to `/dev/null` dependency).

---

## License

Velodiff is free software licensed under the **GNU General Public License v3.0 (GPL‑3.0)**.  
You can use, modify, and distribute it under the terms of that license. See the [license page](license.html) for the full text.

---

## Contributing

Bug reports and pull requests are welcome on the [GitHub repository](https://github.com/mroczect/velodiff). Please make sure your code passes the existing test suite before submitting a PR.

---

## Author

Developed and maintained by **mroczect**.

- Repository: [https://github.com/mroczect/velodiff](https://github.com/mroczect/velodiff)
- Documentation: [https://mroczect.github.io/velodiff/](https://mroczect.github.io/velodiff/)
