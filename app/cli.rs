//! # velodiff CLI
//!
//! A command-line interface for the [`velodiff`] library.
//!
//! This binary provides two subcommands:
//!
//! - **check**: Generates a diff and writes it to a file.
//! - **diff**: Generates a diff and prints it to standard output.
//!
//! All options available in [`DiffOptions`] are exposed via long-named
//! arguments, allowing configuration of the diff target, output format,
//! glob-based inclusion/exclusion filters, `.gitignore` handling, rename
//! detection, context line count, binary handling, and more.
//!
//! # Examples
//!
//! Write a diff of the working directory against HEAD to a custom file:
//!
//! ```bash
//! velodiff check --target working --output mydiff.patch
//! ```
//!
//! Display the diff of staged changes in unified format:
//!
//! ```bash
//! velodiff diff --target staged
//! ```
//!
//! Filter to only Rust source files and exclude generated code:
//!
//! ```bash
//! velodiff diff --include 'src/**.rs' --exclude '**/generated/**'
//! ```

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
use velodiff::{
    DiffFormat, DiffOptions, DiffTarget, VelodiffError, check_and_write, generate_diff,
    resolve_repo_root,
};

// ---------------------------------------------------------------------------
// Top-level CLI struct
// ---------------------------------------------------------------------------

/// Top-level command-line parser for `velodiff`.
///
/// This struct defines the program name, about text, and the two available
/// subcommands: `check` and `diff`. Invoke without arguments to see help
/// or use `help` subcommand for detailed information on each command.
#[derive(Parser)]
#[command(
    name = "velodiff",
    about = "Generate diffs of a Git repository respecting .gitignore",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

/// Available subcommands of the `velodiff` CLI.
#[derive(Subcommand)]
enum Commands {
    /// Generate a diff and write the result to a file.
    ///
    /// This is the primary command for persisting diff output. It mirrors
    /// [`check_and_write`] and produces a unified diff file (or other
    /// format) in the repository root.
    Check(CheckArgs),

    /// Generate a diff and print it directly to standard output.
    ///
    /// No file is written to disk. This is useful for piping into other
    /// tools or for quick inspection.
    Diff(DiffArgs),
}

// ---------------------------------------------------------------------------
// Argument struct for `check` command
// ---------------------------------------------------------------------------

/// Arguments for the `check` subcommand.
///
/// Every field corresponds to a setting in [`DiffOptions`]. All options
/// are optional and have sensible defaults. The default behaviour is to
/// generate a unified diff of the working directory against HEAD,
/// respecting `.gitignore`, and writing to `.velodiff_dist.diff`.
#[derive(clap::Args)]
struct CheckArgs {
    /// The comparison target.
    ///
    /// - `working`: working tree versus HEAD (default).
    /// - `staged`: staging area versus HEAD.
    /// - `unstaged`: working tree versus staging area.
    #[arg(long, value_enum, default_value_t = Target::Working)]
    target: Target,

    /// Desired output format of the diff.
    ///
    /// Available formats: `unified`, `context`, `normal`, `stat`,
    /// `unified-with-stat`. Default: `unified`.
    #[arg(long, value_enum, default_value_t = Format::Unified)]
    format: Format,

    /// Comma-separated list of glob patterns to include.
    ///
    /// If provided, only files matching at least one pattern will appear
    /// in the diff. Patterns follow `globset` syntax. Example:
    /// `--include 'src/**.rs'`.
    #[arg(long, value_delimiter = ',')]
    include: Vec<String>,

    /// Comma-separated list of glob patterns to exclude.
    ///
    /// Files matching any of these patterns will be excluded from the
    /// diff, even if they would otherwise be included. Example:
    /// `--exclude '**/tests/**'`.
    #[arg(long, value_delimiter = ',')]
    exclude: Vec<String>,

    /// If set, `.gitignore` rules will be ignored and all files (except
    /// those excluded explicitly) will be considered.
    #[arg(long)]
    no_gitignore: bool,

    /// If set, Git rename and copy detection is disabled.
    #[arg(long)]
    no_renames: bool,

    /// Number of context lines for context-format diffs.
    ///
    /// Only meaningful when `--format context` is used. Default: 3.
    #[arg(long, default_value_t = 3)]
    context_lines: usize,

    /// Explicitly treat files as binary (true) or text (false).
    ///
    /// When omitted, Git auto-detects based on file content.
    #[arg(long)]
    binary: Option<bool>,

    /// Path to the output file, relative to the repository root.
    ///
    /// The path must be a safe relative path (no traversal with `..`).
    /// Default: `.velodiff_dist.diff`.
    #[arg(long, default_value = ".velodiff_dist.diff")]
    output: PathBuf,

    /// Path to the repository root directory.
    ///
    /// If not given, the repository is detected automatically from the
    /// current working directory (by looking for a `.git` directory).
    #[arg(long)]
    repo: Option<PathBuf>,
}

// ---------------------------------------------------------------------------
// Argument struct for `diff` command
// ---------------------------------------------------------------------------

/// Arguments for the `diff` subcommand.
///
/// These are identical to [`CheckArgs`] except for the absence of the
/// `output` field, because `diff` prints to stdout instead of writing a
/// file.
#[derive(clap::Args)]
struct DiffArgs {
    /// The comparison target. See [`CheckArgs::target`].
    #[arg(long, value_enum, default_value_t = Target::Working)]
    target: Target,

    /// Desired output format. See [`CheckArgs::format`].
    #[arg(long, value_enum, default_value_t = Format::Unified)]
    format: Format,

    /// Comma-separated include glob patterns. See [`CheckArgs::include`].
    #[arg(long, value_delimiter = ',')]
    include: Vec<String>,

    /// Comma-separated exclude glob patterns. See [`CheckArgs::exclude`].
    #[arg(long, value_delimiter = ',')]
    exclude: Vec<String>,

    /// If set, ignore `.gitignore`. See [`CheckArgs::no_gitignore`].
    #[arg(long)]
    no_gitignore: bool,

    /// If set, disable rename detection. See [`CheckArgs::no_renames`].
    #[arg(long)]
    no_renames: bool,

    /// Number of context lines. See [`CheckArgs::context_lines`].
    #[arg(long, default_value_t = 3)]
    context_lines: usize,

    /// Explicit binary/text handling. See [`CheckArgs::binary`].
    #[arg(long)]
    binary: Option<bool>,

    /// Path to the repository root. See [`CheckArgs::repo`].
    #[arg(long)]
    repo: Option<PathBuf>,
}

// ---------------------------------------------------------------------------
// Value enums matching library types
// ---------------------------------------------------------------------------

/// Represents the comparison target for the diff.
///
/// This enum maps directly to [`DiffTarget`] and is used for parsing
/// command-line arguments. The possible values are:
///
/// - `working` → [`DiffTarget::WorkingDir`]
/// - `staged`  → [`DiffTarget::Staged`]
/// - `unstaged`→ [`DiffTarget::Unstaged`]
#[derive(Clone, ValueEnum)]
enum Target {
    /// Working directory vs HEAD.
    Working,
    /// Staging area vs HEAD.
    Staged,
    /// Working directory vs staging area.
    Unstaged,
}

/// Represents the output format of the diff.
///
/// Maps to [`DiffFormat`]. Supported values:
///
/// - `unified`          → [`DiffFormat::Unified`]
/// - `context`          → [`DiffFormat::Context`]
/// - `normal`           → [`DiffFormat::Normal`]
/// - `stat`             → [`DiffFormat::Stat`]
/// - `unified-with-stat`→ [`DiffFormat::UnifiedWithStat`]
#[derive(Clone, ValueEnum)]
enum Format {
    /// Standard unified diff.
    Unified,
    /// Context diff (with `n` lines of context).
    Context,
    /// Normal (original) diff format.
    Normal,
    /// Diff stat only (files changed, insertions, deletions).
    Stat,
    /// Unified diff followed by a stat summary.
    UnifiedWithStat,
}

// ---------------------------------------------------------------------------
// Conversion implementations
// ---------------------------------------------------------------------------

/// Converts a CLI target value into the library's [`DiffTarget`].
impl From<Target> for DiffTarget {
    fn from(t: Target) -> Self {
        match t {
            Target::Working => DiffTarget::WorkingDir,
            Target::Staged => DiffTarget::Staged,
            Target::Unstaged => DiffTarget::Unstaged,
        }
    }
}

/// Converts a CLI format value into the library's [`DiffFormat`].
impl From<Format> for DiffFormat {
    fn from(f: Format) -> Self {
        match f {
            Format::Unified => DiffFormat::Unified,
            Format::Context => DiffFormat::Context,
            Format::Normal => DiffFormat::Normal,
            Format::Stat => DiffFormat::Stat,
            Format::UnifiedWithStat => DiffFormat::UnifiedWithStat,
        }
    }
}

// ---------------------------------------------------------------------------
// Main entrypoint
// ---------------------------------------------------------------------------

/// Entrypoint for the `velodiff` binary.
///
/// Parses command-line arguments, dispatches to either `run_check` or
/// `run_diff`, and handles errors by printing a formatted message to
/// stderr and exiting with a non‑zero status code. The error message
/// includes the internal location (file and line) captured by the
/// library, providing clear diagnostic information.
fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Check(args) => run_check(args),
        Commands::Diff(args) => run_diff(args),
    };

    if let Err(e) = result {
        eprintln!("velodiff error: {e}");
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------------------
// Command implementations
// ---------------------------------------------------------------------------

/// Executes the `check` subcommand.
///
/// Builds a [`DiffOptions`] from the parsed arguments, calls
/// [`check_and_write`], and prints the path of the written file upon
/// success.
fn run_check(args: CheckArgs) -> Result<(), VelodiffError> {
    let opts = DiffOptions {
        repo_path: args.repo,
        output_file: Some(args.output.clone()),
        diff_target: args.target.into(),
        format: args.format.into(),
        include_patterns: args.include,
        exclude_patterns: args.exclude,
        respect_gitignore: !args.no_gitignore,
        detect_renames: !args.no_renames,
        context_lines: args.context_lines,
        binary: args.binary,
    };

    let output_path = check_and_write(&opts)?;
    println!("Diff written to {}", output_path.display());
    Ok(())
}

/// Executes the `diff` subcommand.
///
/// Builds a [`DiffOptions`] (without an output file), resolves the
/// repository root, generates the diff, and writes the result to
/// standard output. A dummy relative path is used for the internal
/// exclusion logic to ensure nothing is accidentally filtered out.
fn run_diff(args: DiffArgs) -> Result<(), VelodiffError> {
    let opts = DiffOptions {
        repo_path: args.repo,
        output_file: None, // not used for stdout
        diff_target: args.target.into(),
        format: args.format.into(),
        include_patterns: args.include,
        exclude_patterns: args.exclude,
        respect_gitignore: !args.no_gitignore,
        detect_renames: !args.no_renames,
        context_lines: args.context_lines,
        binary: args.binary,
    };

    let repo_root = resolve_repo_root(&opts)?;
    // A dummy path that will never match a real file, used to construct
    // the exclusion argument passed to `git diff`.
    let dummy_output_rel = std::path::Path::new(".velodiff_tmp_nonexistent");
    let diff_bytes = generate_diff(&opts, &repo_root, dummy_output_rel)?;

    use std::io::Write;
    std::io::stdout()
        .write_all(&diff_bytes)
        .map_err(|e| VelodiffError {
            kind: velodiff::ErrorKind::Io(e),
            location: concat!(file!(), ":", line!()),
        })?;
    Ok(())
}
