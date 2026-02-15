use std::fs;
use std::path::PathBuf;
use std::process::Command;

// Get the path to the cat-rs binary
fn get_binary_path() -> PathBuf {
    let debug_path = PathBuf::from("target/debug/cat-rs");
    if debug_path.exists() {
        return debug_path;
    }
    let release_path = PathBuf::from("target/release/cat-rs");
    if release_path.exists() {
        return release_path;
    }
    panic!("Could not find cat-rs binary. Run cargo build first.");
}

// Simple unique ID generator
fn generate_unique_id() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    (duration.as_secs() * 1_000_000_000) + (duration.subsec_nanos() as u64)
}

// Helper function to create a temporary text file with unique name
fn create_temp_file(name: &str, content: &str) -> PathBuf {
    let temp_dir = std::env::temp_dir();
    let unique_name = format!("{}_{}", name, generate_unique_id());
    let file_path = temp_dir.join(unique_name);
    fs::write(&file_path, content).expect("Failed to create temp file");
    file_path
}

// Tests for empty file handling with various flags

#[test]
fn test_empty_file_with_number_nonblank_flag() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_b", test_content);

    let output = Command::new(&binary)
        .arg("-b")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -b on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -b should produce empty output (no lines to number)
    assert!(
        stdout.is_empty(),
        "Empty file with -b should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_empty_file_with_number_flag() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_n", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -n should produce empty output (no lines to number)
    assert!(
        stdout.is_empty(),
        "Empty file with -n should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_empty_file_with_squeeze_blank_flag() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_s", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -s should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file with -s should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_empty_file_with_number_and_squeeze_blank_flags() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_ns", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n -s on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -n -s should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file with -n -s should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_empty_file_with_number_nonblank_and_squeeze_blank_flags() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_bs", test_content);

    let output = Command::new(&binary)
        .arg("-b")
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -b -s on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -b -s should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file with -b -s should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_empty_file_with_show_ends_flag() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_e", test_content);

    let output = Command::new(&binary)
        .arg("-E")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -E on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -E should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file with -E should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_empty_file_with_show_tabs_flag() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_t", test_content);

    let output = Command::new(&binary)
        .arg("-T")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -T on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -T should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file with -T should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_empty_file_with_show_nonprinting_flag() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_v", test_content);

    let output = Command::new(&binary)
        .arg("-v")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -v on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -v should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file with -v should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_empty_file_with_all_flags() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("empty_ae", test_content);

    let output = Command::new(&binary)
        .arg("-A")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -A on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file with -A should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file with -A should produce empty output, got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}
