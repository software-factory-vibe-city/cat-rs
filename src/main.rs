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

/// Output content from reader with line numbering and other options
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

                    // Apply show_ends
                    let final_line = if args.show_ends {
                        line_to_print.replace('\n', "$\n")
                    } else {
                        line_to_print
                    };

                    // Apply show_tabs
                    let final_line = if args.show_tabs {
                        final_line.replace('\t', "^I")
                    } else {
                        final_line
                    };

                    // For show_nonprinting, we'd need more complex handling
                    // but for now, just pass through
                    writer.write_all(final_line.as_bytes())?;
                }

                prev_blank = is_blank;
            }
            Err(e) => return Err(e),
        }
    }

    Ok(())
}

/// Copy all data from source to destination using buffered streaming
#[allow(dead_code)]
fn copy_stream<R: io::Read, W: io::Write>(reader: &mut R, writer: &mut W) -> io::Result<u64> {
    io::copy(reader, writer)
}
