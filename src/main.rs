mod config;
mod ui;

use log::{debug, error, info, warn};

/// Use this when exiting the program successfully
pub static EXIT_SUCCESS: i32 = 0;
/// Use this when the program fails
pub static EXIT_FAILURE: i32 = 1;

/// Program exit function, use this instead of using `std::process::exit()` directly
pub fn exit_program(exit_code: i32) -> ! {
    info!("Exiting...");
    info!("Exited with exit code: {}", exit_code);
    std::process::exit(exit_code);
}

/// Program entry point, initializes everything and runs the logic.
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    info!("Logger initialized!");
    info!("Starting...");

    info!("Starting init config...");
    config::init_config();

    info!("Starting UI!");
    ui::main();

    exit_program(EXIT_SUCCESS);
}
