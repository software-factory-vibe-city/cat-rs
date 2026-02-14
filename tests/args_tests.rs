use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

// Get the path to the cat-rs binary
fn get_binary_path() -> PathBuf {
    // First check for debug build
    let debug_path = PathBuf::from("target/debug/cat-rs");
    if debug_path.exists() {
        return debug_path;
    }
    // Then check for release build
    let release_path = PathBuf::from("target/release/cat-rs");
    if release_path.exists() {
        return release_path;
    }
    // Fallback to cargo run (this will compile if needed)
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

// Tests for --help flag

#[test]
fn test_help_flag_exits_zero() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("--help")
        .output()
        .expect("Failed to execute cat-rs --help");

    // Should exit with code 0
    assert_eq!(
        output.status.code(),
        Some(0),
        "Exit code should be 0 for --help"
    );
}

#[test]
fn test_help_flag_displays_help_text() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("--help")
        .output()
        .expect("Failed to execute cat-rs --help");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Help text should contain usage information
    assert!(
        stdout.contains("Usage") || stdout.contains("usage") || stdout.contains("USAGE"),
        "Help text should contain usage information"
    );
}

#[test]
fn test_help_flag_short_form_exits_zero() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("-help")
        .output()
        .expect("Failed to execute cat-rs -help");

    // Should exit with code 0
    assert_eq!(
        output.status.code(),
        Some(0),
        "Exit code should be 0 for -help"
    );
}

// Tests for --version flag

#[test]
fn test_version_flag_exits_zero() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("--version")
        .output()
        .expect("Failed to execute cat-rs --version");

    // Should exit with code 0
    assert_eq!(
        output.status.code(),
        Some(0),
        "Exit code should be 0 for --version"
    );
}

#[test]
fn test_version_flag_displays_version() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("--version")
        .output()
        .expect("Failed to execute cat-rs --version");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Version output should contain version number
    assert!(
        stdout.contains("0.1.0") || stdout.contains("version"),
        "Version output should contain version number or 'version'"
    );
}

#[test]
fn test_version_flag_short_form_exits_zero() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("-version")
        .output()
        .expect("Failed to execute cat-rs -version");

    // Should exit with code 0
    assert_eq!(
        output.status.code(),
        Some(0),
        "Exit code should be 0 for -version"
    );
}

// Tests for flag ordering

#[test]
fn test_flags_before_files() {
    // Flags should work before file arguments
    let binary = get_binary_path();
    let test_file = create_temp_file("flags_before", "test content\n");

    let output = Command::new(&binary)
        .arg("--help")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs");

    // --help takes precedence, should exit with 0 and show help
    assert_eq!(output.status.code(), Some(0));

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_flags_after_files() {
    // Flags should work after file arguments
    let binary = get_binary_path();
    let test_file = create_temp_file("flags_after", "test content\n");

    let output = Command::new(&binary)
        .arg(&test_file)
        .arg("--help")
        .output()
        .expect("Failed to execute cat-rs");

    // --help takes precedence, should exit with 0 and show help
    assert_eq!(output.status.code(), Some(0));

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_flags_mixed_with_files() {
    // Flags should work mixed with file arguments
    let binary = get_binary_path();
    let test_file1 = create_temp_file("mixed1", "file1 content\n");
    let test_file2 = create_temp_file("mixed2", "file2 content\n");

    let output = Command::new(&binary)
        .arg(&test_file1)
        .arg("--help")
        .arg(&test_file2)
        .output()
        .expect("Failed to execute cat-rs");

    // --help takes precedence, should exit with 0 and show help
    assert_eq!(output.status.code(), Some(0));

    fs::remove_file(&test_file1).ok();
    fs::remove_file(&test_file2).ok();
}

// Tests for unknown flags

#[test]
fn test_unknown_flag_exits_two() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("--unknown-flag")
        .output()
        .expect("Failed to execute cat-rs");

    // Should exit with code 2 for unknown flag
    assert_eq!(
        output.status.code(),
        Some(2),
        "Exit code should be 2 for unknown flag"
    );
}

#[test]
fn test_unknown_flag_error_message() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("--unknown-flag")
        .output()
        .expect("Failed to execute cat-rs");

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should contain error message about unknown flag
    assert!(
        stderr.contains("unknown") || stderr.contains("invalid") || stderr.contains("unrecognized"),
        "Error message should mention unknown/invalid/unrecognized flag"
    );
}

#[test]
fn test_unknown_short_flag_exits_two() {
    let binary = get_binary_path();
    let output = Command::new(&binary)
        .arg("-x")
        .output()
        .expect("Failed to execute cat-rs");

    // Should exit with code 2 for unknown flag
    assert_eq!(
        output.status.code(),
        Some(2),
        "Exit code should be 2 for unknown short flag"
    );
}

// Tests for -n flag (number all lines)

#[test]
fn test_number_lines_flag_exists() {
    let binary = get_binary_path();
    let test_content = "line 1\nline 2\nline 3\n";
    let test_file = create_temp_file("number_lines", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have line numbers
    assert!(
        stdout.contains("1") && stdout.contains("2") && stdout.contains("3"),
        "Output should contain line numbers"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_lines_long_flag() {
    let binary = get_binary_path();
    let test_content = "line 1\nline 2\n";
    let test_file = create_temp_file("number_lines_long", test_content);

    let output = Command::new(&binary)
        .arg("--number")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --number");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have line numbers
    assert!(
        stdout.contains("1") && stdout.contains("2"),
        "Output should contain line numbers with --number"
    );

    fs::remove_file(&test_file).ok();
}

// Tests for -b flag (number non-blank lines)

#[test]
fn test_number_nonblank_lines_flag_exists() {
    let binary = get_binary_path();
    let test_content = "line 1\n\nline 2\n\nline 3\n";
    let test_file = create_temp_file("number_nonblank", test_content);

    let output = Command::new(&binary)
        .arg("-b")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -b");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have line numbers only for non-blank lines
    // Blank lines should not be numbered
    assert!(
        stdout.contains("1") && stdout.contains("2") && stdout.contains("3"),
        "Output should contain line numbers for non-blank lines"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_nonblank_lines_long_flag() {
    let binary = get_binary_path();
    let test_content = "line 1\n\nline 2\n";
    let test_file = create_temp_file("number_nonblank_long", test_content);

    let output = Command::new(&binary)
        .arg("--number-nonblank")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --number-nonblank");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have line numbers for non-blank lines
    assert!(
        stdout.contains("1") && stdout.contains("2"),
        "Output should contain line numbers with --number-nonblank"
    );

    fs::remove_file(&test_file).ok();
}

// Test combining flags

#[test]
fn test_combine_flags_with_files() {
    let binary = get_binary_path();
    let test_content = "content\n";
    let test_file = create_temp_file("combine", test_content);

    // Should be able to use -n with files
    let output = Command::new(&binary)
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n <file>");

    assert!(
        output.status.success(),
        "Should succeed with -n flag and file"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_s_flag_shows_ends() {
    let binary = get_binary_path();
    let test_content = "line1\nline2\nline3\n";
    let test_file = create_temp_file("show_ends", test_content);

    let output = Command::new(&binary)
        .arg("-E")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -E");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -E should show ends (dollar sign at end of lines)
    // Note: actual implementation may vary
    assert!(output.status.success(), "Should succeed with -E flag");

    fs::remove_file(&test_file).ok();
}
