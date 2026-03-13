use std::fmt::{self, Display};

pub const NOTIFY_DURATION_MS: u64 = 1500;
pub const NOTIFY_TIMES: u32 = 3;
pub const MIN_UNTIL_DELAY_MINUTES: i64 = 1;

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub enum PomodoroState {
    #[default]
    Idle,
    Working,
    ShortBreak,
    LongBreak,
}

impl Display for PomodoroState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Idle => write!(f, "Idle"),
            Self::Working => write!(f, "Working"),
            Self::ShortBreak => write!(f, "Short Break"),
            Self::LongBreak => write!(f, "Long Break"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function: Capture and format a value's Display output
    fn display_to_string<T: Display>(value: T) -> String {
        format!("{}", value)
    }

    // Helper function: Capture and format a value's Debug output
    fn debug_to_string<T: fmt::Debug>(value: T) -> String {
        format!("{:?}", value)
    }

    #[test]
    fn test_constants_are_correct() {
        // Verify constant values match expected values
        assert_eq!(NOTIFY_DURATION_MS, 1500);
        assert_eq!(NOTIFY_TIMES, 3);
        assert_eq!(MIN_UNTIL_DELAY_MINUTES, 1);
    }

    #[test]
    fn test_pomodoro_state_default_is_idle() {
        // Verify the #[default] attribute is applied correctly
        let default_state = PomodoroState::default();
        assert_eq!(default_state, PomodoroState::Idle);
    }

    #[test]
    fn test_pomodoro_state_display_trait() {
        // Verify Display trait implementation returns correct strings
        assert_eq!(display_to_string(PomodoroState::Idle), "Idle");
        assert_eq!(display_to_string(PomodoroState::Working), "Working");
        assert_eq!(display_to_string(PomodoroState::ShortBreak), "Short Break");
        assert_eq!(display_to_string(PomodoroState::LongBreak), "Long Break");
    }

    #[test]
    fn test_pomodoro_state_debug_trait() {
        // Verify Debug trait implementation contains correct variant names
        assert!(debug_to_string(PomodoroState::Idle).contains("Idle"));
        assert!(debug_to_string(PomodoroState::Working).contains("Working"));
        assert!(debug_to_string(PomodoroState::ShortBreak).contains("ShortBreak"));
        assert!(debug_to_string(PomodoroState::LongBreak).contains("LongBreak"));
    }

    #[test]
    fn test_pomodoro_state_equality() {
        // Verify PartialEq trait implementation works correctly
        assert_eq!(PomodoroState::Idle, PomodoroState::Idle);
        assert_ne!(PomodoroState::Idle, PomodoroState::Working);
        assert_eq!(PomodoroState::ShortBreak, PomodoroState::ShortBreak);
    }

    #[test]
    fn test_pomodoro_state_clone_copy() {
        // Verify Clone and Copy traits are implemented correctly
        let state = PomodoroState::LongBreak;
        let cloned_state = state.clone(); // Test Clone
        let copied_state = state; // Test Copy (implicit invocation)

        assert_eq!(cloned_state, PomodoroState::LongBreak);
        assert_eq!(copied_state, PomodoroState::LongBreak);
    }
}
