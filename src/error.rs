use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TermmateError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("PTY error: {0}")]
    Pty(String),

    #[error("Failed to create PTY: {0}")]
    PtyCreation(#[source] nix::Error),

    #[error("Failed to fork process: {0}")]
    Fork(#[source] nix::Error),

    #[error("Failed to execute shell '{shell}': {source}")]
    Exec {
        shell: String,
        #[source]
        source: nix::Error,
    },

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Failed to parse config file '{path}': {source}")]
    ConfigParse {
        path: String,
        #[source]
        source: toml::de::Error,
    },

    #[error("Animation file not found: {0}")]
    AnimationNotFound(String),

    #[error("Invalid animation format in '{path}': {message}")]
    AnimationFormat { path: String, message: String },

    #[error("Terminal error: {0}")]
    Terminal(String),

    #[error("Window size error: {0}")]
    WindowSize(#[source] nix::Error),

    #[error("Nix error: {0}")]
    Nix(#[from] nix::Error),
}

pub type Result<T> = std::result::Result<T, TermmateError>;
