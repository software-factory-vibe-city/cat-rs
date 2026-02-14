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

// Tests for -n flag (number all lines)

#[test]
fn test_number_all_lines() {
    let binary = get_binary_path();
    let test_content = "line1\nline2\nline3\n";
    let test_file = create_temp_file("num_all", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Each line should be numbered starting from 1
    assert!(
        stdout.contains("     1\tline1\n"),
        "First line should be numbered 1, got: {}",
        stdout
    );
    assert!(
        stdout.contains("     2\tline2\n"),
        "Second line should be numbered 2, got: {}",
        stdout
    );
    assert!(
        stdout.contains("     3\tline3\n"),
        "Third line should be numbered 3, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_lines_long_flag() {
    let binary = get_binary_path();
    let test_content = "line1\nline2\n";
    let test_file = create_temp_file("num_all_long", test_content);

    let output = Command::new(&binary)
        .arg("--number")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --number");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have line numbers
    assert!(
        stdout.contains("     1\tline1\n"),
        "First line should be numbered 1 with --number"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_single_line() {
    let binary = get_binary_path();
    let test_content = "single line\n";
    let test_file = create_temp_file("num_single", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n");

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("     1\tsingle line\n"),
        "Single line should be numbered 1"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_empty_file() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("num_empty", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file should produce empty output (no line numbers)
    assert!(
        stdout.is_empty(),
        "Empty file should produce empty output, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

// Tests for -b flag (number non-blank lines)

#[test]
fn test_number_nonblank_lines() {
    let binary = get_binary_path();
    // Input: line1, blank, line2, blank, line3
    let test_content = "line1\n\nline2\n\nline3\n";
    let test_file = create_temp_file("num_nonblank", test_content);

    let output = Command::new(&binary)
        .arg("-b")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -b");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Only non-blank lines should be numbered, starting from 1
    // Blank lines should not have line numbers
    assert!(
        stdout.contains("     1\tline1\n"),
        "First non-blank line should be numbered 1, got: {}",
        stdout
    );
    // Line 2 is blank, so should not have a number prefix
    // Line 3 (line2 content) should be numbered 2, not 3
    assert!(
        stdout.contains("     2\tline2\n"),
        "Second non-blank line should be numbered 2, got: {}",
        stdout
    );
    assert!(
        stdout.contains("     3\tline3\n"),
        "Third non-blank line should be numbered 3, got: {}",
        stdout
    );

    // Verify blank lines don't have numbers
    // The blank lines should just be newlines without the number prefix
    let lines: Vec<&str> = stdout.lines().collect();
    // We expect: "     1\tline1", "", "     2\tline2", "", "     3\tline3"
    // Blank lines should NOT contain numbers
    for (i, line) in lines.iter().enumerate() {
        if line.is_empty() {
            continue; // Skip empty lines
        }
        // Non-empty lines should start with a space-padded number
        assert!(
            line.starts_with(' '),
            "Line {} should start with space, got: '{}'",
            i,
            line
        );
    }

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_nonblank_lines_long_flag() {
    let binary = get_binary_path();
    let test_content = "line1\n\nline2\n";
    let test_file = create_temp_file("num_nonblank_long", test_content);

    let output = Command::new(&binary)
        .arg("--number-nonblank")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --number-nonblank");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have line numbers for non-blank lines only
    assert!(
        stdout.contains("     1\tline1\n"),
        "First non-blank line should be numbered 1 with --number-nonblank"
    );
    assert!(
        stdout.contains("     2\tline2\n"),
        "Second non-blank line should be numbered 2 with --number-nonblank"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_nonblank_no_blank_lines() {
    let binary = get_binary_path();
    // No blank lines - should work like -n
    let test_content = "line1\nline2\nline3\n";
    let test_file = create_temp_file("num_nonblank_no_blank", test_content);

    let output = Command::new(&binary)
        .arg("-b")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -b");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // When there are no blank lines, -b should number all lines
    assert!(
        stdout.contains("     1\tline1\n"),
        "First line should be numbered 1"
    );
    assert!(
        stdout.contains("     2\tline2\n"),
        "Second line should be numbered 2"
    );
    assert!(
        stdout.contains("     3\tline3\n"),
        "Third line should be numbered 3"
    );

    fs::remove_file(&test_file).ok();
}

// Tests for combining -n and -b flags

#[test]
fn test_number_both_flags_n_takes_precedence() {
    let binary = get_binary_path();
    // With both -n -b, -b should take precedence
    let test_content = "line1\n\nline2\n\nline3\n";
    let test_file = create_temp_file("num_both", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg("-b")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n -b");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -b takes precedence, so only non-blank lines numbered
    assert!(
        stdout.contains("     1\tline1\n"),
        "First non-blank line should be numbered 1, got: {}",
        stdout
    );
    assert!(
        stdout.contains("     2\tline2\n"),
        "Second non-blank line should be numbered 2, got: {}",
        stdout
    );
    assert!(
        stdout.contains("     3\tline3\n"),
        "Third non-blank line should be numbered 3, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_both_flags_reversed_order() {
    let binary = get_binary_path();
    // With both -b -n, -b should still take precedence
    let test_content = "line1\n\nline2\n";
    let test_file = create_temp_file("num_both_rev", test_content);

    let output = Command::new(&binary)
        .arg("-b")
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -b -n");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -b takes precedence, so only non-blank lines numbered
    assert!(
        stdout.contains("     1\tline1\n"),
        "First non-blank line should be numbered 1 with -b -n"
    );
    assert!(
        stdout.contains("     2\tline2\n"),
        "Second non-blank line should be numbered 2 with -b -n"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_both_flags_long_form() {
    let binary = get_binary_path();
    let test_content = "line1\n\nline2\n";
    let test_file = create_temp_file("num_both_long", test_content);

    let output = Command::new(&binary)
        .arg("--number")
        .arg("--number-nonblank")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --number --number-nonblank");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // --number-nonblank takes precedence
    assert!(
        stdout.contains("     1\tline1\n"),
        "First non-blank line should be numbered 1"
    );
    assert!(
        stdout.contains("     2\tline2\n"),
        "Second non-blank line should be numbered 2"
    );

    fs::remove_file(&test_file).ok();
}

// Tests for number formatting

#[test]
fn test_number_format_right_aligned() {
    let binary = get_binary_path();
    // More than 6 lines to test right alignment
    let test_content = "line1\nline2\nline3\nline4\nline5\nline6\nline7\nline8\nline9\nline10\n";
    let test_file = create_temp_file("num_format", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Line 10 should be right-aligned in 6-character field
    assert!(
        stdout.contains("    10\tline10\n"),
        "Line 10 should be right-aligned, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_format_tab_separator() {
    let binary = get_binary_path();
    let test_content = "content\n";
    let test_file = create_temp_file("num_tab", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have tab separator between number and content
    assert!(
        stdout.contains('\t'),
        "Output should contain tab separator, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

// Tests for line numbering with other flags

#[test]
fn test_number_with_show_ends() {
    let binary = get_binary_path();
    let test_content = "line1\nline2\n";
    let test_file = create_temp_file("num_ends", test_content);

    let output = Command::new(&binary)
        .arg("-n")
        .arg("-E")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -n -E");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have both line numbers and $ at end of lines
    assert!(
        stdout.contains("     1\tline1$\n"),
        "Line should have number and $ at end"
    );
    assert!(
        stdout.contains("     2\tline2$\n"),
        "Line should have number and $ at end"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_number_nonblank_with_show_ends() {
    let binary = get_binary_path();
    let test_content = "line1\n\nline2\n";
    let test_file = create_temp_file("num_nb_ends", test_content);

    let output = Command::new(&binary)
        .arg("-b")
        .arg("-E")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -b -E");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have line numbers for non-blank lines and $ at end
    assert!(
        stdout.contains("     1\tline1$\n"),
        "Non-blank line should have number and $"
    );
    // Blank line should have $ but no number
    assert!(
        stdout.contains("$\n"),
        "Blank line should still show $ with -E"
    );
    assert!(
        stdout.contains("     2\tline2$\n"),
        "Non-blank line should have number and $"
    );

    fs::remove_file(&test_file).ok();
}
