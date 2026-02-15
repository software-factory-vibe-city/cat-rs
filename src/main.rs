mod config;

use config::{Args, ConfigError};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process;

// ============================================================================
// Strategy Pattern Implementation
// ============================================================================

/// Enum representing different processing strategies
/// This implements the Strategy pattern without requiring dynamic dispatch
enum ProcessingStrategy {
    /// BinaryStrategy processes files without any formatting options
    /// Uses io::copy for efficient binary-safe copying
    Binary,
    /// TextStrategy processes files with formatting options (line numbering, etc.)
    /// Uses line-by-line processing to support all formatting flags
    Text,
}

impl ProcessingStrategy {
    /// Process the content from the given reader and write to the writer
    fn process<R: Read>(
        &self,
        reader: &mut R,
        args: &Args,
        writer: &mut dyn Write,
    ) -> Result<(), io::Error> {
        match self {
            ProcessingStrategy::Binary => {
                // Use io::copy for efficient binary-safe copying
                io::copy(reader, writer)?;
                Ok(())
            }
            ProcessingStrategy::Text => {
                // Wrap the reader in a BufReader for line-by-line processing
                let mut buf_reader = BufReader::new(reader);

                // If show_nonprinting is enabled, use byte-level processing for binary safety
                if args.show_nonprinting {
                    output_with_options_byte_level(&mut buf_reader, args, writer)
                } else {
                    output_with_options(&mut buf_reader, args, writer)
                }
            }
        }
    }
}

/// Factory function that creates the appropriate strategy based on command-line args
/// Returns BinaryStrategy when no formatting options are enabled
/// Returns TextStrategy when any formatting option is enabled
fn create_strategy(args: &Args) -> ProcessingStrategy {
    if args.number
        || args.number_nonblank
        || args.show_ends
        || args.show_tabs
        || args.squeeze_blank
        || args.show_nonprinting
    {
        ProcessingStrategy::Text
    } else {
        ProcessingStrategy::Binary
    }
}

// ============================================================================
// Main Application Code
// ============================================================================

fn main() {
    let args = match config::parse_args() {
        Ok(args) => args,
        Err(ConfigError::Help(msg)) => {
            println!("{}", msg);
            process::exit(0);
        }
        Err(ConfigError::Version(msg)) => {
            println!("{}", msg);
            process::exit(0);
        }
        Err(ConfigError::InvalidArgument(msg)) => {
            eprintln!("{}", msg);
            process::exit(2);
        }
    };

    let mut stdout = io::stdout();
    let mut exit_code = 0;

    if args.files.is_empty() {
        // No files provided, read from stdin
        if let Err(e) = process_file("-", &args, &mut stdout, &mut exit_code) {
            eprintln!("Error reading from stdin: {}", e);
            exit_code = 1;
        }
    } else {
        // Process each file argument
        for file in &args.files {
            if let Err(_e) = process_file(file, &args, &mut stdout, &mut exit_code) {
                // Error already printed in process_file
                exit_code = 1;
            }
        }
    }

    process::exit(exit_code);
}

/// Process a single file and write to the output using the appropriate strategy
fn process_file(
    path: &str,
    args: &Args,
    writer: &mut dyn Write,
    exit_code: &mut i32,
) -> Result<(), io::Error> {
    // Select the appropriate processing strategy based on flags
    let strategy = create_strategy(args);

    if path == "-" {
        // Read from stdin
        let stdin = io::stdin();
        let mut reader = stdin.lock();
        strategy.process(&mut reader, args, writer)?;
    } else {
        // Try to open as a file
        match File::open(path) {
            Ok(mut file) => {
                if let Err(e) = strategy.process(&mut file, args, writer) {
                    eprintln!("cat-rs: {}: {}", path, e);
                    *exit_code = 1;
                }
            }
            Err(e) => {
                eprintln!("cat-rs: {}: {}", path, e);
                *exit_code = 1;
            }
        }
    }
    Ok(())
}

// ============================================================================
// Helper Functions for TextStrategy
// ============================================================================

/// Convert a byte to its caret notation representation for -v flag
/// Does NOT convert TAB (0x09) and LF (0x0a) - those are handled by -T
fn byte_to_caret_notation(byte: u8) -> String {
    match byte {
        // Control characters 0x00-0x1f -> ^@ to ^_
        0x00..=0x1f => {
            let control_char = (byte + b'@') as char;
            format!("^{}", control_char)
        }
        // DEL (0x7f) -> ^?
        0x7f => "^?".to_string(),
        // High bytes 0x80-0xff -> M-@ to M-^_ (or M-^? for 0xff)
        0x80..=0xff => {
            let adjusted = byte - 128;
            if adjusted == 0x7f {
                "M-^?".to_string()
            } else if adjusted < 0x20 {
                // M-^@ to M-^_
                let control_char = (adjusted + b'@') as char;
                format!("M-^{}", control_char)
            } else {
                // M-A to M-~
                let high_char = (adjusted - 0x20 + b' ') as char;
                format!("M-{}", high_char)
            }
        }
        // Printable ASCII (0x20-0x7e) - should not reach here for caret notation
        // but we include it to satisfy the compiler
        0x20..=0x7e => (byte as char).to_string(),
    }
}

/// Process a single byte with -v, -T, -E flags
fn process_byte_with_flags(byte: u8, args: &Args) -> String {
    // Handle -T for tabs
    if byte == b'\t' && args.show_tabs {
        return "^I".to_string();
    }

    // Handle -v for non-printing characters (but not TAB and LF unless -T is used)
    if args.show_nonprinting {
        // TAB and LF are NOT converted by -v alone (they're only affected by -T)
        // But we still process them if -T is NOT set
        if byte == b'\t' || byte == b'\n' {
            // With -v alone, these pass through unchanged
            // With -v -T, TAB is handled above, LF is still not converted
            return (byte as char).to_string();
        }
        // Other non-printing characters use caret notation
        if byte < 0x20 || byte == 0x7f || byte > 0x7f {
            return byte_to_caret_notation(byte);
        }
    }

    // Default: return as-is
    (byte as char).to_string()
}

/// Output content from reader with line numbering and other options
/// Uses line-based processing for efficiency (when show_nonprinting is not enabled)
fn output_with_options<R: BufRead>(
    reader: &mut R,
    args: &Args,
    writer: &mut dyn Write,
) -> io::Result<()> {
    let mut line = String::new();
    let mut line_number: u32 = 0;
    let mut prev_blank = false;

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break, // EOF
            Ok(_) => {
                let is_blank = line.trim().is_empty();
                let should_squeeze = args.squeeze_blank && is_blank && prev_blank;

                if !should_squeeze {
                    // Determine line number based on flags
                    // When number_nonblank (-b) is set, only count non-blank lines
                    // When number (-n) is set, count all lines
                    // When both are set, number_nonblank takes precedence
                    let should_number = if args.number_nonblank {
                        !is_blank
                    } else {
                        args.number
                    };

                    if should_number {
                        line_number += 1;
                    }

                    let line_to_print = if args.number_nonblank {
                        if is_blank {
                            line.clone()
                        } else {
                            format!("{:6}\t{}", line_number, line)
                        }
                    } else if args.number {
                        format!("{:6}\t{}", line_number, line)
                    } else {
                        line.clone()
                    };

                    // Apply transformations byte-by-byte for proper -v support
                    let mut final_line = String::new();

                    // If show_ends is set, we need to add $ before each newline
                    // We process this specially since we need to handle the newline itself
                    let line_bytes = line_to_print.as_bytes();

                    for &byte in line_bytes {
                        // Handle -E: add $ before each newline
                        if args.show_ends && byte == b'\n' {
                            final_line.push('$');
                        }

                        // Process the byte with -v and -T flags
                        final_line.push_str(&process_byte_with_flags(byte, args));
                    }

                    // Handle -E: add $ at end of final line if it doesn't end with newline
                    if args.show_ends && !line_to_print.is_empty() && !line_to_print.ends_with('\n')
                    {
                        final_line.push('$');
                    }

                    writer.write_all(final_line.as_bytes())?;
                }

                prev_blank = is_blank;
            }
            Err(e) => return Err(e),
        }
    }

    Ok(())
}

/// Byte-level output processing for -v flag (handles binary data)
fn output_with_options_byte_level<R: BufRead>(
    reader: &mut R,
    args: &Args,
    writer: &mut dyn Write,
) -> io::Result<()> {
    let mut line_number: u32 = 0;
    let mut prev_blank = false;
    let mut buffer = [0u8; 8192];
    let mut line = Vec::new();

    loop {
        // Read a chunk of data
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }

        for &byte in &buffer[..bytes_read] {
            line.push(byte);

            // Process line by line (on newline)
            if byte == b'\n' {
                let is_blank = line.iter().all(|&b| b == b'\n' || b == b'\r');
                let should_squeeze = args.squeeze_blank && is_blank && prev_blank;

                if !should_squeeze {
                    // Determine line number
                    let should_number = if args.number_nonblank {
                        !is_blank
                    } else {
                        args.number
                    };

                    if should_number {
                        line_number += 1;
                    }

                    // Build output for this line
                    let line_output = if args.number_nonblank {
                        if is_blank {
                            line.clone()
                        } else {
                            let prefix = format!("{:6}\t", line_number);
                            prefix
                                .into_bytes()
                                .into_iter()
                                .chain(line.clone())
                                .collect()
                        }
                    } else if args.number {
                        let prefix = format!("{:6}\t", line_number);
                        prefix
                            .into_bytes()
                            .into_iter()
                            .chain(line.clone())
                            .collect()
                    } else {
                        line.clone()
                    };

                    // Apply transformations
                    let mut final_line = Vec::new();
                    for &b in &line_output {
                        // Handle -E: add $ before each newline
                        if args.show_ends && b == b'\n' {
                            final_line.push(b'$');
                        }

                        // Process the byte with -v and -T flags
                        final_line.extend(process_byte_with_flags(b, args).into_bytes());
                    }

                    writer.write_all(&final_line)?;
                }

                prev_blank = is_blank;
                line.clear();
            }
        }
    }

    // Handle any remaining data without newline at end of file
    if !line.is_empty() {
        let is_blank = line.iter().all(|&b| b == b'\n' || b == b'\r');
        let should_squeeze = args.squeeze_blank && is_blank && prev_blank;

        if !should_squeeze {
            let should_number = if args.number_nonblank {
                !is_blank
            } else {
                args.number
            };

            if should_number {
                line_number += 1;
            }

            let line_output = if args.number_nonblank {
                if is_blank {
                    line.clone()
                } else {
                    let prefix = format!("{:6}\t", line_number);
                    prefix
                        .into_bytes()
                        .into_iter()
                        .chain(line.clone())
                        .collect()
                }
            } else if args.number {
                let prefix = format!("{:6}\t", line_number);
                prefix
                    .into_bytes()
                    .into_iter()
                    .chain(line.clone())
                    .collect()
            } else {
                line.clone()
            };

            let mut final_line = Vec::new();
            for &b in &line_output {
                if args.show_ends && b == b'\n' {
                    final_line.push(b'$');
                }
                final_line.extend(process_byte_with_flags(b, args).into_bytes());
            }

            // Handle -E: add $ at end of final line if it doesn't end with newline
            if args.show_ends && !line_output.is_empty() && *line_output.last().unwrap() != b'\n' {
                final_line.push(b'$');
            }

            writer.write_all(&final_line)?;
        }
    }

    Ok(())
}

/// Copy all data from source to destination using buffered streaming
#[allow(dead_code)]
fn copy_stream<R: io::Read, W: io::Write>(reader: &mut R, writer: &mut W) -> io::Result<u64> {
    io::copy(reader, writer)
}
