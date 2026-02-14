use std::fs;
use std::process::Command;

#[test]
fn test_cargo_toml_contains_cat_rs_name() {
    let content = fs::read_to_string("Cargo.toml").expect("Failed to read Cargo.toml");
    assert!(
        content.contains(r#"name = "cat-rs""#),
        "Cargo.toml should contain name = \"cat-rs\""
    );
}

#[test]
fn test_cargo_toml_version_is_0_1_0() {
    let content = fs::read_to_string("Cargo.toml").expect("Failed to read Cargo.toml");
    assert!(
        content.contains(r#"version = "0.1.0""#),
        "Cargo.toml should contain version = \"0.1.0\""
    );
}

#[test]
fn test_cargo_toml_has_description() {
    let content = fs::read_to_string("Cargo.toml").expect("Failed to read Cargo.toml");
    assert!(
        content.contains("description"),
        "Cargo.toml should contain description field"
    );
}

#[test]
fn test_cargo_toml_has_authors() {
    let content = fs::read_to_string("Cargo.toml").expect("Failed to read Cargo.toml");
    assert!(
        content.contains("authors"),
        "Cargo.toml should contain authors field"
    );
}

#[test]
fn test_cargo_run_compiles_and_executes() {
    let output = Command::new("cargo")
        .arg("run")
        .output()
        .expect("Failed to execute cargo run");

    assert!(output.status.success(), "cargo run should succeed");
}

#[test]
fn test_binary_is_named_cat_rs() {
    // First, build the project
    let build_output = Command::new("cargo")
        .arg("build")
        .output()
        .expect("Failed to execute cargo build");

    assert!(build_output.status.success(), "cargo build should succeed");

    // Check for the binary in target/debug or target/release
    let debug_exists = std::path::Path::new("target/debug/cat-rs").exists();
    let release_exists = std::path::Path::new("target/release/cat-rs").exists();

    assert!(
        debug_exists || release_exists,
        "Binary should be named cat-rs"
    );
}
