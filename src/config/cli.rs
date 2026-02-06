use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "termmate")]
#[command(author, version, about = "ASCII animation companion for your terminal")]
pub struct Cli {
    /// Animation to display (name or path to .toml file)
    #[arg(short, long)]
    pub animation: Option<String>,

    /// Directory to search for animations
    #[arg(long, value_name = "DIR")]
    pub animations_dir: Option<PathBuf>,

    /// Frames per second
    #[arg(long)]
    pub fps: Option<f32>,

    /// Disable animation
    #[arg(long)]
    pub no_animation: bool,

    /// Config file path
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// Shell to spawn (overrides $SHELL)
    #[arg(long)]
    pub shell: Option<String>,

    /// Command to run instead of interactive shell
    #[arg(trailing_var_arg = true)]
    pub command: Vec<String>,
}

impl Cli {
    pub fn get_command(&self) -> Vec<String> {
        if !self.command.is_empty() {
            self.command.clone()
        } else if let Some(ref shell) = self.shell {
            vec![shell.clone()]
        } else {
            vec![std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string())]
        }
    }
}
