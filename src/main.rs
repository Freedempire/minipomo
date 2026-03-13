use minipomo::config::Config;
use minipomo::pomodoro::Pomodoro;
use minipomo::ui::Terminal;

fn main() {
    Terminal::clear_screen();
    println!("A minimal Pomodoro CLI written in Rust.");
    let config =
        Config::try_new().unwrap_or_else(|error| Terminal::print_error(error, Config::help));
    let mut pomodoro = Pomodoro::new(config);
    // dbg!("{:#?}", &pomodoro);
    loop {
        pomodoro.start();
        Terminal::print(
            "\nDo you want to start a new round (Using the same config) [y/n]: ",
            false,
        );
        match Terminal::get_input() {
            Ok(input) => {
                if input == "y" || input == "yes" {
                    println!("New cycle started!");
                } else {
                    // Any input other than "y"/"yes" will exit the app.
                    println!("Pomodoro exited!");
                    break;
                }
            }
            Err(_) => break,
        }
    }
}
