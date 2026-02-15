use std::env;

/// Command-line arguments structure
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Args {
    /// Number all lines
    pub number: bool,
    /// Number non-blank lines
    pub number_nonblank: bool,
    /// Show ends (with $)
    pub show_ends: bool,
    /// Show tabs
    pub show_tabs: bool,
    /// Show non-printing characters
    #[allow(dead_code)]
    pub show_nonprinting: bool,
    /// Squeeze multiple blank lines into one
    pub squeeze_blank: bool,
    /// File arguments
    pub files: Vec<String>,
}

/// Errors that can occur during argument parsing
#[derive(Debug, Clone)]
pub enum ConfigError {
    /// Help was requested
    Help(String),
    /// Version was requested
    Version(String),
    /// Invalid argument (unknown flag, etc.)
    InvalidArgument(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Help(msg) => write!(f, "{}", msg),
            ConfigError::Version(msg) => write!(f, "{}", msg),
            ConfigError::InvalidArgument(msg) => write!(f, "{}", msg),
        }
    }
}

/// Parse command-line arguments without side effects
/// Returns Err(ConfigError) for help/version requests and invalid arguments
pub fn parse_args() -> Result<Args, ConfigError> {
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
            return Err(ConfigError::Help(print_help()));
        }

        // Check for version flags
        if *arg == "--version" || *arg == "-version" || *arg == "-V" {
            return Err(ConfigError::Version(print_version()));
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
                    let msg = format!(
                        "cat-rs: unrecognized option '{}'\ncat-rs: Try 'cat-rs --help' for more information.",
                        arg
                    );
                    return Err(ConfigError::InvalidArgument(msg));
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
                        let msg = format!(
                            "cat-rs: invalid option -- '{}'\ncat-rs: Try 'cat-rs --help' for more information.",
                            c
                        );
                        return Err(ConfigError::InvalidArgument(msg));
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

/// Generate help text (returns the string for use in ConfigError::Help)
fn print_help() -> String {
    "Usage: cat-rs [OPTION]... [FILE]...\n\
     Concatenate FILE(s) to standard output.\n\
     \n\
     Options:\n\
     -n, --number          number all output lines\n\
     -b, --number-nonblank number nonblank output lines\n\
     -E, --show-ends       display $ at end of each line\n\
     -T, --show-tabs       display TABs as ^I\n\
     -v, --show-nonprinting use ^ and M- notation, except for LFD and TAB\n\
     -e                   equivalent to -vE\n\
     -t                   equivalent to -vT\n\
     -s, --squeeze-blank   suppress repeated empty output lines\n\
     -A, --show-all        equivalent to -vET\n\
     -h, --help            display this help and exit\n\
     -V, --version         output version information and exit"
        .to_string()
}

/// Generate version text (returns the string for use in ConfigError::Version)
fn print_version() -> String {
    format!(
        "cat-rs v{}\n\
        A Rust implementation of the cat command",
        env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_args_default() {
        let args = Args {
            number: false,
            number_nonblank: false,
            show_ends: false,
            show_tabs: false,
            show_nonprinting: false,
            squeeze_blank: false,
            files: vec![],
        };
        assert!(!args.number);
        assert!(args.files.is_empty());
    }

    #[test]
    fn test_parse_empty_args() {
        // We can't easily test parse_args without environment manipulation
        // but we can test the struct construction
        let args = Args {
            number: true,
            number_nonblank: false,
            show_ends: false,
            show_tabs: false,
            show_nonprinting: false,
            squeeze_blank: false,
            files: vec!["file1.txt".to_string()],
        };
        assert!(args.number);
        assert_eq!(args.files.len(), 1);
    }
}
