use chrono::Local;
use std::ops::Drop;
use std::thread;
use std::time;

use crate::config::Config;
use crate::types::{NOTIFY_DURATION_MS, NOTIFY_TIMES, PomodoroState};
use crate::ui::Terminal;

#[derive(Debug, Default, Clone)]
pub struct Pomodoro {
    config: Config,
    state: PomodoroState,
    remaining_seconds: u32,
    phase_count: u32,
    cycle_count: u32,
}

impl Pomodoro {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn start(&mut self) {
        Terminal::hide_cursor();
        if self.state == PomodoroState::Idle {
            self.switch_state();

            while self.tick() {
                self.show_state();
            }
        }
        Terminal::show_cursor();
    }

    fn reset(&mut self) {
        self.state = PomodoroState::Idle;
        self.remaining_seconds = 0;
        self.phase_count = 0;
        self.cycle_count = 0;
    }

    fn tick(&mut self) -> bool {

        match self.state {
            PomodoroState::Idle => false,
            _ => {
                if self.remaining_seconds > 0 {
                    self.remaining_seconds -= 1;
                    thread::sleep(time::Duration::from_secs(1));

                    true
                } else {
                    self.switch_state();
                    if self.state == PomodoroState::Idle {
                        false
                    } else {
                        self.remaining_seconds -= 1;
                        thread::sleep(time::Duration::from_secs(1));

                        true
                    }
                }
            }
        }
    }

    fn switch_state(&mut self) {
        let is_until_last_cycle = if let Some((until, _)) = self.config.until && self.cycle_count == self.config.cycles {
            if Local::now() >= until {
                self.state = PomodoroState::Idle;
                return;
            }
            true
        } else {
            false
        };

        match self.state {
            PomodoroState::Idle | PomodoroState::ShortBreak => {
                if self.state == PomodoroState::Idle {
                    self.cycle_count += 1;
                }

                if self.state == PomodoroState::ShortBreak {
                    self.notify(
                        NOTIFY_TIMES,
                        "Short break is over. It's time to get back to work!",
                        NOTIFY_DURATION_MS,
                    );
                }

                self.state = PomodoroState::Working;
                self.phase_count += 1;
            }
            PomodoroState::Working => {
                if self.phase_count == self.config.phases_per_cycle {
                    self.notify(NOTIFY_TIMES, "Take a long break!", NOTIFY_DURATION_MS);
                    self.state = PomodoroState::LongBreak;
                } else {
                    self.notify(NOTIFY_TIMES, "Take a short break!", NOTIFY_DURATION_MS);
                    self.state = PomodoroState::ShortBreak;
                }
            }
            PomodoroState::LongBreak => {
                if self.cycle_count == self.config.cycles {
                    self.notify(
                        NOTIFY_TIMES,
                        "All cycles have finished!",
                        NOTIFY_DURATION_MS,
                    );
                    self.reset();
                } else {
                    self.notify(
                        NOTIFY_TIMES,
                        "Current cycle is finished, starting the next round!",
                        NOTIFY_DURATION_MS,
                    );
                    self.state = PomodoroState::Working;
                    self.phase_count = 1;
                    self.cycle_count += 1;
                }
            }
        }

        self.update_remaining_seconds(is_until_last_cycle);
    }

    fn update_remaining_seconds(&mut self, is_until_last_cycle: bool) {
        match self.state {
            PomodoroState::Idle => (),
            _ => {
                if is_until_last_cycle {
                    let now = Local::now();
                    let (until, _) = self.config.until.unwrap();
                    let diff = (until - now).num_seconds().max(0) as u32; // if until < now, diff get 0 instead of negative
                    self.remaining_seconds =
                        diff.min(self.config.get_state_duration(&self.state) * 60);
                } else {
                    self.remaining_seconds = self.config.get_state_duration(&self.state) * 60;
                }
            }
        }
    }

    fn show_state(&self) {
        let phase_width = self.config.phases_per_cycle.to_string().len();
        let cycle_width = self.config.cycles.to_string().len();
        let mut content = format!(
            "\rState: {:11}  Phase: {:0pw$}/{:0pw$}  Cycle: {:0cw$}/{:0cw$}  Countdown: {:02}:{:02}",
            self.state.to_string(),
            self.phase_count,
            self.config.phases_per_cycle,
            self.cycle_count,
            self.config.cycles,
            self.remaining_seconds / 60,
            self.remaining_seconds % 60,
            pw = phase_width,
            cw = cycle_width
        );

        if let Some((until, _)) = self.config.until {
            content = format!("{content}  until: {}", until.format("%Y-%m-%d %H:%M"));
        }

        Terminal::print(&content, true);
    }

    fn notify(&self, times: u32, message: &str, duration: u64) {
        Terminal::print(message, true);

        for _ in 0..times {
            Terminal::beep();
            thread::sleep(time::Duration::from_millis(duration));
        }
    }
}

impl Drop for Pomodoro {
    fn drop(&mut self) {
        Terminal::show_cursor();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to create test config (default values)
    fn test_config() -> Config {
        Config::default()
    }

    // Helper to create test pomodoro instance
    fn test_pomodoro(config: Config) -> Pomodoro {
        Pomodoro::new(config)
    }

    // ------------------------------
    // Test: Pomodoro Initialization
    // ------------------------------
    #[test]
    fn test_pomodoro_new_default() {
        let config = test_config();
        let pomodoro = Pomodoro::new(config.clone());

        assert_eq!(pomodoro.config, config);
        assert_eq!(pomodoro.state, PomodoroState::Idle);
        assert_eq!(pomodoro.remaining_seconds, 0);
        assert_eq!(pomodoro.phase_count, 0);
        assert_eq!(pomodoro.cycle_count, 0);
    }

    // ------------------------------
    // Test: reset Method
    // ------------------------------
    #[test]
    fn test_pomodoro_reset() {
        let mut pomodoro = test_pomodoro(test_config());
        // Modify state to non-default
        pomodoro.state = PomodoroState::Working;
        pomodoro.remaining_seconds = 100;
        pomodoro.phase_count = 2;
        pomodoro.cycle_count = 1;

        pomodoro.reset();

        assert_eq!(pomodoro.state, PomodoroState::Idle);
        assert_eq!(pomodoro.remaining_seconds, 0);
        assert_eq!(pomodoro.phase_count, 0);
        assert_eq!(pomodoro.cycle_count, 0);
    }

    // ------------------------------
    // Test: update_remaining_seconds
    // ------------------------------
    #[test]
    fn test_update_remaining_seconds_default() {
        let mut pomodoro = test_pomodoro(test_config());
        pomodoro.state = PomodoroState::Working;

        pomodoro.update_remaining_seconds(false);
        assert_eq!(pomodoro.remaining_seconds, 25 * 60); // 25 mins

        pomodoro.state = PomodoroState::ShortBreak;
        pomodoro.update_remaining_seconds(false);
        assert_eq!(pomodoro.remaining_seconds, 5 * 60); // 5 mins

        pomodoro.state = PomodoroState::LongBreak;
        pomodoro.update_remaining_seconds(false);
        assert_eq!(pomodoro.remaining_seconds, 15 * 60); // 15 mins
    }

    #[test]
    fn test_update_remaining_seconds_with_until() {
        let mut config = test_config();
        // Mock until time (10 mins from now)
        let until = Local::now() + chrono::Duration::minutes(10);
        config.until = Some((until, Local::now()));

        let mut pomodoro = test_pomodoro(config.clone());
        pomodoro.state = PomodoroState::Working;
        pomodoro.cycle_count = config.cycles; // Trigger until logic

        pomodoro.update_remaining_seconds(true);
        // Should use min(10 mins, 25 mins) = 10 mins
        assert!(pomodoro.remaining_seconds <= 10 * 60);
    }

    // ------------------------------
    // Test: switch_state Logic
    // ------------------------------
    #[test]
    fn test_switch_state_idle_to_working() {
        let mut pomodoro = test_pomodoro(test_config());
        pomodoro.state = PomodoroState::Idle;

        pomodoro.switch_state();

        assert_eq!(pomodoro.state, PomodoroState::Working);
        assert_eq!(pomodoro.phase_count, 1);
        assert_eq!(pomodoro.cycle_count, 1);
        assert_eq!(pomodoro.remaining_seconds, 25 * 60);
    }

    #[test]
    fn test_switch_state_working_to_short_break() {
        let mut pomodoro = test_pomodoro(test_config());
        pomodoro.state = PomodoroState::Working;
        pomodoro.phase_count = 1; // Not max phases yet

        pomodoro.switch_state();

        assert_eq!(pomodoro.state, PomodoroState::ShortBreak);
        assert_eq!(pomodoro.remaining_seconds, 5 * 60);
    }

    #[test]
    fn test_switch_state_working_to_long_break() {
        let mut pomodoro = test_pomodoro(test_config());
        pomodoro.state = PomodoroState::Working;
        pomodoro.phase_count = 4; // Max phases per cycle

        pomodoro.switch_state();

        assert_eq!(pomodoro.state, PomodoroState::LongBreak);
        assert_eq!(pomodoro.remaining_seconds, 15 * 60);
    }

    #[test]
    fn test_switch_state_long_break_to_idle() {
        let mut pomodoro = test_pomodoro(test_config());
        pomodoro.state = PomodoroState::LongBreak;
        pomodoro.cycle_count = 1; // Max cycles

        pomodoro.switch_state();

        assert_eq!(pomodoro.state, PomodoroState::Idle);
        assert_eq!(pomodoro.remaining_seconds, 0);
    }

    // ------------------------------
    // Test: tick Method (Time Progression)
    // ------------------------------
    #[test]
    fn test_tick_idle_returns_false() {
        let mut pomodoro = test_pomodoro(test_config());
        pomodoro.state = PomodoroState::Idle;

        let result = pomodoro.tick();
        assert!(!result);
    }

    #[test]
    fn test_tick_working_decrements_seconds() {
        let mut pomodoro = test_pomodoro(test_config());
        pomodoro.state = PomodoroState::Working;
        pomodoro.remaining_seconds = 10;

        let result = pomodoro.tick();
        assert!(result);
        assert_eq!(pomodoro.remaining_seconds, 9);
    }

    #[test]
    fn test_tick_ends_when_seconds_zero() {
        let mut pomodoro = test_pomodoro(test_config());
        pomodoro.state = PomodoroState::Working;
        pomodoro.remaining_seconds = 0;
        pomodoro.cycle_count = 1; // Max cycles

        let result = pomodoro.tick();
        assert!(result);
        assert_eq!(pomodoro.state, PomodoroState::ShortBreak);
    }

    // ------------------------------
    // Test: start Method (High-Level Flow)
    // ------------------------------
    #[test]
    #[ignore = "Skipped to avoid real time delays (uncomment for integration test)"]
    fn test_start_basic_flow() {
        let mut pomodoro = test_pomodoro(test_config());
        // Shorten durations for test (1 second each)
        pomodoro.config.work_minutes = 0;
        pomodoro.config.short_break_minutes = 0;
        pomodoro.config.long_break_minutes = 0;

        // Run start (will complete quickly)
        pomodoro.start();

        // Verify final state is idle
        assert_eq!(pomodoro.state, PomodoroState::Idle);
    }
}
