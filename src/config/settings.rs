use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::config::cli::Cli;
use crate::error::{Result, TermmateError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub general: GeneralConfig,
    #[serde(default)]
    pub animation: AnimationConfig,
    #[serde(default)]
    pub display: DisplayConfig,
    #[serde(default)]
    pub shell: ShellConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            animation: AnimationConfig::default(),
            display: DisplayConfig::default(),
            shell: ShellConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    #[serde(default = "default_animation")]
    pub default_animation: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_log_level")]
    pub log_level: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            default_animation: default_animation(),
            enabled: true,
            log_level: default_log_level(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationConfig {
    #[serde(default = "default_fps")]
    pub fps: f32,
    #[serde(default = "default_animations_dir")]
    pub animations_dir: String,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            fps: default_fps(),
            animations_dir: default_animations_dir(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    #[serde(default = "default_position")]
    pub position: String,
    #[serde(default)]
    pub margin_x: usize,
    #[serde(default)]
    pub margin_y: usize,
    #[serde(default = "default_true")]
    pub disable_in_alternate_screen: bool,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            position: default_position(),
            margin_x: 0,
            margin_y: 0,
            disable_in_alternate_screen: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShellConfig {
    pub shell: Option<String>,
    #[serde(default)]
    pub shell_args: Vec<String>,
}

fn default_animation() -> String {
    "neko".to_string()
}

fn default_true() -> bool {
    true
}

fn default_log_level() -> String {
    "warn".to_string()
}

fn default_fps() -> f32 {
    10.0
}

fn default_animations_dir() -> String {
    "animations".to_string()
}

fn default_position() -> String {
    "bottom_right".to_string()
}

impl Config {
    pub fn load(cli: &Cli) -> Result<Self> {
        let config_path = cli.config.clone().or_else(Self::default_config_path);

        let mut config = if let Some(ref path) = config_path {
            if path.exists() {
                let content = std::fs::read_to_string(path).map_err(TermmateError::Io)?;
                toml::from_str(&content).map_err(|e| TermmateError::ConfigParse {
                    path: path.display().to_string(),
                    source: e,
                })?
            } else {
                Config::default()
            }
        } else {
            Config::default()
        };

        // Override with CLI options
        if let Some(ref anim) = cli.animation {
            config.general.default_animation = anim.clone();
        }
        if let Some(ref dir) = cli.animations_dir {
            let resolved = if dir.is_absolute() {
                dir.clone()
            } else {
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .join(dir)
            };
            config.animation.animations_dir = resolved.to_string_lossy().to_string();
        }
        if let Some(fps) = cli.fps {
            config.animation.fps = fps;
        }
        if cli.no_animation {
            config.general.enabled = false;
        }
        if let Some(ref shell) = cli.shell {
            config.shell.shell = Some(shell.clone());
        }

        Ok(config)
    }

    fn default_config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("termmate").join("config.toml"))
    }

    pub fn animations_dir(&self) -> PathBuf {
        let anim_dir = &self.animation.animations_dir;
        if PathBuf::from(anim_dir).is_absolute() {
            PathBuf::from(anim_dir)
        } else {
            dirs::config_dir()
                .map(|p| p.join("termmate").join(anim_dir))
                .unwrap_or_else(|| PathBuf::from(anim_dir))
        }
    }
}
