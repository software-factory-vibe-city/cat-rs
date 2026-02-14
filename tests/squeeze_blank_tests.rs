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

// Tests for -s flag (squeeze blank lines)

#[test]
fn test_squeeze_blank_basic() {
    let binary = get_binary_path();
    // Input: line1, 3 blank lines, line2
    let test_content = "line1\n\n\n\nline2\n";
    let test_file = create_temp_file("squeeze_basic", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have only 1 blank line between line1 and line2
    let expected = "line1\n\nline2\n";
    assert_eq!(
        stdout, expected,
        "Should squeeze multiple blank lines to one. Expected: {:?}, Got: {:?}",
        expected, stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_long_flag() {
    let binary = get_binary_path();
    let test_content = "line1\n\n\nline2\n";
    let test_file = create_temp_file("squeeze_long", test_content);

    let output = Command::new(&binary)
        .arg("--squeeze-blank")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --squeeze-blank");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should squeeze blank lines with long flag
    let expected = "line1\n\nline2\n";
    assert_eq!(
        stdout, expected,
        "Should squeeze blank lines with --squeeze-blank"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_preserves_first() {
    let binary = get_binary_path();
    // Input starts with 3 blank lines
    let test_content = "\n\n\nline1\n";
    let test_file = create_temp_file("squeeze_first", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should preserve the first blank line
    let expected = "\nline1\n";
    assert_eq!(
        stdout, expected,
        "Should preserve first blank line. Expected: {:?}, Got: {:?}",
        expected, stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_at_end() {
    let binary = get_binary_path();
    // Input ends with multiple blank lines
    let test_content = "line1\n\n\n\n";
    let test_file = create_temp_file("squeeze_end", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should preserve one blank line at end
    let expected = "line1\n\n";
    assert_eq!(
        stdout, expected,
        "Should preserve one blank line at end. Expected: {:?}, Got: {:?}",
        expected, stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_no_change() {
    let binary = get_binary_path();
    // Input with no consecutive blank lines
    let test_content = "line1\nline2\nline3\n";
    let test_file = create_temp_file("squeeze_nochange", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should output unchanged
    assert_eq!(
        stdout, test_content,
        "Should not change content without consecutive blanks"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_single_blank() {
    let binary = get_binary_path();
    // Input with exactly one blank line
    let test_content = "line1\n\nline2\n";
    let test_file = create_temp_file("squeeze_single", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should preserve the single blank line
    let expected = "line1\n\nline2\n";
    assert_eq!(
        stdout, expected,
        "Should preserve single blank line. Expected: {:?}, Got: {:?}",
        expected, stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_with_number() {
    let binary = get_binary_path();
    // Test -sn (squeeze + number all lines)
    let test_content = "line1\n\n\nline2\n";
    let test_file = create_temp_file("squeeze_number", test_content);

    let output = Command::new(&binary)
        .arg("-sn")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -sn");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have line numbers and squeezed blank
    // line1 = 1, blank = 2, line2 = 3
    assert!(
        stdout.contains("     1\tline1\n"),
        "First line should be numbered 1"
    );
    assert!(
        stdout.contains("     2\t\n"),
        "Blank line should be numbered 2"
    );
    assert!(
        stdout.contains("     3\tline2\n"),
        "line2 should be numbered 3"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_with_number_nonblank() {
    let binary = get_binary_path();
    // Test -sb (squeeze + number non-blank lines)
    let test_content = "line1\n\n\nline2\n";
    let test_file = create_temp_file("squeeze_number_nonblank", test_content);

    let output = Command::new(&binary)
        .arg("-sb")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -sb");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // With -b, blank lines are not numbered
    // line1 = 1, blank = not numbered, line2 = 2
    assert!(
        stdout.contains("     1\tline1\n"),
        "First line should be numbered 1"
    );
    // The squeezed blank line should NOT have a number prefix
    assert!(
        stdout.contains("\n\n"),
        "Blank line should be squeezed and not numbered"
    );
    assert!(
        stdout.contains("     2\tline2\n"),
        "line2 should be numbered 2 (blank not counted)"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_with_show_ends() {
    let binary = get_binary_path();
    // Test -sE (squeeze + show ends)
    let test_content = "line1\n\n\nline2\n";
    let test_file = create_temp_file("squeeze_ends", test_content);

    let output = Command::new(&binary)
        .arg("-sE")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -sE");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have $ at end of lines and squeezed blank
    assert!(stdout.contains("line1$\n"), "line1 should have $ at end");
    // Blank line should have $ too
    assert!(stdout.contains("$\n"), "Blank line should have $ at end");
    assert!(stdout.contains("line2$\n"), "line2 should have $ at end");

    // Count the number of $ to verify squeeze worked
    let dollar_count = stdout.matches('$').count();
    assert_eq!(
        dollar_count, 3,
        "Should have exactly 3 $ symbols (line1, blank, line2), got {}",
        dollar_count
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_multiple_sequences() {
    let binary = get_binary_path();
    // Test multiple sequences of blank lines
    let test_content = "line1\n\n\nline2\n\n\nline3\n\n\n\nline4\n";
    let test_file = create_temp_file("squeeze_multiple", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Each sequence of blank lines should be squeezed to one
    let expected = "line1\n\nline2\n\nline3\n\nline4\n";
    assert_eq!(
        stdout, expected,
        "Should squeeze all sequences of blank lines"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_empty_file() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("squeeze_empty", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file should produce empty output
    assert!(stdout.is_empty(), "Empty file should produce empty output");

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_only_blanks() {
    let binary = get_binary_path();
    // File with only blank lines
    let test_content = "\n\n\n\n";
    let test_file = create_temp_file("squeeze_only_blanks", test_content);

    let output = Command::new(&binary)
        .arg("-s")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -s on only blanks");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should output just one blank line
    let expected = "\n";
    assert_eq!(
        stdout, expected,
        "Should output one blank line. Expected: {:?}, Got: {:?}",
        expected, stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_squeeze_blank_with_show_tabs() {
    let binary = get_binary_path();
    // Test -sT (squeeze + show tabs)
    // Input has: line1, line with tab+newline, blank line, line2
    // With squeeze: the two blank lines should become one
    // With show-tabs: tab becomes ^I
    let test_content = "line1\n\t\n\nline2\n";
    let test_file = create_temp_file("squeeze_tabs", test_content);

    let output = Command::new(&binary)
        .arg("-sT")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -sT");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Tab should be shown as ^I
    assert!(stdout.contains("^I"), "Tab should be displayed as ^I");

    // Verify squeeze worked: there should be exactly 2 newlines in the output
    // (line1\n, ^I\n, line2\n) - no extra blank lines
    let newline_count = stdout.matches('\n').count();
    assert_eq!(
        newline_count, 3,
        "Should have exactly 3 newlines (line1, ^I, line2), got {}",
        newline_count
    );

    // Also verify the structure: line1, ^I, line2 (no extra blank)
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines.len(),
        3,
        "Should have exactly 3 lines after squeeze, got {}",
        lines.len()
    );

    fs::remove_file(&test_file).ok();
}
