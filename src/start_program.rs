use std::process::{Command, Output};
use std::io;

/// Starts an external program with given arguments.
/// Returns the Output on success or an io::Error on failure.
///
/// # Arguments
///
/// * `program` - The program to run (e.g., "ls", "echo")
/// * `args` - A slice of arguments to pass to the program
///
/// # Example
///
/// ```
/// let output = start_program("echo", &["Hello, world!"])?;
/// println!("Status: {}", output.status);
/// ```

pub fn start_program(program: &str, args: &[&str]) -> io::Result<Output> {
    Command::new(program)
        .args(args)
        .output()
}
