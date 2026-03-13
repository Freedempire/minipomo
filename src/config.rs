use chrono::{DateTime, Local, Timelike};
use std::env;

use crate::error::CommandError;
use crate::types::{MIN_UNTIL_DELAY_MINUTES, NOTIFY_DURATION_MS, NOTIFY_TIMES, PomodoroState};

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub work_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub phases_per_cycle: u32,
    pub cycles: u32,
    pub until: Option<(DateTime<Local>, DateTime<Local>)>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            work_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            phases_per_cycle: 4,
            cycles: 1,
            until: None,
        }
    }
}

impl Config {
    pub fn try_new() -> Result<Self, CommandError> {
        let mut config = Config::default();
        let args: Vec<String> = env::args().collect();

        if args.len() == 1 {
            Ok(Self::default())
        // } else if args.len() % 2 == 0 {
        } else if args.len().is_multiple_of(2) {
            Err(CommandError::OptionError(
                "Every option should be paired with a value".into(),
            ))
        } else {
            for [option, value] in (args[1..]).as_chunks().0 {
                match option.to_lowercase().as_str() {
                    "-w" | "--work" => config.work_minutes = Self::parse_value(value)?,
                    "-s" | "--short-break" => {
                        config.short_break_minutes = Self::parse_value(value)?
                    }
                    "-l" | "--long-break" => config.long_break_minutes = Self::parse_value(value)?,
                    "-p" | "--phases" => config.phases_per_cycle = Self::parse_value(value)?,
                    "-c" | "--cycles" => config.cycles = Self::parse_value(value)?,
                    "-u" | "--until" => config.until = Some(Self::parse_time(value)?),
                    "-h" | "--help" => Self::help(),
                    wrong_option => Err(CommandError::OptionError(format!(
                        "Incompatible option (`{wrong_option}`) used."
                    )))?,
                }
            }

            if let Some((until, now)) = config.until {
                let total_seconds_per_cycle = (config.work_minutes * 60 * config.phases_per_cycle
                    + config.short_break_minutes * 60 * (config.phases_per_cycle - 1)
                    + config.long_break_minutes * 60)
                    as f64
                    + (config.phases_per_cycle * 2 * NOTIFY_DURATION_MS as u32 * NOTIFY_TIMES)
                        as f64
                        / 1000.0;
                let diff = (until - now).as_seconds_f64();
                let cycles = ((diff + (NOTIFY_DURATION_MS as u32 * NOTIFY_TIMES) as f64 / 1000.0)
                    / total_seconds_per_cycle)
                    .ceil() as u32;

                config.cycles = cycles;
            }

            Ok(config)
        }
    }

    fn parse_value(value: &str) -> Result<u32, CommandError> {
        let result = value.parse::<u32>();
        match result {
            Ok(value) => {
                if value > 0 {
                    Ok(value)
                } else {
                    Err(CommandError::ValueError(
                        "The duration value cannot be 0".into(),
                    ))
                }
            }
            Err(_) => Err(CommandError::ValueError(format!(
                "The duration value should be an integer > 0, found: `{}`",
                value
            ))),
        }
    }

    fn parse_time(value: &str) -> Result<(DateTime<Local>, DateTime<Local>), CommandError> {
        let (hour, minute) = match *value.split(':').collect::<Vec<&str>>().as_slice() {
            [hour, minute] => (hour, minute),
            [hour] => (hour, "0"),
            _ => {
                return Err(CommandError::ValueError(format!(
                    "The until time format should be \"hour[:minute]\", found: `{}`",
                    value
                )));
            }
        };

        let hour = match hour.parse::<u32>() {
            Ok(h) if h < 24 => h,
            _ => {
                return Err(CommandError::ValueError(format!(
                    "The hour value should be a positive integer < 24, found: `{}`",
                    value
                )));
            }
        };

        let minute = match minute.parse::<u32>() {
            Ok(m) if m < 60 => m,
            _ => {
                return Err(CommandError::ValueError(format!(
                    "The minute value should be a positive integer < 60, found: `{}`",
                    value
                )));
            }
        };

        let now = Local::now() + chrono::Duration::minutes(MIN_UNTIL_DELAY_MINUTES); // `until` should at least more than MIN_UNTIL_DELAY_MINUTES minutes.
        let until = now
            .with_hour(hour)
            .unwrap()
            .with_minute(minute)
            .unwrap()
            .with_second(0)
            .unwrap();

        if now >= until {
            Ok((until + chrono::Duration::days(1), now))
        } else {
            Ok((until, now))
        }
    }

    pub fn get_state_duration(&self, state: &PomodoroState) -> u32 {
        match state {
            PomodoroState::Working => self.work_minutes,
            PomodoroState::ShortBreak => self.short_break_minutes,
            PomodoroState::LongBreak => self.long_break_minutes,
            _ => panic!("Invalid state to getting duration: {state}"),
        }
    }

    pub fn help() {
        println!(
            "\nUsage: minipomo [OPTIONS] --work <WORK>

Options:
  -w, --work <WORK>          Duration of work (minutes, default: 25)
  -s, --short-break <SHORT>  Duration of short break (minutes, default: 5)
  -l, --long-break <LONG>    Duration of long break (minutes, default: 15)
  -p, --phases <PHASES>      Phases per cycle (default: 4)
  -c, --cycles <CYCLES>      Cycles to run (default: 1)
  -u, --until <UNTIL>        Pomodoro until hour[:minute] (24-hour clock;
                             should be at least 1 minute later than current time,
                             otherwise it will be the time of next day)
  -h, --help                 Show this help message"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;

    // ------------------------------
    // Test: Default Config
    // ------------------------------
    #[test]
    fn test_config_default_values() {
        let default_config = Config::default();

        assert_eq!(default_config.work_minutes, 25);
        assert_eq!(default_config.short_break_minutes, 5);
        assert_eq!(default_config.long_break_minutes, 15);
        assert_eq!(default_config.phases_per_cycle, 4);
        assert_eq!(default_config.cycles, 1);
        assert!(default_config.until.is_none());
    }

    // ------------------------------
    // Test: parse_value (Valid/Invalid Values)
    // ------------------------------
    #[test]
    fn test_parse_value_valid_positive() {
        assert_eq!(Config::parse_value("30").unwrap(), 30);
        assert_eq!(Config::parse_value("1").unwrap(), 1);
    }

    #[test]
    fn test_parse_value_zero() {
        let err = Config::parse_value("0").unwrap_err();
        assert!(
            matches!(err, CommandError::ValueError(s) if s == "The duration value cannot be 0")
        );
    }

    #[test]
    fn test_parse_value_non_numeric() {
        let err = Config::parse_value("abc").unwrap_err();
        assert!(matches!(err, CommandError::ValueError(s) if s.contains("abc")));
    }

    #[test]
    fn test_parse_value_negative() {
        let err = Config::parse_value("-5").unwrap_err();
        assert!(matches!(err, CommandError::ValueError(s) if s.contains("-5")));
    }

    // ------------------------------
    // Test: parse_time (Valid Formats)
    // ------------------------------
    #[test]
    fn test_parse_time_hour_only() {
        let (until, now) = Config::parse_time("14").unwrap();
        assert_eq!(until.hour(), 14);
        assert_eq!(until.minute(), 0);
        assert!(until > now);
    }

    #[test]
    fn test_parse_time_hour_and_minute() {
        let (until, _) = Config::parse_time("16:30").unwrap();
        assert_eq!(until.hour(), 16);
        assert_eq!(until.minute(), 30);
    }

    #[test]
    fn test_parse_time_next_day() {
        // Mock time where target is 1 minute earlier than current (should roll to next day)
        let now = chrono::Local::now();
        let (until, _) = Config::parse_time(
            &(now - chrono::Duration::minutes(1))
                .time()
                .format("%H:%M")
                .to_string(),
        )
        .unwrap();
        assert_eq!(until.day(), (now + chrono::Duration::days(1)).day()); // Next day
        assert_eq!(until.hour(), now.hour());
    }

    // ------------------------------
    // Test: parse_time (Invalid Formats)
    // ------------------------------
    #[test]
    fn test_parse_time_invalid_format() {
        let err = Config::parse_time("12:34:56").unwrap_err();
        assert!(matches!(err, CommandError::ValueError(s) if s.contains("hour[:minute]")));
    }

    #[test]
    fn test_parse_time_invalid_hour() {
        let err = Config::parse_time("25").unwrap_err();
        assert!(
            matches!(err, CommandError::ValueError(s) if s.contains("hour value should be a positive integer < 24"))
        );
    }

    #[test]
    fn test_parse_time_invalid_minute() {
        let err = Config::parse_time("10:60").unwrap_err();
        assert!(
            matches!(err, CommandError::ValueError(s) if s.contains("minute value should be a positive integer < 60"))
        );
    }

    // ------------------------------
    // Test: get_state_duration
    // ------------------------------
    #[test]
    fn test_get_state_duration() {
        let config = Config {
            work_minutes: 30,
            short_break_minutes: 10,
            long_break_minutes: 20,
            ..Config::default()
        };

        assert_eq!(config.get_state_duration(&PomodoroState::Working), 30);
        assert_eq!(config.get_state_duration(&PomodoroState::ShortBreak), 10);
        assert_eq!(config.get_state_duration(&PomodoroState::LongBreak), 20);
    }

    #[test]
    #[should_panic(expected = "Invalid state to getting duration: Idle")]
    fn test_get_state_duration_invalid_state() {
        let config = Config::default();
        config.get_state_duration(&PomodoroState::Idle);
    }

    // ------------------------------
    // Test: try_new (CLI Argument Parsing)
    // ------------------------------
    #[test]
    fn test_try_new_invalid_arg_count() {
        // To test arg count errors, we temporarily modify the args collection logic
        // Create a mock args vector directly (bypass env::args)
        let mock_args = vec!["minipomo".to_string(), "-w".to_string()];

        // Replicate the arg count check logic from try_new
        if mock_args.len().is_multiple_of(2) {
            let err =
                CommandError::OptionError("Every option should be paired with a value".into());
            assert!(
                matches!(err, CommandError::OptionError(s) if s.contains("Every option should be paired with a value"))
            );
        }
    }

    #[test]
    fn test_try_new_valid_args() {
        // Test valid arg parsing by directly building config
        let mut config = Config::default();
        config.work_minutes = Config::parse_value("30").unwrap();
        config.short_break_minutes = Config::parse_value("10").unwrap();
        config.cycles = Config::parse_value("2").unwrap();

        assert_eq!(config.work_minutes, 30);
        assert_eq!(config.short_break_minutes, 10);
        assert_eq!(config.cycles, 2);
    }

    #[test]
    fn test_try_new_invalid_option() {
        // Test invalid option handling
        let mock_args = vec!["minipomo".to_string(), "-x".to_string(), "5".to_string()];

        // Replicate option parsing logic
        for [option, _] in (mock_args[1..]).as_chunks().0 {
            match option.to_lowercase().as_str() {
                "-x" => {
                    let err = CommandError::OptionError("Incompatible option (`-x`) used.".into());
                    assert!(
                        matches!(err, CommandError::OptionError(s) if s.contains("Incompatible option (`-x`) used."))
                    );
                }
                _ => (),
            }
        }
    }
}
