//! Contains functions that:
//! make, check, get the path, and init the config.

// The config is only read once the voice pipeline exists; until then these
// fields are unused.
#![allow(dead_code)]

use crate::{EXIT_FAILURE, exit_program};
use dirs;
use log::{error, info};
use serde::Deserialize;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Returns the full config path.
#[macro_export]
macro_rules! config_path {
    () => {
        dirs::config_dir()
            .unwrap()
            .join(PathBuf::from("n6918/fvcommand/config.toml"))
    };
}

/// Full program configuration, deserialized from `config.toml`.
///
/// Mirrors the documented keys in `res/config.toml` and `res/config.example.toml`.
#[derive(Debug, Deserialize)]
pub struct ProgramConfig {
    pub version: u32,
    pub wake_word: WakeWordConfig,
    pub audio: AudioConfig,
    pub transcription: TranscriptionConfig,
    pub matching: MatchingConfig,
    pub logging: LoggingConfig,
    /// Commands are optional so the minimal default config parses.
    #[serde(default)]
    pub commands: Vec<Command>,
}

/// Wake word detection settings (`[wake_word]` table).
#[derive(Debug, Deserialize)]
pub struct WakeWordConfig {
    pub word: String,
    pub threshold: f32,
    pub cooldown_ms: u64,
    pub enabled: bool,
}

/// Microphone capture settings (`[audio]` table).
#[derive(Debug, Deserialize)]
pub struct AudioConfig {
    pub input_device: String,
    /// Omitted to use the input device's default sample rate.
    pub sample_rate: Option<u32>,
    pub channels: u16,
    pub max_capture_seconds: f32,
    pub silence_timeout_seconds: f32,
    pub silence_threshold: f32,
    pub pre_roll_ms: u64,
}

/// Speech-to-text settings (`[transcription]` table).
#[derive(Debug, Deserialize)]
pub struct TranscriptionConfig {
    /// Empty means "use the default model path".
    pub model: String,
    pub language: String,
    pub threads: u32,
}

/// Phrase matching settings (`[matching]` table).
#[derive(Debug, Deserialize)]
pub struct MatchingConfig {
    pub mode: String,
    pub case_sensitive: bool,
    pub normalize: bool,
    pub fuzzy_threshold: f32,
}

/// Logging settings (`[logging]` table).
#[derive(Debug, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    /// Optional log file path; absent means console logging only.
    pub file: Option<String>,
}

/// A configured command and its phrases.
#[derive(Debug, Deserialize)]
pub struct Command {
    pub name: String,
    pub phrases: Vec<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub action: CommandAction,
}

fn default_true() -> bool {
    true
}

/// What a command does when its phrase is matched.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CommandAction {
    Exec {
        program: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        wait: bool,
    },
    OpenUrl {
        url: String,
    },
    Shell {
        command: String,
        #[serde(default)]
        wait: bool,
    },
    Builtin {
        name: String,
    },
}

/// Reads the config file and deserializes it into a [`ProgramConfig`].
/// Exits the program if the file cannot be read or parsed.
pub fn get_config() -> ProgramConfig {
    let path = config_path!();
    let contents = fs::read_to_string(&path).unwrap_or_else(|e| {
        error!("Cannot read config at {}: {e}", path.display());
        exit_program(EXIT_FAILURE);
    });

    toml::from_str(&contents).unwrap_or_else(|e| {
        error!("Cannot parse config at {}: {e}", path.display());
        exit_program(EXIT_FAILURE);
    })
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

#[cfg(test)]
mod tests {
    use super::ProgramConfig;

    #[test]
    fn bundled_configs_parse() {
        for config in [
            include_str!("../res/config.toml"),
            include_str!("../res/config.example.toml"),
        ] {
            let parsed: ProgramConfig = toml::from_str(config).unwrap();
            assert_eq!(parsed.version, 1);
        }
    }
}
