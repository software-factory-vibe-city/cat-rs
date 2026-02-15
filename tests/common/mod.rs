//! Common test helpers for integration tests.
//!
//! This module provides shared utility functions used across multiple
//! integration test files to reduce code duplication.

use std::fs;
use std::path::PathBuf;

/// Get the path to the cat-rs binary.
///
/// First checks for a debug build, then a release build.
/// Panics if neither exists.
pub fn get_binary_path() -> PathBuf {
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

/// Generate a simple unique ID based on current timestamp.
///
/// Combines seconds and nanoseconds to ensure uniqueness.
pub fn generate_unique_id() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    // Combine seconds and nanoseconds to make it more unique
    (duration.as_secs() * 1_000_000_000) + (duration.subsec_nanos() as u64)
}

/// Helper function to create a temporary text file with a unique name.
///
/// Creates a file in the system temp directory with a unique name
/// to avoid collisions between tests.
pub fn create_temp_file(name: &str, content: &str) -> PathBuf {
    let temp_dir = std::env::temp_dir();
    let unique_name = format!("{}_{}", name, generate_unique_id());
    let file_path = temp_dir.join(unique_name);
    fs::write(&file_path, content).expect("Failed to create temp file");
    file_path
}

/// Helper function to create a temporary binary file with a unique name.
///
/// Creates a file in the system temp directory with a unique name
/// to avoid collisions between tests. Useful for testing binary data
/// handling.
pub fn create_temp_binary_file(name: &str, content: &[u8]) -> PathBuf {
    let temp_dir = std::env::temp_dir();
    let unique_name = format!("{}_{}", name, generate_unique_id());
    let file_path = temp_dir.join(unique_name);
    fs::write(&file_path, content).expect("Failed to create temp binary file");
    file_path
}
