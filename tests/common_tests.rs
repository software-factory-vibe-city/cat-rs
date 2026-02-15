//! Test to verify the common test helpers module works correctly.
//!
//! This test file demonstrates that the shared helpers in `tests/common/mod.rs`
//! can be properly imported and used by integration tests.

mod common;

use std::fs;
use std::process::Command;

#[test]
fn test_common_get_binary_path() {
    // Test that get_binary_path returns a valid path
    let binary_path = common::get_binary_path();
    assert!(
        binary_path.exists(),
        "Binary should exist at path: {:?}",
        binary_path
    );
}

#[test]
fn test_common_generate_unique_id() {
    // Test that generate_unique_id produces unique values
    // Note: Due to nanosecond resolution, IDs might be the same if called
    // in rapid succession. We add a small delay to ensure uniqueness.
    let id1 = common::generate_unique_id();
    std::thread::sleep(std::time::Duration::from_nanos(1));
    let id2 = common::generate_unique_id();
    assert_ne!(id1, id2, "Unique IDs should be different");
}

#[test]
fn test_common_create_temp_file() {
    // Test that create_temp_file creates a file with correct content
    let test_content = "Hello, test!";
    let file_path = common::create_temp_file("test_helper", test_content);

    assert!(file_path.exists(), "Temp file should exist");

    let read_content = fs::read_to_string(&file_path).expect("Should be able to read temp file");
    assert_eq!(read_content, test_content, "File content should match");

    // Cleanup
    fs::remove_file(&file_path).ok();
}

#[test]
fn test_common_create_temp_binary_file() {
    // Test that create_temp_binary_file creates a file with correct binary content
    let test_content: Vec<u8> = vec![0x00, 0x01, 0xFF, 0xFE, 0x00];
    let file_path = common::create_temp_binary_file("test_binary", &test_content);

    assert!(file_path.exists(), "Temp binary file should exist");

    let read_content = fs::read(&file_path).expect("Should be able to read temp file");
    assert_eq!(
        read_content, test_content,
        "Binary file content should match"
    );

    // Cleanup
    fs::remove_file(&file_path).ok();
}

#[test]
fn test_common_helpers_with_cat_binary() {
    // Integration test: use common helpers with the actual cat-rs binary
    let test_content = "Testing common helpers\nWith multiple lines\n";
    let file_path = common::create_temp_file("integration_test", test_content);

    let binary = common::get_binary_path();
    let output = Command::new(&binary)
        .arg(&file_path)
        .output()
        .expect("Failed to execute cat-rs");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Testing common helpers"),
        "Output should contain file content"
    );
    assert!(
        stdout.contains("With multiple lines"),
        "Output should contain second line"
    );

    // Cleanup
    fs::remove_file(&file_path).ok();
}
