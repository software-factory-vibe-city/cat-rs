# cat-rs

A Rust implementation of the Unix `cat` command.

## Description

cat-rs is a command-line utility that concatenates and displays files. It supports
all common `cat` flags including line numbering, showing non-printing characters,
and squeezing blank lines.

The tool reads one or more files and writes their contents to standard output.
If no files are specified, it reads from standard input. It continues processing
subsequent files even if some cannot be opened, exiting with an error code if
any file operation failed.

## Installation

```bash
# Clone the repository
git clone https://github.com/example/cat-rs.git
cd cat-rs

# Build with Cargo
cargo build --release

# The binary will be available at
target/release/cat-rs
```

## Usage

```text
Usage: cat-rs [OPTION]... [FILE]...
Concatenate FILE(s) to standard output.

Options:
  -n, --number          number all output lines
  -b, --number-nonblank number nonblank output lines
  -E, --show-ends       display $ at end of each line
  -T, --show-tabs       display TABs as ^I
  -v, --show-nonprinting use ^ and M- notation, except for LFD and TAB
  -e                   equivalent to -vE
  -t                   equivalent to -vT
  -s, --squeeze-blank   suppress repeated empty output lines
  -A, --show-all        equivalent to -vET
  -h, --help            display this help and exit
  -V, --version         output version information and exit
```

## Examples

### Basic file concatenation

```bash
cat-rs file1.txt file2.txt
```

### Read from standard input

```bash
echo "Hello" | cat-rs
```

### Number all lines

```bash
cat-rs -n file.txt
```

### Show tabs and line endings

```bash
cat-rs -A file.txt
```

## Building and Testing

Build the project:

```bash
cargo build
```

Run tests:

```bash
cargo test
```

## Design Notes

- The implementation prioritizes correctness and compatibility with GNU `cat`
- Binary data is preserved correctly when no line-based options are used
- The `-v` flag requires byte-level processing to handle non-printing characters
  in binary files
- Multiple files are processed sequentially and errors in one file don't stop
  processing of subsequent files
- Exit codes follow POSIX conventions: 0 for success, 1 for file errors, 2 for
  usage errors
