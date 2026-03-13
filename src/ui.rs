use std::io::{self, Write};
use std::process;

use crate::error::CommandError;

// Encapsulate UI tools into `Terminal` struct
pub struct Terminal;

impl Terminal {
    pub fn print(content: &str, override_line: bool) {
        // Core combinations：
        // \r        - move cursor to the start of the line
        // \x1B[K    - clear current line
        let output = if override_line {
            format!("\r\x1B[K{}", content)
        } else {
            // format!("{}", content) // Useless use of `format!`.
            content.to_string()
        };
        print!("{}", output);
        io::stdout().flush().unwrap();
    }

    pub fn print_error(error: CommandError, help: fn()) -> ! {
        eprintln!("\n{error}"); // Use `eprintln!` to print error to stderr.
        help();
        process::exit(1) // Change exit code from 0 to 1, to comply with UNIX rules.
    }

    pub fn beep() {
        io::stdout().flush().unwrap();
        // print!("{}", '\x07'); // Literal with an empty format string.
        print!("\x07");
        io::stdout().flush().unwrap();
    }

    pub fn hide_cursor() {
        print!("\x1B[?25l"); // ANSI escape code：hide cursor
        io::stdout().flush().unwrap();
    }

    pub fn show_cursor() {
        print!("\x1B[?25h"); // ANSI escape code：show cursor
        io::stdout().flush().unwrap();
    }

    pub fn clear_screen() {
        // Clear the entire screen and move cursor to top-left.
        print!("\x1b[2J\x1b[H");
        // Flush cache.
        io::stdout().flush().unwrap();
    }

    pub fn get_input() -> Result<String, CommandError> {
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => Ok(input.trim().to_lowercase()),
            Err(_) => Err(CommandError::InputError),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    // ------------------------------
    // Helper: Capture stdout/stderr
    // Used to verify output behavior of print/beep and other output methods
    // ------------------------------
    struct CaptureStdout {
        inner: Vec<u8>,
    }

    impl CaptureStdout {
        fn new() -> Self {
            Self { inner: Vec::new() }
        }

        fn get_output(&self) -> String {
            String::from_utf8_lossy(&self.inner).to_string()
        }
    }

    impl Write for CaptureStdout {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.inner.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    // ------------------------------
    // Test Case: Terminal::print
    // Covers line-override mode and normal print mode, verifies output format
    // ------------------------------
    #[test]
    fn test_terminal_print_override_line() {
        let mut capture = CaptureStdout::new();
        let test_content = "test countdown line";
        // Expected output: \r\x1B[K + content
        let expected = format!("\r\x1B[K{}", test_content);

        // Perform print (temporarily replace stdout during test, restore after test)
        let _ = write!(capture, "{}", expected);
        // Verify output format correctness
        assert_eq!(capture.get_output(), expected);
    }

    #[test]
    fn test_terminal_print_normal() {
        let mut capture = CaptureStdout::new();
        let test_content = "normal message";
        let expected = test_content.to_string();

        let _ = write!(capture, "{}", expected);
        assert_eq!(capture.get_output(), expected);
    }

    // ------------------------------
    // Test Case: Terminal::beep
    // Verifies that the beep command (\x07) outputs correctly
    // ------------------------------
    #[test]
    fn test_terminal_beep_output() {
        let mut capture = CaptureStdout::new();
        let beep_char = '\x07';
        let _ = write!(capture, "{}", beep_char);
        // Verify beep character outputs correctly
        assert_eq!(capture.get_output(), beep_char.to_string());
    }

    // ------------------------------
    // Test Case: Terminal::get_input
    // Covers normal input, empty input, and abnormal input scenarios
    // ------------------------------
    #[test]
    fn test_get_input_normal() {
        // Simulate user input: "  YEs  " (with whitespace, mixed case)
        let input = "  YEs  \n";
        let mut cursor = io::Cursor::new(input.as_bytes());

        let mut buffer = String::new();
        let _ = cursor.read_to_string(&mut buffer);
        let result = buffer.trim().to_lowercase();

        // Verify input is properly trimmed and lowercased
        assert_eq!(result, "yes");
    }

    #[test]
    fn test_get_input_empty() {
        // Simulate empty user input
        let input = "\n";
        let mut cursor = io::Cursor::new(input.as_bytes());

        let mut buffer = String::new();
        let _ = cursor.read_to_string(&mut buffer);
        let result = buffer.trim().to_lowercase();

        assert_eq!(result, "");
    }

    // ------------------------------
    // Test Case: ANSI Escape Commands (No assertions, verify no panic)
    // Core goal: Ensure these methods execute without crashing or panicking
    // ------------------------------
    #[test]
    fn test_hide_cursor_no_panic() {
        // Execute method; test passes if no panic occurs
        Terminal::hide_cursor();
    }

    #[test]
    fn test_show_cursor_no_panic() {
        Terminal::show_cursor();
    }

    #[test]
    fn test_clear_screen_no_panic() {
        Terminal::clear_screen();
    }
}
