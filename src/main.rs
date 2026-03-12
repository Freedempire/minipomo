use chrono::{DateTime, Local, Timelike};
use std::env;
use std::fmt::{self, Display};
use std::io::{self, Write};
use std::process;
use std::thread;
use std::time;

const NOTIFY_DURATION: u64 = 1500;
const NOTIFY_TIMES: u32 = 3;

#[derive(Debug)]
struct Config {
    work_minutes: u32,
    short_break_minutes: u32,
    long_break_minutes: u32,
    phases_per_cycle: u32,
    cycles: u32,
    until: Option<(DateTime<Local>, DateTime<Local>)>,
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
    fn try_new() -> Result<Self, CommandError> {
        let mut config = Config::default();
        let args: Vec<String> = env::args().collect();

        if args.len() == 1 {
            Ok(Self::default())
        } else if args.len() % 2 == 0 {
            Err(CommandError::OptionError(
                "Invalid command: Every option should be paired with a value".into(),
            ))
        } else {
            for [option, value] in (&args[1..]).as_chunks().0 {
                match option.to_lowercase().as_str() {
                    "-w" | "--work" => config.work_minutes = Self::parse_value(value)?,
                    "-s" | "--short-break" => {
                        config.short_break_minutes = Self::parse_value(value)?
                    }
                    "-l" | "--long-break" => config.long_break_minutes = Self::parse_value(value)?,
                    "-p" | "--phases" => config.phases_per_cycle = Self::parse_value(value)?,
                    "-c" | "--cycles" => config.cycles = Self::parse_value(value)?,
                    "-u" | "--until" => config.until = Some(Self::parse_time(value)?),
                    wrong_option => Err(CommandError::OptionError(format!(
                        "Invalid option: Incompatible option (`{wrong_option}`) used."
                    )))?,
                }
            }

            if let Some((until, now)) = config.until {
                let total_seconds_per_cycle = (config.work_minutes * 60 * config.phases_per_cycle
                    + config.short_break_minutes * 60 * (config.phases_per_cycle - 1)
                    + config.long_break_minutes * 60)
                    as f64
                    + (config.phases_per_cycle * 2 * NOTIFY_DURATION as u32 * NOTIFY_TIMES) as f64
                        / 1000.0;
                let diff = (until - now).as_seconds_f64();
                let cycles = ((diff + (NOTIFY_DURATION as u32 * NOTIFY_TIMES) as f64 / 1000.0)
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
                        "Invalid value: The duration value cannot be 0".into(),
                    ))
                }
            }
            Err(_) => Err(CommandError::ValueError(format!(
                "Invalid value: The duration value should be an integer > 0, found: `{}`",
                value
            ))),
        }
    }

    fn parse_time(value: &str) -> Result<(DateTime<Local>, DateTime<Local>), CommandError> {
        let (hour, minute) = match value.split(':').collect::<Vec<&str>>().as_slice() {
            &[hour, minute] => (hour, minute),
            &[hour] => (hour, "0"),
            _ => {
                return Err(CommandError::ValueError(format!(
                    "Invalid value: The until time format should be \"hour[:minute]\", found: `{}`",
                    value
                )));
            }
        };

        let hour = match hour.parse::<u32>() {
            Ok(h) if h < 24 => h,
            _ => {
                return Err(CommandError::ValueError(format!(
                    "Invalid value: The hour value should be a positive integer < 24, found: `{}`",
                    value
                )));
            }
        };

        let minute = match minute.parse::<u32>() {
            Ok(m) if m < 60 => m,
            _ => {
                return Err(CommandError::ValueError(format!(
                    "Invalid value: The minute value should be a positive integer < 60, found: `{}`",
                    value
                )));
            }
        };

        let now = Local::now() + chrono::Duration::minutes(1); // `until` should at least more than 1min.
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

    fn get_state_duration(&self, state: &PomodoroState) -> u32 {
        match state {
            PomodoroState::Working => self.work_minutes,
            PomodoroState::ShortBreak => self.short_break_minutes,
            PomodoroState::LongBreak => self.long_break_minutes,
            _ => panic!("Invalid state to getting duration: {state}"),
        }
    }

    fn help() {
        println!(
            "\nUsage: minipomo [OPTIONS] --work <WORK>

Options:
  -w, --work <WORK>      Duration of work
  -s, --short <SHORT>    Duration of short break
  -l, --long <LONG>      Duration of long break
  -p, --phases <PHASES>  Phases per cycle
  -c, --cycles <CYCLES>  Cycles to run
  -u, --until <UNTIL>    Pomodoro until hour[:minute] (24-hour clock;
                         should be at least 1 minute later than current time,
                         otherwise it will be the time in 1 day later)"
        );
    }

    fn print_error(error: CommandError) -> ! {
        println!("\n{error}");
        Self::help();
        process::exit(0)
    }
}

enum CommandError {
    OptionError(String),
    ValueError(String),
    InputError,
}

impl Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::OptionError(string) => write!(f, "{}", string),
            CommandError::ValueError(string) => write!(f, "{}", string),
            CommandError::InputError => write!(f, "Input Error"),
        }
    }
}

#[derive(Debug, Default, PartialEq)]
enum PomodoroState {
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

#[derive(Debug, Default)]
struct Pomodoro {
    config: Config,
    state: PomodoroState,
    remaining_seconds: u32,
    phase_count: u32,
    cycle_count: u32,
}

impl Pomodoro {
    fn new(config: Config) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    fn reset(&mut self) {
        self.state = PomodoroState::Idle;
        self.remaining_seconds = 0;
        self.phase_count = 0;
        self.cycle_count = 0;
    }

    fn start(&mut self) {
        hide_cursor();
        match self.state {
            PomodoroState::Idle => {
                self.switch_state();

                while self.tick() {
                    self.show_state();
                }
            }
            _ => (),
        }
        show_cursor();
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
                    thread::sleep(time::Duration::from_secs(1)); // The last second (0~-1s)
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
        match self.state {
            PomodoroState::Idle | PomodoroState::ShortBreak => {
                if self.state == PomodoroState::Idle {
                    self.cycle_count += 1;
                }

                if self.state == PomodoroState::ShortBreak {
                    self.notify(
                        NOTIFY_TIMES,
                        "Short break is over. It's time to get back to work!",
                        NOTIFY_DURATION,
                    );
                }

                self.state = PomodoroState::Working;
                self.phase_count += 1;
            }
            PomodoroState::Working => {
                if self.phase_count == self.config.phases_per_cycle {
                    self.notify(NOTIFY_TIMES, "Take a long break!", NOTIFY_DURATION);
                    self.state = PomodoroState::LongBreak;
                } else {
                    self.notify(NOTIFY_TIMES, "Take a short break!", NOTIFY_DURATION);
                    self.state = PomodoroState::ShortBreak;
                }
            }
            PomodoroState::LongBreak => {
                if self.cycle_count == self.config.cycles {
                    self.notify(NOTIFY_TIMES, "All cycles have finished!", NOTIFY_DURATION);
                    self.reset();
                } else {
                    self.notify(
                        NOTIFY_TIMES,
                        "Current cycle is finished, starting the next round!",
                        NOTIFY_DURATION,
                    );
                    self.state = PomodoroState::Working;
                    self.phase_count = 1;
                    self.cycle_count += 1;
                }
            }
        }

        self.update_remaining_seconds();
    }

    fn update_remaining_seconds(&mut self) {
        match self.state {
            PomodoroState::Idle => (),
            _ => {
                if let Some((until, _)) = self.config.until
                    && self.cycle_count == self.config.cycles
                {
                    let now = Local::now();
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

        print(&content, true);
    }

    fn notify(&self, times: u32, message: &str, duration: u64) {
        print(&message, true);

        for _ in 0..times {
            beep();
            thread::sleep(time::Duration::from_millis(duration));
        }
    }
}

fn print(content: &str, _override: bool) {
    // 核心组合：
    // \r        - 光标回到行首
    // \x1B[K    - 清空当前行所有内容（行首到行尾）
    // {}        - 新的输出内容
    let output;

    if _override {
        output = format!("\r\x1B[K{}", content);
    } else {
        output = format!("{}", content);
    }
    // clear_screen();
    // 输出并强制刷新，避免缓冲
    print!("{}", output);
    io::stdout().flush().unwrap();
}

fn beep() {
    io::stdout().flush().unwrap();
    print!("{}", '\x07');
    io::stdout().flush().unwrap();
}

fn hide_cursor() {
    print!("\x1B[?25l"); // ANSI 转义序列：隐藏光标
    io::stdout().flush().unwrap();
}

fn show_cursor() {
    print!("\x1B[?25h"); // ANSI 转义序列：显示光标
    io::stdout().flush().unwrap();
}

fn clear_screen() {
    // Clear the entire screen and move cursor to top-left.
    print!("\x1b[2J\x1b[H");
    // Flush cache.
    io::stdout().flush().unwrap();
}

fn get_input() -> Result<String, CommandError> {
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => Ok(input.trim().to_lowercase()),
        Err(_) => Err(CommandError::InputError),
    }
}

fn main() {
    clear_screen();
    println!("A minimal Pomodoro CLI written in Rust.");
    let config = Config::try_new().unwrap_or_else(|error| Config::print_error(error));
    let mut pomodoro = Pomodoro::new(config);
    // dbg!("{:#?}", &pomodoro);
    loop {
        pomodoro.start();
        print(
            "\nDo you want to start a new round (Using the same config) [y/n]: ",
            false,
        );
        match get_input() {
            Ok(input) => {
                if input == "y" || input == "yes" {
                    println!("New cycle started!");
                } else {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}
