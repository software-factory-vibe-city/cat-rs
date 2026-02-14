use std::env;
use std::fs::File;
use std::io::{self, BufReader};
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let mut stdout = io::stdout();
    let mut exit_code = 0;

    if args.is_empty() {
        // No files provided, read from stdin
        if let Err(e) = copy_stream(&mut io::stdin(), &mut stdout) {
            eprintln!("Error reading from stdin: {}", e);
            exit_code = 1;
        }
    } else {
        // Process each argument (file or stdin)
        for arg in args {
            if arg == "-" {
                // Special case: read from stdin
                if let Err(e) = copy_stream(&mut io::stdin(), &mut stdout) {
                    eprintln!("Error reading from stdin: {}", e);
                    exit_code = 1;
                }
            } else {
                // Try to open as a file
                match File::open(&arg) {
                    Ok(file) => {
                        let mut reader = BufReader::new(file);
                        if let Err(e) = copy_stream(&mut reader, &mut stdout) {
                            eprintln!("cat-rs: {}: {}", arg, e);
                            exit_code = 1;
                        }
                    }
                    Err(e) => {
                        eprintln!("cat-rs: {}: {}", arg, e);
                        exit_code = 1;
                    }
                }
            }
        }
    }

    process::exit(exit_code);
}

/// Copy all data from source to destination using buffered streaming
fn copy_stream<R: io::Read, W: io::Write>(reader: &mut R, writer: &mut W) -> io::Result<u64> {
    io::copy(reader, writer)
}
