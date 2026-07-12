---
title: "Installation"
desc: "Complete guide to installing velodiff – as a Rust library, as a pre‑built CLI binary, or by building from source"
author: "mroczect"
repo_url: "https://github.com/mroczect/velodiff"
license: "GPL-3.0"
---

# Installation

Velodiff can be used as a **Rust library** (via Git dependency) or as a **command‑line tool** (via pre‑built binaries or building from source). This guide covers every supported installation method.

---

## Prerequisites

- **Git** – required both at runtime (velodiff invokes Git commands) and for cloning the repository if you build from source.
- **Rust toolchain** (edition 2021 or later) – only needed if you plan to use the library in your own Rust project or build the binary from source. Install via [rustup](https://rustup.rs).
- **Linux or macOS** – the CLI uses `/dev/null` internally and is tested on Unix‑like systems. Windows is not currently supported.

---

## 1. Library (Rust dependency)

Add velodiff to your `Cargo.toml` as a Git dependency. The library is not published on crates.io yet.

```toml
[dependencies]
velodiff = { git = "https://github.com/mroczect/velodiff.git", tag = "v0.1.0" }
```

Use a specific commit if you prefer:

```toml
velodiff = { git = "https://github.com/mroczect/velodiff.git", rev = "abc123" }
```

For local development, a path dependency is also supported:

```toml
velodiff = { path = "../velodiff" }
```

After adding the dependency, run `cargo build` and import the crate in your code:

```rust
use velodiff::{check_and_write, DiffOptions};
```

---

## 2. CLI binary

Pre‑built binaries are available for several platforms. They are published as part of GitHub Releases for tags that start with `cli-v` (e.g., `cli-v0.1.0`).

### 2.1 Quick install via installer script

The easiest way to obtain the `velodiff` binary is to use the provided shell script. It automatically detects your operating system and architecture, downloads the correct archive, and copies the binary to a directory in your `PATH`.

```bash
curl -fsSL https://raw.githubusercontent.com/mroczect/velodiff/master/installer.sh | bash
```

The script installs `velodiff` into `/usr/local/bin` by default. You can customise the directory and release tag.

| Option       | Description                                                                                                   |
| ------------ | ------------------------------------------------------------------------------------------------------------- |
| `--tag TAG`  | Install a specific release tag (for example `cli-v0.1.0`). Defaults to the latest release.                    |
| `--dir PATH` | Install into `PATH` (default: `/usr/local/bin`). Can also be set with the environment variable `INSTALL_DIR`. |
| `--debug`    | Enable verbose output showing HTTP status codes, extracted files, and other diagnostic information.           |
| `--help`     | Print usage information.                                                                                      |

**Examples:**

```bash
# Install the latest release to a custom location
bash installer.sh --dir ~/.local/bin

# Install a specific version with debug output
bash installer.sh --tag cli-v0.1.0 --debug
```

### 2.2 Manual download from GitHub Releases

If you prefer not to run the installer script, you can download the archive directly from the [Releases](https://github.com/mroczect/velodiff/releases) page.

#### Available archives

| Platform            | Archive name                    |
| ------------------- | ------------------------------- |
| Linux x86_64        | `velodiff-x86_64-linux.tar.gz`  |
| Linux i686          | `velodiff-i686-linux.tar.gz`    |
| Linux ARM64         | `velodiff-aarch64-linux.tar.gz` |
| Linux ARMv7         | `velodiff-armv7-linux.tar.gz`   |
| macOS x86_64        | `velodiff-x86_64-macos.tar.gz`  |
| macOS Apple Silicon | `velodiff-aarch64-macos.tar.gz` |

Each archive contains a single statically‑linked executable named `velodiff`.

#### Step‑by‑step (Linux x86_64 example)

```bash
# Download a specific release (replace cli-v0.1.0 with the desired tag)
curl -LO https://github.com/mroczect/velodiff/releases/download/cli-v0.1.0/velodiff-x86_64-linux.tar.gz

# Extract the binary
tar -xzf velodiff-x86_64-linux.tar.gz

# Install to /usr/local/bin (requires sudo)
sudo install -m 755 velodiff /usr/local/bin/

# Verify the installation
velodiff --version
```

#### Integrity verification

Every release includes a `SHA256SUMS` file. You can use it to verify that the archive has not been corrupted or tampered with.

```bash
# Download checksums for the specific release
curl -LO https://github.com/mroczect/velodiff/releases/download/cli-v0.1.0/SHA256SUMS

# Compare with the downloaded archive
sha256sum -c SHA256SUMS 2>&1 | grep velodiff
```

A successful verification prints `velodiff-<platform>.tar.gz: OK`.

---

## 3. Build from source

Building from source is the recommended method if you want to contribute to velodiff, run it on an unsupported platform, or simply prefer to inspect the code before running it.

### 3.1 Clone and build

```bash
git clone https://github.com/mroczect/velodiff.git
cd velodiff
cargo build --release
```

The binary will be located at `target/release/velodiff`. You can run it directly:

```bash
./target/release/velodiff --version
```

### 3.2 Using the Makefile

A `Makefile` is included in the repository for convenience. Run `make help` to see all available targets. The most common ones are:

| Target         | Description                                              |
| -------------- | -------------------------------------------------------- |
| `make build`   | Build the release binary.                                |
| `make test`    | Run the test suite.                                      |
| `make install` | Build and install to `/usr/local/bin` (requires `sudo`). |
| `make clean`   | Remove build artifacts.                                  |

```bash
# Build, test, and install in one step
make test && sudo make install
```

---

## 4. Verify the installation

No matter which method you used, confirm that `velodiff` is correctly installed and can communicate with Git.

```bash
velodiff --help
velodiff check --help
```

If you built from source and did not install globally, replace `velodiff` with the full path to the binary (e.g., `./target/release/velodiff`).

---

## Troubleshooting

### `velodiff: command not found`

The installation directory is not in your `PATH`. Either add the directory to your shell configuration:

```bash
export PATH="$PATH:/usr/local/bin"
```

or move the binary to a directory that is already in your `PATH` (like `/usr/local/bin`).

### `Permission denied` when copying to `/usr/local/bin`

Use `sudo` before the installation command, or choose a writable directory such as `~/.local/bin`. When using the installer script:

```bash
bash installer.sh --dir ~/.local/bin
```

Make sure `~/.local/bin` is in your `PATH`.

### `git: command not found`

Velodiff depends on Git being installed and available in the `PATH`. Install Git with your system package manager:

```bash
# Debian/Ubuntu
sudo apt install git

# macOS (Homebrew)
brew install git
```

### Download errors or HTTP 404

- Verify that the release tag exists on the [Releases](https://github.com/mroczect/velodiff/releases) page.
- Pre‑built binaries are only created for tags that match `cli-v*`. Other tags will not have attached archives.

### Build failures from source

- Make sure your Rust toolchain is up to date:

  ```bash
  rustup update
  ```

- Velodiff is a pure Rust project with no system dependencies beyond Git. If you encounter linker errors, ensure a C compiler is installed (`gcc` or `clang`).
- Run `cargo check` for detailed error messages.

---

## Development versions

To use the latest (unreleased) features from the `master` branch:

```bash
git clone https://github.com/mroczect/velodiff.git
cd velodiff
cargo build --release
```

The `master` branch may be unstable. Report any bugs you find on the [issue tracker](https://github.com/mroczect/velodiff/issues).

---

Once installation is complete, head to the [Quick Start](quick-start.html) guide to begin generating diffs.
