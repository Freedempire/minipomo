# Minipomo: Rust Best Practices Optimization

单文件的极简版 Pomodoro CLI 整体逻辑清晰、功能完整，但从**代码可维护性、鲁棒性、用户体验、Rust 最佳实践**角度，存在不少可优化的点。下面分模块梳理问题，并给出具体的改进方案和代码示例。

## 一、核心问题与改进建议

### 1. 错误处理：`panic!` 滥用 + 退出逻辑不规范

#### 问题点

- `Config::get_state_duration` 中用 `panic!` 处理无效状态（`panic!` 会导致程序崩溃，而非优雅退出）；
- `Config::print_error` 中用 `process::exit(0)`（正常退出码）表示错误，不符合 Unix 规范（错误应返回非 0 码，如 1）；
- 缺少对 `unwrap()` 的错误处理（如 `until.with_hour(hour).unwrap()` 可能 panic）。

#### 改进方案

- 用 `Result` 替代 `panic!`，让错误可被上层捕获；
- 错误退出码改为 `process::exit(1)`；
- 对所有 `unwrap()` 替换为 `match`/`if let Some`，避免运行时 panic。

```Rust

// 改进 Config::get_state_duration
fn get_state_duration(&self, state: &PomodoroState) -> Result<u32, CommandError> {
    match state {
        PomodoroState::Working => Ok(self.work_minutes),
        PomodoroState::ShortBreak => Ok(self.short_break_minutes),
        PomodoroState::LongBreak => Ok(self.long_break_minutes),
        _ => Err(CommandError::ValueError(format!(
            "Invalid state to get duration: {state}"
        ))),
    }
}

// 改进 Config::print_error
fn print_error(error: CommandError) -> ! {
    eprintln!("\nError: {error}"); // 用 eprintln! 输出到标准错误流
    Self::help();
    process::exit(1); // 错误退出码
}

// 改进 parse_time 中的 unwrap
let until = now
    .with_hour(hour)
    .ok_or_else(|| CommandError::ValueError(format!("Invalid hour: {hour}")))?
    .with_minute(minute)
    .ok_or_else(|| CommandError::ValueError(format!("Invalid minute: {minute}")))?
    .with_second(0)
    .ok_or_else(|| CommandError::ValueError("Failed to set second to 0".into()))?;
```

### 2. 代码组织结构：职责混乱 + 耦合过高

#### 问题点

- `Config` 既负责参数解析，又负责错误打印、帮助信息输出，还依赖 `PomodoroState`，违反**单一职责原则**；
- `Pomodoro` 结构体与 `Config` 强耦合，且包含大量 UI 逻辑（`show_state`/`notify`）；
- 全局函数（`print`/`beep`/`hide_cursor`）散落，无统一封装。

#### 改进方案

- 拆分模块（即使单文件也可通过 `mod` 划分逻辑）：
  - `mod config`：仅负责配置解析、参数验证；
  - `mod pomodoro`：负责番茄钟的状态管理、计时逻辑；
  - `mod ui`：负责所有终端交互（打印、光标、提示音、清屏）；
  - `mod error`：统一错误类型定义。

```Rust

// 单文件内拆分模块示例
mod error {
    use std::fmt;

    #[derive(Debug)]
    pub enum CommandError {
        OptionError(String),
        ValueError(String),
        InputError,
        StateError(String), // 新增状态错误类型
    }

    impl fmt::Display for CommandError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::OptionError(s) => write!(f, "Invalid option: {s}"),
                Self::ValueError(s) => write!(f, "Invalid value: {s}"),
                Self::InputError => write!(f, "Failed to read input"),
                Self::StateError(s) => write!(f, "Invalid state: {s}"),
            }
        }
    }

    impl std::error::Error for CommandError {} // 实现 Error trait，符合 Rust 规范
}

mod config {
    use super::error::CommandError;
    use chrono::{DateTime, Local, Timelike};
    use std::env;

    // 把 Config 结构体和相关方法移到这里
    // ...
}

mod ui {
    use std::io::{self, Write};

    // 把 print/beep/hide_cursor/show_cursor/clear_screen 移到这里
    // 封装为 UI 工具类
    pub struct Terminal;

    impl Terminal {
        pub fn print(content: &str, override_line: bool) {
            let output = if override_line {
                format!("\r\x1B[K{}", content)
            } else {
                content.to_string()
            };
            print!("{}", output);
            io::stdout().flush().unwrap();
        }

        pub fn beep() {
            io::stdout().flush().unwrap();
            print!("{}", '\x07');
            io::stdout().flush().unwrap();
        }

        // 其他 UI 方法...
    }
}

mod pomodoro {
    use super::config::Config;
    use super::error::CommandError;
    use super::ui::Terminal;
    use chrono::Local;
    use std::thread;
    use std::time;

    // 把 Pomodoro 结构体和相关方法移到这里
    // ...
}
```

### 3. 用户体验：交互不友好 + 提示不清晰

#### 问题点

- 计时过程中无法中断（如按 Ctrl+C 退出时，光标未恢复、终端未清理）；
- `notify` 方法仅打印文字 + 蜂鸣，无视觉提示；
- 帮助信息中的选项说明错误（`--short` 对应代码中的 `--short-break`，但帮助信息写的是 `--short <SHORT>`）；
- 计时结束后询问是否继续时，输入非 `y/yes` 直接退出，无确认提示；
- 清屏后直接打印信息，无欢迎语/使用提示。

#### 改进方案

- 捕获 SIGINT 信号（Ctrl+C），优雅退出并恢复终端状态；
- 优化通知逻辑，增加视觉提示（如彩色文字、分隔线）；
- 修正帮助信息，保持与代码参数一致；
- 增加退出确认提示；
- 优化计时显示格式（如补零、进度条）。

```Rust

// 1. 捕获 SIGINT 信号（需添加 signal-hook 依赖）
// Cargo.toml: signal-hook = "0.3"
use signal_hook::{consts::SIGINT, iterator::Signals};
use std::sync::atomic::{AtomicBool, Ordering};

static TERMINATE: AtomicBool = AtomicBool::new(false);

// 在 main 函数开头初始化信号处理
fn init_signal_handler() {
    let mut signals = Signals::new(&[SIGINT]).unwrap();
    std::thread::spawn(move || {
        for _ in signals.forever() {
            TERMINATE.store(true, Ordering::SeqCst);
            ui::Terminal::show_cursor();
            ui::Terminal::print("\nPomodoro stopped by user!\n", false);
            std::process::exit(0);
        }
    });
}

// 2. 计时循环中检查终止信号
fn tick(&mut self) -> bool {
    if TERMINATE.load(Ordering::SeqCst) {
        return false;
    }
    // 原有逻辑...
}

// 3. 优化帮助信息
fn help() {
    println!(
        "\nUsage: minipomo [OPTIONS]

Options:
  -w, --work <WORK>      Duration of work (minutes, default: 25)
  -s, --short-break <SHORT>    Duration of short break (minutes, default: 5)
  -l, --long-break <LONG>      Duration of long break (minutes, default: 15)
  -p, --phases <PHASES>  Phases per cycle (default: 4)
  -c, --cycles <CYCLES>  Cycles to run (default: 1)
  -u, --until <UNTIL>    Pomodoro until hour[:minute] (24-hour clock;
                         should be at least 1 minute later than current time,
                         otherwise it will be the time in 1 day later)
  -h, --help             Show this help message
"
    );
}

// 4. 优化退出确认
match get_input() {
    Ok(input) => match input.as_str() {
        "y" | "yes" => {
            ui::Terminal::clear_screen();
            println!("New cycle started!");
        }
        "n" | "no" => break,
        _ => {
            ui::Terminal::print("\nInvalid input, please enter y/yes or n/no: ", false);
            continue;
        }
    },
    Err(_) => break,
}
```

### 4. 性能与资源管理：不必要的阻塞 + 资源泄漏

#### 问题点

- `tick` 方法中每次休眠 1 秒，且在剩余秒数为 0 时额外休眠 1 秒（导致计时多 1 秒）；
- `notify` 方法中循环蜂鸣时，未检查终止信号；
- 终端光标隐藏后，若程序异常退出，光标无法恢复（资源泄漏）。

#### 改进方案

- 修正计时逻辑，移除多余的休眠；
- 所有循环中添加终止信号检查；
- 使用 `Drop` trait 自动恢复终端状态。

```Rust

// 1. 修正 tick 方法的计时逻辑
fn tick(&mut self) -> bool {
    if TERMINATE.load(Ordering::SeqCst) {
        return false;
    }

    match self.state {
        PomodoroState::Idle => false,
        _ => {
            if self.remaining_seconds > 0 {
                self.remaining_seconds -= 1;
                thread::sleep(time::Duration::from_secs(1));
                true
            } else {
                // 移除多余的休眠
                self.switch_state();
                self.state != PomodoroState::Idle
            }
        }
    }
}

// 2. 实现 Drop trait 恢复终端状态
impl Drop for Pomodoro {
    fn drop(&mut self) {
        ui::Terminal::show_cursor();
    }
}

// 3. notify 方法中检查终止信号
fn notify(&self, times: u32, message: &str, duration: u64) {
    ui::Terminal::print(&format!("\n⚠️  {}\n", message), true);

    for _ in 0..times {
        if TERMINATE.load(Ordering::SeqCst) {
            break;
        }
        ui::Terminal::beep();
        thread::sleep(time::Duration::from_millis(duration));
    }
}
```

### 5. 类型安全与可维护性：魔法常量 + 硬编码

#### 问题点

- 魔法常量（`NOTIFY_DURATION`/`NOTIFY_TIMES`）直接定义在全局，无上下文；
- `PomodoroState` 的 `Display` 实现硬编码字符串，易出错；
- 计时单位混用（秒/毫秒/分钟），易混淆；
- 缺少单元测试。

#### 改进方案

- 将魔法常量封装到 `Config` 或单独的常量模块；
- 为 `PomodoroState` 关联静态字符串，避免硬编码；
- 统一计时单位（如内部统一用秒）；
- 添加单元测试（如参数解析、时间计算）。

```Rust

// 1. 封装魔法常量
mod constants {
    pub const NOTIFY_DURATION_MS: u64 = 1500;
    pub const NOTIFY_TIMES: u32 = 3;
    pub const MIN_UNTIL_DELAY_MINUTES: i64 = 1;
}

// 2. 优化 PomodoroState
#[derive(Debug, Default, PartialEq)]
enum PomodoroState {
    #[default]
    Idle,
    Working,
    ShortBreak,
    LongBreak,
}

impl PomodoroState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Working => "Working",
            Self::ShortBreak => "Short Break",
            Self::LongBreak => "Long Break",
        }
    }
}

impl std::fmt::Display for PomodoroState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

// 3. 统一计时单位
impl Config {
    // 转换为秒
    fn get_state_duration_seconds(&self, state: &PomodoroState) -> Result<u32, CommandError> {
        self.get_state_duration(state).map(|m| m * 60)
    }
}
```

## 二、其他细节优化

### 1. 输入验证

- 对 `--until` 参数，验证时间是否合理（如小时 0-23，分钟 0-59）；
- 对循环数/阶段数，限制最小值（如至少 1）。

### 2. 代码风格

- 遵循 Rust 命名规范（如 `_override` 改为 `override_line`，避免下划线开头）；
- 移除无用代码（如注释掉的 `dbg!`）；
- 添加文档注释（`///`），方便后续维护。

### 3. 依赖优化

- 仅保留必要的依赖（`chrono`），避免冗余；
- 若需跨平台兼容，替换 ANSI 转义序列为 `crossterm` 库（更通用）。

## 三、总结（核心改进点）

|优化维度|核心改进措施|
|---|---|
|错误处理|用 `Result` 替代 `panic!`，错误退出码改为 1，实现 `Error` trait|
|代码结构|单文件内拆分 `config`/`pomodoro`/`ui`/`error` 模块，遵循单一职责|
|用户体验|捕获 Ctrl+C 信号，优化帮助信息，增加退出确认，修正计时逻辑|
|资源管理|实现 `Drop` trait 恢复光标，所有循环检查终止信号|
|可维护性|封装魔法常量，统一计时单位，添加文档注释，遵循 Rust 命名规范|

## 四、最终建议

1. **短期**：优先修复 panic、错误退出码、计时逻辑错误等核心问题，优化用户交互；
2. **中期**：拆分模块（即使单文件也用 `mod` 划分），添加单元测试；
3. **长期**：若需扩展功能（如配置文件、跨平台提示音），可引入 `crossterm`（终端交互）、`config`（配置解析）等库。

整体而言，项目代码已经实现了番茄钟的核心功能，以上优化主要是让代码更符合 Rust 最佳实践，同时提升用户体验和可维护性。
