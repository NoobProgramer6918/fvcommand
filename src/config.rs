//! Contains functions that:
//! make, check, get the path, and init the config.
use crate::{EXIT_FAILURE, exit_program};
use dirs;
use log::{error, info};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use toml::Table;

/// Returns the full config path.
#[macro_export]
macro_rules! config_path {
    () => {
        dirs::config_dir()
            .unwrap()
            .join(PathBuf::from("n6918/fvcommand/config.toml"))
    };
}

/// Returns the program config as a TOML table.
#[macro_export]
macro_rules! get_config_table {
    () => {
        fs::read_to_string(config_path!())
            .unwrap()
            .parse::<Table>()
            .unwrap()
    };
}

/// Checks if config exists and returns a bool, use it in `if` statements.
pub fn config_exists() -> bool {
    fs::exists(config_path!()).unwrap()
}

/// Makes the parent directories of the config and writes the config itself
/// from `../res/config.toml`
fn make_config() {
    // If it isn't obvious this creates all the directories that are parents of the config file
    if fs::create_dir_all(config_path!().parent().unwrap()).is_err() {
        // Very bad and evil case scenario where is_err() so we gotta kill the program :(
        error!("Cannot create config directory");
        exit_program(EXIT_FAILURE);
    }

    let mut config_file = fs::File::create(config_path!()).unwrap();
    if config_file
        .write_all(include_bytes!("../res/config.toml"))
        .is_ok()
    {
        info!("Config file created!");
    } else {
        // Another very evil and bad case :(
        exit_program(EXIT_FAILURE);
    }
    drop(config_file);
}

/// One function that's ran in main, that checks for, and makes the config.
pub fn init_config() {
    if !config_exists() {
        make_config();
    }
}
