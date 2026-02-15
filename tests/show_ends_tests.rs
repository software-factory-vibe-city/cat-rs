use assert_cmd::Command;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;

fn create_file_without_newline(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let file_path = dir.path().join(name);
    let mut file = File::create(&file_path).unwrap();
    file.write_all(content.as_bytes()).unwrap();
    file_path
}

fn create_file_with_newline(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let file_path = dir.path().join(name);
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "{}", content).unwrap();
    file_path
}

#[test]
fn test_e_flag_final_line_without_newline() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_file_without_newline(&temp_dir, "test.txt", "hello");

    let mut cmd = Command::cargo_bin("cat-rs").unwrap();
    cmd.arg("-E").arg(file_path).assert().stdout("hello$");
}

#[test]
fn test_e_flag_line_with_newline() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_file_with_newline(&temp_dir, "test.txt", "hello");

    let mut cmd = Command::cargo_bin("cat-rs").unwrap();
    cmd.arg("-E").arg(file_path).assert().stdout("hello$\n");
}

#[test]
fn test_e_flag_multiple_lines_with_final_without_newline() {
    let temp_dir = TempDir::new().unwrap();
    // Create file with two lines: first ends with newline, second doesn't
    let file_path = temp_dir.path().join("test.txt");
    let mut file = File::create(&file_path).unwrap();
    file.write_all(b"line1\nline2").unwrap();

    let mut cmd = Command::cargo_bin("cat-rs").unwrap();
    cmd.arg("-E")
        .arg(file_path)
        .assert()
        .stdout("line1$\nline2$");
}

#[test]
fn test_e_flag_stdin_without_newline() {
    let mut cmd = Command::cargo_bin("cat-rs").unwrap();
    cmd.arg("-E").write_stdin("hello").assert().stdout("hello$");
}

#[test]
fn test_e_flag_stdin_with_newline() {
    let mut cmd = Command::cargo_bin("cat-rs").unwrap();
    cmd.arg("-E")
        .write_stdin("hello\n")
        .assert()
        .stdout("hello$\n");
}

#[test]
fn test_e_flag_empty_file() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = create_file_without_newline(&temp_dir, "empty.txt", "");

    let mut cmd = Command::cargo_bin("cat-rs").unwrap();
    cmd.arg("-E").arg(file_path).assert().stdout("");
}

#[test]
fn test_e_flag_multiple_lines_all_with_newline() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    let mut file = File::create(&file_path).unwrap();
    file.write_all(b"line1\nline2\n").unwrap();

    let mut cmd = Command::cargo_bin("cat-rs").unwrap();
    cmd.arg("-E")
        .arg(file_path)
        .assert()
        .stdout("line1$\nline2$\n");
}
