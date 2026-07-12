//! # velodiff
//!
//! A library for generating diffs of a Git repository, respecting
//! `.gitignore` and providing fine-grained control over which files are
//! included.
//!
//! The primary entry point for most users is [`check_and_write`], which
//! detects the repository root, computes a diff of all relevant changes
//! (tracked modifications plus untracked files not ignored), and writes
//! the result to a file. For lower-level access, [`generate_diff`] returns
//! the diff content as raw bytes without touching the filesystem.
//!
//! # Key Features
//!
//! * **Multiple diff targets** – working directory, staging area, unstaged
//!   changes, or arbitrary commit ranges ([`DiffTarget`]).
//! * **Flexible filtering** – include/exclude glob patterns and respect for
//!   `.gitignore`.
//! * **Path safety** – output file paths are validated to prevent directory
//!   traversal.
//! * **Detailed error reporting** – every error carries the source location
//!   (file and line) where it was created, making debugging straightforward
//!   (see [`VelodiffError`]).
//!
//! # Quick Start
//!
//! ```rust,no_run
//! use velodiff::{check_and_write, DiffOptions};
//!
//! let opts = DiffOptions::default();
//! let output_path = check_and_write(&opts)?;
//! println!("Diff written to {}", output_path.display());
//! # Ok::<(), velodiff::VelodiffError>(())
//! ```
//!
//! # Modules
//!
//! * [`core`] – high-level logic for generating and writing diffs.
//! * [`error`] – error types with automatic location tracking.
//! * [`io`] – file-writing utilities with safety checks.
//! * [`types`] – configuration enums and structs ([`DiffOptions`], etc.).

pub mod core;
pub mod error;
pub mod io;
pub mod types;

pub use core::{check_and_write, generate_diff, resolve_repo_root};
pub use error::{ErrorKind, VelodiffError};
pub use types::{DiffFormat, DiffOptions, DiffTarget};
