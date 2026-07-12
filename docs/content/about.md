---
title: "About Velodiff"
desc: "Project philosophy, design decisions, and the story behind velodiff – a safe and focused Git diff library"
author: "mroczect"
repo_url: "https://github.com/mroczect/velodiff"
license: "GPL-3.0"
---

# About Velodiff

Velodiff is a focused Rust library and command‑line tool that generates diffs of a Git working tree while respecting `.gitignore` rules. It was created to fill a small but persistent gap in the Git ecosystem: the need for a machine‑readable, up‑to‑date diff of _all_ pending changes, including untracked files that are not ignored, without manual scripting around `git diff` and `git ls-files`.

---

## Design Philosophy

Every design decision in velodiff stems from a few core principles:

### 1. Safety First

Velodiff refuses to write output files outside the repository. Every path is validated for parent‑directory traversal (`..`) and absolute paths before any write occurs. The library contains no `unsafe` code and relies on Rust's ownership model to prevent memory errors.

### 2. Explicit Error Reporting

Every error returned by velodiff carries the exact source file and line number where it was created, inspired by the error reporting style of the Zig programming language. This means that a failure message like:

```

[src/core.rs:87] Git command failed
command: git diff --cached -- . :!.velodiff_dist.diff
exit code: 128
stderr: fatal: not a git repository ...

```

immediately tells the developer where to look, even without a stack trace.

### 3. Respect the User's Intent

Velodiff uses `git ls-files --others --exclude-standard` to discover untracked files. This means it respects `.gitignore`, `.git/info/exclude`, and any global ignore rules the user has configured. It does not second‑guess Git; it integrates with existing workflows.

### 4. Single Responsibility

Velodiff generates diffs. It does not apply patches, manage branches, or interact with remotes. This narrow scope keeps the API small, the implementation simple, and the testing surface manageable. Other tools can build on top of velodiff for higher‑level operations.

### 5. Unix‑Native, Portable Where Possible

The library uses `/dev/null` as the empty file reference, a convention that works on all Unix‑like systems. While this limits Windows compatibility for now, it keeps the code straightforward and avoids platform‑specific workarounds. A future version may add Windows support by using `NUL:` or an equivalent mechanism.

---

## Architecture

Velodiff is split into a few simple modules:

| Module    | Purpose                                                                                                 |
| --------- | ------------------------------------------------------------------------------------------------------- |
| `types`   | Configuration structs and enums (`DiffOptions`, `DiffTarget`, `DiffFormat`).                            |
| `core`    | Main logic: resolving repositories, generating diffs for tracked and untracked files, applying filters. |
| `io`      | Safe file writing and path validation utilities.                                                        |
| `error`   | Two‑layer error system (`ErrorKind` + `VelodiffError`) with automatic source location tracking.         |
| `app/cli` | Command‑line interface built with `clap`, exposing all library features as flags.                       |

The library intentionally avoids spawning threads or performing asynchronous I/O. All Git commands are run synchronously via `std::process::Command`. This simplifies reasoning about side effects and avoids pulling in a large async runtime.

---

## Why Not Just Use `git diff` Directly?

Scripting around `git diff` often requires multiple commands to cover all scenarios:

- `git diff HEAD` for tracked changes.
- `git ls-files --others --exclude-standard` to list new files.
- A loop over those files with `git diff --no-index /dev/null <file>` to simulate additions.

Velodiff encapsulates all of this in one call. It also adds:

- **Path safety validation** to prevent writing outside the repo.
- **Unified configuration** via a single `DiffOptions` struct.
- **Consistent error reporting** with location context.
- **Glob‑based filtering** that works identically for tracked and untracked files.

---

## Comparison with Similar Tools

Velodiff is not a general‑purpose diff viewer or a replacement for `git diff`. It is a narrow tool for generating _machine‑readable unified diffs_ of the entire working state, suitable for:

- CI pipelines that need to capture all pending changes.
- Code review automation that requires a full picture of the working tree.
- Backup or logging systems that record repository snapshots.

For interactive diff viewing, tools like `git diff`, `diff-so-fancy`, or `delta` are more appropriate. For patch management, `git format-patch` and `git apply` remain the standard.

---

## Future Plans

While the current version of velodiff is stable and feature‑complete for its core purpose, several enhancements are planned:

- **Patch application and validation** – the `ErrorKind::PatchApplyFailed` variant already exists, waiting for an implementation.
- **Configuration file support** – a `.velodiff.toml` file for project‑specific defaults.
- **Additional output formats** – context and stat formats, currently stubbed in `DiffFormat`.
- **Windows support** – replacing `/dev/null` with an OS‑appropriate equivalent.
- **Streaming output** – generating large diffs without holding the entire content in memory.

Contributions in any of these areas are welcome.

---

## Credits

Velodiff was created and is maintained by **mroczect**.

Special thanks to the Rust community for the excellent libraries that velodiff builds upon:

- `clap` for argument parsing.
- `globset` for glob pattern matching.
- `thiserror` for ergonomic error types.
- `tempfile` for safe temporary directories in tests.

---

## License

Velodiff is licensed under the GNU General Public License v3.0 (GPL‑3.0). See the [license page](license.html) for the full text.
