use std::error::Error;
use std::fmt::{self, Display};

#[derive(Debug)]
pub enum CommandError {
    OptionError(String),
    ValueError(String),
    InputError,
}

impl Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::OptionError(s) => write!(f, "Invalid option: {s}"),
            CommandError::ValueError(s) => write!(f, "Invalid value: {s}"),
            CommandError::InputError => write!(f, "Failed to read input"),
        }
    }
}

impl Error for CommandError {} // Implement `Error` trait to comply with Rust standards.

#[cfg(test)]
mod tests {
    use super::*;

    // Helper: Convert Display output to string
    fn to_display_string(err: &CommandError) -> String {
        format!("{}", err)
    }

    // Helper: Convert Debug output to string
    fn to_debug_string(err: &CommandError) -> String {
        format!("{:?}", err)
    }

    #[test]
    fn test_option_error_display() {
        let err = CommandError::OptionError("unknown flag: -z".to_string());
        assert_eq!(to_display_string(&err), "Invalid option: unknown flag: -z");
    }

    #[test]
    fn test_value_error_display() {
        let err = CommandError::ValueError("hour must be < 24".to_string());
        assert_eq!(to_display_string(&err), "Invalid value: hour must be < 24");
    }

    #[test]
    fn test_input_error_display() {
        let err = CommandError::InputError;
        assert_eq!(to_display_string(&err), "Failed to read input");
    }

    #[test]
    fn test_error_debug_format() {
        let option_err = CommandError::OptionError("test".to_string());
        assert!(to_debug_string(&option_err).contains("OptionError(\"test\")"));

        let value_err = CommandError::ValueError("test".to_string());
        assert!(to_debug_string(&value_err).contains("ValueError(\"test\")"));

        let input_err = CommandError::InputError;
        assert!(to_debug_string(&input_err).contains("InputError"));
    }

    #[test]
    fn test_error_trait_implementation() {
        // Verify the standard Error trait is implemented (compatibility check)
        fn assert_error_trait<T: Error>(_: &T) {}

        // Should compile without errors (trait is implemented)
        assert_error_trait(&CommandError::InputError);
        assert_error_trait(&CommandError::OptionError("test".to_string()));
        assert_error_trait(&CommandError::ValueError("test".to_string()));
    }

    #[test]
    fn test_error_downcasting() {
        // Test that the error can be downcast (standard Error trait behavior)
        let err: Box<dyn Error> = Box::new(CommandError::InputError);
        assert!(err.downcast_ref::<CommandError>().is_some());
    }
}
