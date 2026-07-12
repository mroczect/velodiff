use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;
use velodiff::{DiffOptions, DiffTarget, ErrorKind, VelodiffError, check_and_write, generate_diff};

// ----------------------------------------------------------------
// Helper functions
// ----------------------------------------------------------------

/// Cek apakah git tersedia di sistem
fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Menjalankan perintah git dalam direktori tertentu
fn git_in_dir(dir: &Path, args: &[&str]) -> Result<std::process::Output, std::io::Error> {
    Command::new("git").current_dir(dir).args(args).output()
}

/// Setup repositori git sementara, return (tempdir, DiffOptions default)
fn setup_repo() -> (TempDir, DiffOptions) {
    let temp = TempDir::new().expect("Failed to create temp dir");
    let repo = temp.path();

    // Init repo
    git_in_dir(repo, &["init"]).unwrap();
    git_in_dir(repo, &["config", "user.name", "test"]).unwrap();
    git_in_dir(repo, &["config", "user.email", "test@test.com"]).unwrap();

    let opts = DiffOptions {
        repo_path: Some(repo.to_path_buf()),
        output_file: Some(PathBuf::from(".velodiff_dist.diff")),
        ..Default::default()
    };

    (temp, opts)
}

// ----------------------------------------------------------------
// Test cases
// ----------------------------------------------------------------

#[test]
fn test_no_commits_untracked_only() {
    if !git_available() {
        return;
    }
    let (temp, opts) = setup_repo();

    // Buat file untracked
    fs::write(temp.path().join("new.txt"), "hello world\n").unwrap();

    let output_path = check_and_write(&opts).expect("check_and_write failed");
    let content = fs::read_to_string(&output_path).unwrap();

    assert!(content.contains("new.txt"), "Must contain new.txt");
    assert!(content.contains("+hello world"), "Must show added content");
}

#[test]
fn test_modification_after_commit() {
    if !git_available() {
        return;
    }
    let (temp, opts) = setup_repo();
    let repo = temp.path();

    fs::write(repo.join("a.txt"), "initial\n").unwrap();
    git_in_dir(repo, &["add", "a.txt"]).unwrap();
    git_in_dir(repo, &["commit", "-m", "init"]).unwrap();

    // Modifikasi
    fs::write(repo.join("a.txt"), "modified\n").unwrap();

    let output_path = check_and_write(&opts).unwrap();
    let content = fs::read_to_string(&output_path).unwrap();

    assert!(
        content.contains("--- a/a.txt"),
        "Diff header should mention a.txt"
    );
    assert!(content.contains("+++ b/a.txt"));
    assert!(content.contains("-initial"), "Should show removed line");
    assert!(content.contains("+modified"), "Should show added line");
}

#[test]
fn test_gitignore_untracked() {
    if !git_available() {
        return;
    }
    let (temp, opts) = setup_repo();
    let repo = temp.path();

    fs::write(repo.join(".gitignore"), "ignored.txt\n").unwrap();
    fs::write(repo.join("ignored.txt"), "secret\n").unwrap();
    fs::write(repo.join("tracked.txt"), "important\n").unwrap();

    let output_path = check_and_write(&opts).unwrap();
    let content = fs::read_to_string(&output_path).unwrap();

    // Pastikan diff file tracked.txt muncul
    assert!(
        content.contains("diff --git a/tracked.txt"),
        "Tracked file must appear"
    );

    // Pastikan tidak ada diff untuk ignored.txt (cek header diff)
    assert!(
        !content.contains("diff --git a/ignored.txt"),
        "Ignored file must NOT appear"
    );
    // Pastikan juga tidak ada header +++ b/ignored.txt
    assert!(
        !content.contains("+++ b/ignored.txt"),
        "Ignored file must NOT appear (header)"
    );
}

#[test]
fn test_include_exclude_patterns() {
    if !git_available() {
        return;
    }
    let (temp, _) = setup_repo();
    let repo = temp.path();

    // Buat direktori terlebih dahulu
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(repo.join("tests")).unwrap();

    fs::write(repo.join("src/main.rs"), "fn main() {}").unwrap();
    fs::write(repo.join("tests/test.rs"), "test").unwrap();
    fs::write(repo.join("README.md"), "readme").unwrap();

    let opts = DiffOptions {
        repo_path: Some(repo.to_path_buf()),
        include_patterns: vec!["src/**".into()],
        exclude_patterns: vec!["README.md".into()],
        ..Default::default()
    };

    let diff_bytes =
        generate_diff(&opts, repo, Path::new(".velodiff_dist.diff")).expect("generate_diff failed");
    let content = String::from_utf8_lossy(&diff_bytes);

    // Periksa header diff untuk file yang diharapkan
    assert!(
        content.contains("diff --git a/src/main.rs"),
        "Must include src/main.rs"
    );
    assert!(
        !content.contains("diff --git a/tests/test.rs"),
        "Must not include tests/test.rs"
    );
    assert!(
        !content.contains("diff --git a/README.md"),
        "Must not include excluded README.md"
    );
}

#[test]
fn test_staged_diff() {
    if !git_available() {
        return;
    }
    let (temp, _) = setup_repo();
    let repo = temp.path();

    // Buat commit awal agar HEAD ada
    fs::write(repo.join("initial.txt"), "first commit\n").unwrap();
    git_in_dir(repo, &["add", "initial.txt"]).unwrap();
    git_in_dir(repo, &["commit", "-m", "initial commit"]).unwrap();

    // Buat file baru dan stage (staging area berbeda dari HEAD)
    fs::write(repo.join("staged.txt"), "staged content\n").unwrap();
    git_in_dir(repo, &["add", "staged.txt"]).unwrap();

    let opts = DiffOptions {
        repo_path: Some(repo.to_path_buf()),
        diff_target: DiffTarget::Staged,
        ..Default::default()
    };

    let diff_bytes = generate_diff(&opts, repo, Path::new(".velodiff_dist.diff")).unwrap();
    let content = String::from_utf8_lossy(&diff_bytes);

    assert!(
        content.contains("diff --git a/staged.txt"),
        "Staged diff should contain staged.txt"
    );
    assert!(content.contains("+staged content"), "Must show added line");
}

#[test]
fn test_path_traversal_prevention() {
    if !git_available() {
        return;
    }
    let temp = TempDir::new().unwrap();
    git_in_dir(temp.path(), &["init"]).unwrap();

    let opts = DiffOptions {
        repo_path: Some(temp.path().to_path_buf()),
        output_file: Some(PathBuf::from("../outside.diff")),
        ..Default::default()
    };

    let result = check_and_write(&opts);
    assert!(result.is_err());

    match result {
        Err(VelodiffError {
            kind: ErrorKind::PathTraversal(_),
            ..
        }) => {}
        other => panic!("Expected PathTraversal error, got {:?}", other),
    }
}

#[test]
fn test_between_commits() {
    if !git_available() {
        return;
    }
    let (temp, _) = setup_repo();
    let repo = temp.path();

    fs::write(repo.join("file.txt"), "v1\n").unwrap();
    git_in_dir(repo, &["add", "."]).unwrap();
    git_in_dir(repo, &["commit", "-m", "first"]).unwrap();
    let first = String::from_utf8(
        Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(repo)
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_string();

    fs::write(repo.join("file.txt"), "v2\n").unwrap();
    git_in_dir(repo, &["add", "."]).unwrap();
    git_in_dir(repo, &["commit", "-m", "second"]).unwrap();
    let second = String::from_utf8(
        Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(repo)
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_string();

    let opts = DiffOptions {
        repo_path: Some(repo.to_path_buf()),
        diff_target: DiffTarget::Commits(first, second),
        ..Default::default()
    };

    let diff_bytes = generate_diff(&opts, repo, Path::new(".velodiff_dist.diff")).unwrap();
    let content = String::from_utf8_lossy(&diff_bytes);

    assert!(content.contains("diff --git a/file.txt"));
    assert!(content.contains("-v1"));
    assert!(content.contains("+v2"));
}
