use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::process;

/// Command-line arguments structure
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Args {
    /// Number all lines
    number: bool,
    /// Number non-blank lines
    number_nonblank: bool,
    /// Show ends (with $)
    show_ends: bool,
    /// Show tabs
    show_tabs: bool,
    /// Show non-printing characters
    #[allow(dead_code)]
    show_nonprinting: bool,
    /// Squeeze multiple blank lines into one
    squeeze_blank: bool,
    /// File arguments
    files: Vec<String>,
}

/// Parse command-line arguments
fn parse_args() -> Result<Args, String> {
    let args: Vec<String> = env::args().collect();

    let mut number = false;
    let mut number_nonblank = false;
    let mut show_ends = false;
    let mut show_tabs = false;
    let mut show_nonprinting = false;
    let mut squeeze_blank = false;
    let mut files: Vec<String> = Vec::new();

    let mut i = 1; // Skip program name
    while i < args.len() {
        let arg = &args[i];

        // Check for help flags
        if *arg == "--help" || *arg == "-help" || *arg == "-h" {
            print_help();
            process::exit(0);
        }

        // Check for version flags
        if *arg == "--version" || *arg == "-version" || *arg == "-V" {
            print_version();
            process::exit(0);
        }

        // Check for long-form flags (starting with --)
        if arg.starts_with("--") && arg.len() > 2 {
            let flag_str = &arg[2..];
            match flag_str {
                "number" => number = true,
                "number-nonblank" => number_nonblank = true,
                "show-ends" => show_ends = true,
                "show-tabs" => show_tabs = true,
                "show-nonprinting" => show_nonprinting = true,
                "squeeze-blank" => squeeze_blank = true,
                "show-all" => {
                    show_ends = true;
                    show_tabs = true;
                    show_nonprinting = true;
                }
                _ => {
                    eprintln!("cat-rs: unrecognized option '{}'", arg);
                    eprintln!("Try 'cat-rs --help' for more information.");
                    process::exit(2);
                }
            }
        } else if arg.starts_with('-') && arg.len() > 1 {
            // Parse short flags (starting with single -)
            let flag_str = &arg[1..];

            // Handle combined short flags (like -nE)
            for c in flag_str.chars() {
                match c {
                    'n' => number = true,
                    'b' => number_nonblank = true,
                    'E' => show_ends = true,
                    'T' => show_tabs = true,
                    'v' => show_nonprinting = true,
                    's' => squeeze_blank = true,
                    'e' => {
                        // -e is equivalent to -vE: show non-printing chars and $ at end
                        show_nonprinting = true;
                        show_ends = true;
                    }
                    't' => {
                        // -t is equivalent to -vT: show non-printing chars and tabs as ^I
                        show_nonprinting = true;
                        show_tabs = true;
                    }
                    'A' => {
                        show_ends = true;
                        show_tabs = true;
                        show_nonprinting = true;
                    }
                    // Unknown flag
                    _ => {
                        eprintln!("cat-rs: invalid option -- '{}'", c);
                        eprintln!("Try 'cat-rs --help' for more information.");
                        process::exit(2);
                    }
                }
            }
        } else {
            // Not a flag (or "-" which represents stdin)
            files.push(arg.clone());
        }

        i += 1;
    }

    Ok(Args {
        number,
        number_nonblank,
        show_ends,
        show_tabs,
        show_nonprinting,
        squeeze_blank,
        files,
    })
}

fn print_help() {
    println!("Usage: cat-rs [OPTION]... [FILE]...");
    println!("Concatenate FILE(s) to standard output.");
    println!();
    println!("Options:");
    println!("  -n, --number          number all output lines");
    println!("  -b, --number-nonblank number nonblank output lines");
    println!("  -E, --show-ends       display $ at end of each line");
    println!("  -T, --show-tabs       display TABs as ^I");
    println!("  -v, --show-nonprinting use ^ and M- notation, except for LFD and TAB");
    println!("  -e                   equivalent to -vE");
    println!("  -t                   equivalent to -vT");
    println!("  -s, --squeeze-blank   suppress repeated empty output lines");
    println!("  -A, --show-all        equivalent to -vET");
    println!("  -h, --help            display this help and exit");
    println!("  -V, --version         output version information and exit");
}

fn print_version() {
    println!("cat-rs v{}", env!("CARGO_PKG_VERSION"));
    println!("A Rust implementation of the cat command");
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("cat-rs: {}", e);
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

/// Process a single file and write to the output
fn process_file(
    path: &str,
    args: &Args,
    writer: &mut dyn Write,
    exit_code: &mut i32,
) -> Result<(), io::Error> {
    // Use simple stream copy when no line options are enabled
    // This preserves binary data correctly
    if !args.number
        && !args.number_nonblank
        && !args.show_ends
        && !args.show_tabs
        && !args.squeeze_blank
        && !args.show_nonprinting
    {
        // Use original io::copy for binary safety
        if path == "-" {
            // Read from stdin
            let stdin = io::stdin();
            let mut reader = stdin.lock();
            io::copy(&mut reader, writer)?;
        } else {
            // Try to open as a file
            match File::open(path) {
                Ok(mut file) => {
                    io::copy(&mut file, writer)?;
                }
                Err(e) => {
                    eprintln!("cat-rs: {}: {}", path, e);
                    *exit_code = 1;
                    return Ok(());
                }
            }
        }
    } else {
        // Use line-by-line processing for numbered output
        if path == "-" {
            let stdin = io::stdin();
            let mut reader = stdin.lock();
            output_with_options(&mut reader, args, writer)?;
        } else {
            match File::open(path) {
                Ok(file) => {
                    let mut reader = BufReader::new(file);
                    if let Err(e) = output_with_options(&mut reader, args, writer) {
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
    }
    Ok(())
}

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
/// Uses byte-level processing to support -v flag with binary data
/// When show_nonprinting is enabled, uses byte-level processing to handle binary data correctly
/// Otherwise, uses line-based processing for efficiency
fn output_with_options<R: BufRead>(
    reader: &mut R,
    args: &Args,
    writer: &mut dyn Write,
) -> io::Result<()> {
    // If we need to handle non-printing characters (-v flag), use byte-level processing
    // to properly handle binary data
    if args.show_nonprinting {
        return output_with_options_byte_level(reader, args, writer);
    }

    // For other cases, use line-based processing (original behavior)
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
