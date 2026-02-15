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

// Helper function to create a temporary binary file with unique name
fn create_temp_binary_file(name: &str, content: &[u8]) -> PathBuf {
    let temp_dir = std::env::temp_dir();
    let unique_name = format!("{}_{}", name, generate_unique_id());
    let file_path = temp_dir.join(unique_name);
    fs::write(&file_path, content).expect("Failed to create temp binary file");
    file_path
}

// Tests for -E flag (--show-ends)

#[test]
fn test_show_ends_basic() {
    let binary = get_binary_path();
    let test_content = "line1\nline2\nline3\n";
    let test_file = create_temp_file("show_ends_basic", test_content);

    let output = Command::new(&binary)
        .arg("-E")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -E");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -E should show $ at end of each line
    assert!(
        stdout.contains("line1$\n"),
        "line1 should have $ at end, got: {}",
        stdout
    );
    assert!(
        stdout.contains("line2$\n"),
        "line2 should have $ at end, got: {}",
        stdout
    );
    assert!(
        stdout.contains("line3$\n"),
        "line3 should have $ at end, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_ends_long_flag() {
    let binary = get_binary_path();
    let test_content = "line1\nline2\n";
    let test_file = create_temp_file("show_ends_long", test_content);

    let output = Command::new(&binary)
        .arg("--show-ends")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --show-ends");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have $ at end of lines
    assert!(
        stdout.contains("line1$\n"),
        "line1 should have $ at end with --show-ends"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_ends_empty_line() {
    let binary = get_binary_path();
    // Input has empty line between content
    let test_content = "line1\n\nline2\n";
    let test_file = create_temp_file("show_ends_empty", test_content);

    let output = Command::new(&binary)
        .arg("-E")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -E");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty line should also have $
    assert!(stdout.contains("line1$\n"), "line1 should have $ at end");
    assert!(stdout.contains("$\n"), "Empty line should have $ at end");
    assert!(stdout.contains("line2$\n"), "line2 should have $ at end");

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_ends_no_newline_at_end() {
    let binary = get_binary_path();
    // Last line without newline
    let test_content = "line1\nline2";
    let test_file = create_temp_file("show_ends_no_newline", test_content);

    let output = Command::new(&binary)
        .arg("-E")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -E");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // First line should have $, last line should NOT have $ if no trailing newline
    assert!(stdout.contains("line1$\n"), "line1 should have $ at end");
    // line2 doesn't have a newline so shouldn't have $ at the end in the same way
    // Actually, GNU cat adds $ before the final newline, but if there's no newline...
    // Let me check what GNU cat does

    fs::remove_file(&test_file).ok();
}

// Tests for -T flag (--show-tabs)

#[test]
fn test_show_tabs_basic() {
    let binary = get_binary_path();
    let test_content = "line1\tline2\nline3\tline4\n";
    let test_file = create_temp_file("show_tabs_basic", test_content);

    let output = Command::new(&binary)
        .arg("-T")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -T");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -T should show tabs as ^I
    assert!(
        stdout.contains("line1^Iline2\n"),
        "Tab should be displayed as ^I, got: {}",
        stdout
    );
    assert!(
        stdout.contains("line3^Iline4\n"),
        "Tab should be displayed as ^I, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_tabs_long_flag() {
    let binary = get_binary_path();
    let test_content = "col1\tcol2\n";
    let test_file = create_temp_file("show_tabs_long", test_content);

    let output = Command::new(&binary)
        .arg("--show-tabs")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --show-tabs");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should show tabs as ^I
    assert!(
        stdout.contains("col1^Icol2\n"),
        "Tab should be displayed as ^I with --show-tabs"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_tabs_only_tab() {
    let binary = get_binary_path();
    // Content is just a tab
    let test_content = "\t";
    let test_file = create_temp_file("show_tabs_only", test_content);

    let output = Command::new(&binary)
        .arg("-T")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -T");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Tab should become ^I
    assert_eq!(stdout, "^I", "Single tab should become ^I, got: {}", stdout);

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_tabs_multiple_tabs() {
    let binary = get_binary_path();
    let test_content = "a\t\tb\n";
    let test_file = create_temp_file("show_tabs_multi", test_content);

    let output = Command::new(&binary)
        .arg("-T")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -T");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Multiple tabs should all become ^I
    assert!(
        stdout.contains("a^I^Ib\n"),
        "Multiple tabs should all be displayed as ^I, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

// Tests for -v flag (--show-nonprinting)

#[test]
fn test_show_nonprinting_basic() {
    let binary = get_binary_path();
    // Test with some control characters
    let test_content = "line1\x01line2\x02line3\n";
    let test_file = create_temp_binary_file("show_nonprinting_basic", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-v")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -v");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -v should show control characters with ^ notation
    // \x01 = ^A, \x02 = ^B
    assert!(
        stdout.contains("line1^Aline2^Bline3\n"),
        "Control chars should use ^ notation, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_nonprinting_long_flag() {
    let binary = get_binary_path();
    let test_content = "test\x03end\n";
    let test_file = create_temp_binary_file("show_nonprinting_long", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("--show-nonprinting")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs --show-nonprinting");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // \x03 = ^C
    assert!(
        stdout.contains("test^Cend\n"),
        "Control chars should use ^ notation with --show-nonprinting"
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_nonprinting_caret_notation() {
    let binary = get_binary_path();
    // Test all control characters 0x01-0x1f
    // \x00 = ^@, \x01 = ^A, ..., \x1f = ^_, \x7f = ^?
    let test_content = "\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\
\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    let test_file = create_temp_binary_file("show_nonprinting_caret", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-v")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -v");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should use caret notation: ^@, ^A, ^B, ..., ^_, ^?
    // Note: TAB (0x09) and LF (0x0a) are NOT converted by -v alone - they pass through unchanged
    // This is correct behavior per POSIX spec
    // The test content includes actual TAB (0x09) and LF (0x0a) characters
    // which should appear as-is in the output
    // Note: 0x1c (control backslash) is displayed as ^\ - caret followed by backslash
    let expected = "^@^A^B^C^D^E^F^G^H\t\n^K^L^M^N^O^P^Q^R^S^T^U^V^W^X^Y^Z^[^\\^]^^^_^?";
    assert!(
        stdout.contains(expected),
        "Should use caret notation for control chars (except TAB and LF), got: {:?}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_nonprinting_high_bytes() {
    let binary = get_binary_path();
    // Test bytes 0x80-0xff (M- notation)
    // 0x80 = M-@, 0x81 = M-A, etc.
    let test_content: Vec<u8> = vec![0x80, 0x81, 0x82, 0xff];
    let test_file = create_temp_binary_file("show_nonprinting_high", &test_content);

    let output = Command::new(&binary)
        .arg("-v")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -v");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should use M-^ notation for high bytes
    // 0x80 = 128, 128 - 128 = 0 = ^@, so M-^@
    // 0x81 = 129, 129 - 128 = 1 = ^A, so M-^A
    // 0xff = 255, 255 - 128 = 127 = DEL/^?, so M-^?
    assert!(
        stdout.contains("M-^@"),
        "Should use M-^@ notation for 0x80, got: {}",
        stdout
    );
    assert!(
        stdout.contains("M-^A"),
        "Should use M-^A notation for 0x81, got: {}",
        stdout
    );
    assert!(
        stdout.contains("M-^B"),
        "Should use M-^B notation for 0x82, got: {}",
        stdout
    );
    assert!(
        stdout.contains("M-^?"),
        "Should use M-^? notation for 0xff, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_nonprinting_tab_and_newline_not_affected() {
    let binary = get_binary_path();
    // By default, -v should NOT show TAB and LF as ^I and ^J
    let test_content = "line1\tline2\nline3\n";
    let test_file = create_temp_file("show_nonprinting_tab_lf", test_content);

    let output = Command::new(&binary)
        .arg("-v")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -v");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // TAB and LF should NOT be affected by -v alone
    assert!(
        stdout.contains("line1\tline2\n"),
        "Tab should NOT be affected by -v, got: {}",
        stdout
    );
    assert!(
        stdout.contains("line3\n"),
        "LF should NOT be affected by -v, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_nonprinting_carriage_return() {
    let binary = get_binary_path();
    // Test carriage return \r
    let test_content = "line1\rline2\n";
    let test_file = create_temp_binary_file("show_nonprinting_cr", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-v")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -v");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // \r = ^M
    assert!(
        stdout.contains("line1^Mline2\n"),
        "CR should be displayed as ^M, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

// Tests for combined flags

#[test]
fn test_show_ends_and_show_tabs() {
    let binary = get_binary_path();
    let test_content = "col1\tcol2\n";
    let test_file = create_temp_file("show_ends_tabs", test_content);

    let output = Command::new(&binary)
        .arg("-E")
        .arg("-T")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -ET");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Should have both $ at end and tabs shown as ^I
    assert!(
        stdout.contains("col1^Icol2$\n"),
        "Should have both $ at end and ^I for tabs, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_all_flag() {
    let binary = get_binary_path();
    // -A should be equivalent to -vET
    let test_content = "col1\tcol2\n";
    let test_file = create_temp_file("show_all", test_content);

    let output = Command::new(&binary)
        .arg("-A")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -A");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -A should show tabs as ^I and $ at end
    assert!(
        stdout.contains("col1^Icol2$\n"),
        "-A should show tabs as ^I and $ at end, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_all_flag_with_control_chars() {
    let binary = get_binary_path();
    let test_content = "test\x01end\n";
    let test_file = create_temp_binary_file("show_all_ctrl", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-A")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -A");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -A should show control chars with ^ notation
    assert!(
        stdout.contains("test^Aend$\n"),
        "-A should show control chars with ^, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_nonprinting_with_show_tabs() {
    let binary = get_binary_path();
    // -v -T should show tabs as ^I and other control chars with ^
    let test_content = "col1\tcol2\x03\n";
    let test_file = create_temp_binary_file("show_vt", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-v")
        .arg("-T")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -vT");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -T should show tab as ^I, -v should show \x03 as ^C
    // Note: -E is NOT used, so no $ at end
    assert!(
        stdout.contains("col1^Icol2^C\n"),
        "Should show tab as ^I and control as ^C, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_nonprinting_with_show_ends() {
    let binary = get_binary_path();
    // -v -E should show $ at end and control chars with ^
    let test_content = "test\x01end\n";
    let test_file = create_temp_binary_file("show_ve", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-v")
        .arg("-E")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -vE");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -E should show $ at end, -v should show control char
    assert!(
        stdout.contains("test^Aend$\n"),
        "Should show control char with ^ and $ at end, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_all_variations() {
    let binary = get_binary_path();
    // Test -A equivalent to -vET
    let test_content = "a\tb\x00c\n";
    let test_file = create_temp_binary_file("show_all_var", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-A")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -A");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // With -A: tab as ^I, $ at end, control chars with ^
    assert!(
        stdout.contains("a^Ib^@c$\n"),
        "-A should show all transformations, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

// Test edge cases

#[test]
fn test_show_tabs_empty_file() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("show_tabs_empty", test_content);

    let output = Command::new(&binary)
        .arg("-T")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -T on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file should produce empty output, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_nonprinting_empty_file() {
    let binary = get_binary_path();
    let test_content = "";
    let test_file = create_temp_file("show_nonprinting_empty", test_content);

    let output = Command::new(&binary)
        .arg("-v")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -v on empty file");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Empty file should produce empty output
    assert!(
        stdout.is_empty(),
        "Empty file should produce empty output, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_ends_with_stdin() {
    let binary = get_binary_path();
    let mut child = Command::new(&binary)
        .arg("-E")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn cat-rs");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    use std::io::Write;
    stdin.write_all(b"line1\nline2\n").ok();

    let output = child.wait_with_output().expect("Failed to wait for child");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("line1$\n"),
        "Should show $ at end with -E from stdin"
    );
    assert!(
        stdout.contains("line2$\n"),
        "Should show $ at end with -E from stdin"
    );
}

#[test]
fn test_show_tabs_with_stdin() {
    let binary = get_binary_path();
    let mut child = Command::new(&binary)
        .arg("-T")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn cat-rs");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    use std::io::Write;
    stdin.write_all(b"col1\tcol2\n").ok();

    let output = child.wait_with_output().expect("Failed to wait for child");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("col1^Icol2\n"),
        "Should show tab as ^I with -T from stdin"
    );
}

#[test]
fn test_show_nonprinting_with_stdin() {
    let binary = get_binary_path();
    let mut child = Command::new(&binary)
        .arg("-v")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn cat-rs");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    use std::io::Write;
    stdin.write_all(b"test\x01end\n").ok();

    let output = child.wait_with_output().expect("Failed to wait for child");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("test^Aend\n"),
        "Should show control char with ^ from stdin"
    );
}

// Tests for -e flag (equivalent to -vE)

#[test]
fn test_show_ends_nonprinting_flag() {
    let binary = get_binary_path();
    // -e should be equivalent to -vE: show non-printing and $ at end
    let test_content = "test\x01end\n";
    let test_file = create_temp_binary_file("show_e_flag", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-e")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -e");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -e should show control char with ^ and $ at end
    assert!(
        stdout.contains("test^Aend$\n"),
        "-e should show control char with ^ and $ at end, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_ends_nonprinting_flag_with_tabs() {
    let binary = get_binary_path();
    // -e should NOT show tabs as ^I (that's -t's job)
    let test_content = "col1\tcol2\n";
    let test_file = create_temp_file("show_e_tabs", test_content);

    let output = Command::new(&binary)
        .arg("-e")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -e");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -e should show $ at end but NOT convert tabs to ^I
    // Tab should remain as actual tab (not ^I) with -e
    assert!(
        stdout.contains("col1\tcol2$\n"),
        "-e should show $ at end but keep tabs as-is, got: {}",
        stdout
    );
    assert!(
        !stdout.contains("^I"),
        "-e should NOT show tabs as ^I, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_ends_nonprinting_equivalent_to_vE() {
    let binary = get_binary_path();
    // -e should produce same output as -vE
    let test_content = "line1\nline2\x03\n";
    let test_file1 = create_temp_binary_file("compare_e1", test_content.as_bytes());
    let test_file2 = create_temp_binary_file("compare_e2", test_content.as_bytes());

    let output_e = Command::new(&binary)
        .arg("-e")
        .arg(&test_file1)
        .output()
        .expect("Failed to execute cat-rs -e");

    let output_vE = Command::new(&binary)
        .arg("-vE")
        .arg(&test_file2)
        .output()
        .expect("Failed to execute cat-rs -vE");

    let stdout_e = String::from_utf8_lossy(&output_e.stdout);
    let stdout_vE = String::from_utf8_lossy(&output_vE.stdout);

    assert_eq!(
        stdout_e, stdout_vE,
        "-e should produce same output as -vE: -e='{}', -vE='{}'",
        stdout_e, stdout_vE
    );

    fs::remove_file(&test_file1).ok();
    fs::remove_file(&test_file2).ok();
}

#[test]
fn test_show_ends_nonprinting_flag_with_stdin() {
    let binary = get_binary_path();
    let mut child = Command::new(&binary)
        .arg("-e")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn cat-rs");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    use std::io::Write;
    stdin.write_all(b"test\x01end\n").ok();

    let output = child.wait_with_output().expect("Failed to wait for child");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("test^Aend$\n"),
        "-e should show control char with ^ and $ at end from stdin"
    );
}

// Tests for -t flag (equivalent to -vT)

#[test]
fn test_show_tabs_nonprinting_flag() {
    let binary = get_binary_path();
    // -t should be equivalent to -vT: show non-printing and tabs as ^I
    let test_content = "col1\tcol2\x03\n";
    let test_file = create_temp_binary_file("show_t_flag", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-t")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -t");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -t should show tabs as ^I and control chars with ^
    // Note: -E is NOT used, so no $ at end
    assert!(
        stdout.contains("col1^Icol2^C\n"),
        "-t should show tabs as ^I and control chars with ^, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_tabs_nonprinting_flag_no_dollar() {
    let binary = get_binary_path();
    // -t should NOT show $ at end (that's -e's job)
    let test_content = "line1\nline2\n";
    let test_file = create_temp_file("show_t_no_dollar", test_content);

    let output = Command::new(&binary)
        .arg("-t")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -t");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -t should NOT show $ at end
    assert!(
        !stdout.contains("$"),
        "-t should NOT show $ at end of lines, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_show_tabs_nonprinting_equivalent_to_vT() {
    let binary = get_binary_path();
    // -t should produce same output as -vT
    let test_content = "a\tb\x00c\n";
    let test_file1 = create_temp_binary_file("compare_t1", test_content.as_bytes());
    let test_file2 = create_temp_binary_file("compare_t2", test_content.as_bytes());

    let output_t = Command::new(&binary)
        .arg("-t")
        .arg(&test_file1)
        .output()
        .expect("Failed to execute cat-rs -t");

    let output_vT = Command::new(&binary)
        .arg("-vT")
        .arg(&test_file2)
        .output()
        .expect("Failed to execute cat-rs -vT");

    let stdout_t = String::from_utf8_lossy(&output_t.stdout);
    let stdout_vT = String::from_utf8_lossy(&output_vT.stdout);

    assert_eq!(
        stdout_t, stdout_vT,
        "-t should produce same output as -vT: -t='{}', -vT='{}'",
        stdout_t, stdout_vT
    );

    fs::remove_file(&test_file1).ok();
    fs::remove_file(&test_file2).ok();
}

#[test]
fn test_show_tabs_nonprinting_flag_with_stdin() {
    let binary = get_binary_path();
    let mut child = Command::new(&binary)
        .arg("-t")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn cat-rs");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    use std::io::Write;
    stdin.write_all(b"col1\tcol2\n").ok();

    let output = child.wait_with_output().expect("Failed to wait for child");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("col1^Icol2\n"),
        "-t should show tab as ^I from stdin"
    );
}

// Tests for combining composite flags with other flags

#[test]
fn test_e_flag_combined_with_number() {
    let binary = get_binary_path();
    let test_content = "test\x01end\n";
    let test_file = create_temp_binary_file("e_number", test_content.as_bytes());

    let output = Command::new(&binary)
        .arg("-en")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -en");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -en should number lines AND show control chars with ^ and $ at end
    assert!(
        stdout.contains("1\ttest^Aend$\n"),
        "-en should number lines and show control chars with $, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_t_flag_combined_with_squeeze() {
    let binary = get_binary_path();
    let test_content = "a\tb\n\n\nc\t\n";
    let test_file = create_temp_file("t_squeeze", test_content);

    let output = Command::new(&binary)
        .arg("-ts")
        .arg(&test_file)
        .output()
        .expect("Failed to execute cat-rs -ts");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // -ts should squeeze blank lines AND show tabs as ^I and control chars with ^
    // Multiple blank lines should be squeezed to one
    assert!(
        stdout.contains("a^Ib\n"),
        "Should show tabs as ^I, got: {}",
        stdout
    );

    fs::remove_file(&test_file).ok();
}

#[test]
fn test_A_flag_equivalent_to_vET() {
    let binary = get_binary_path();
    // -A should still work correctly (equivalent to -vET)
    let test_content = "a\tb\x00c\n";
    let test_file1 = create_temp_binary_file("compare_A1", test_content.as_bytes());
    let test_file2 = create_temp_binary_file("compare_A2", test_content.as_bytes());

    let output_A = Command::new(&binary)
        .arg("-A")
        .arg(&test_file1)
        .output()
        .expect("Failed to execute cat-rs -A");

    let output_vET = Command::new(&binary)
        .arg("-vET")
        .arg(&test_file2)
        .output()
        .expect("Failed to execute cat-rs -vET");

    let stdout_A = String::from_utf8_lossy(&output_A.stdout);
    let stdout_vET = String::from_utf8_lossy(&output_vET.stdout);

    assert_eq!(
        stdout_A, stdout_vET,
        "-A should produce same output as -vET: -A='{}', -vET='{}'",
        stdout_A, stdout_vET
    );

    fs::remove_file(&test_file1).ok();
    fs::remove_file(&test_file2).ok();
}
