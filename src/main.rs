use anyhow::{Context, Result};
use clap::Parser;
use std::io::{self, Write};

use termmate::animation::{default_animation, find_animation, Sprite};
use termmate::config::{Cli, Config};
use termmate::event_loop::EventLoop;
use termmate::pty::{get_terminal_size, spawn_child, PtyMaster};
use termmate::terminal::{raw_mode, RawModeGuard, Screen};

fn main() -> Result<()> {
    // Initialize logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    // Parse CLI arguments
    let cli = Cli::parse();

    // Load configuration
    let config = Config::load(&cli).context("Failed to load configuration")?;

    // Get terminal size
    let (rows, cols) = get_terminal_size().context("Failed to get terminal size")?;

    // Create screen model
    let screen = Screen::new(rows as usize, cols as usize);

    // Load animation
    let sprite = if config.general.enabled {
        let animation = find_animation(&config.general.default_animation, config.animations_dir())
            .unwrap_or_else(|_| default_animation());

        let mut sprite = Sprite::new(animation);
        sprite.update_position(rows as usize, cols as usize);
        Some(sprite)
    } else {
        None
    };

    // Create PTY
    let mut pty = PtyMaster::new().context("Failed to create PTY")?;

    // Set initial window size
    pty.set_window_size(rows, cols)
        .context("Failed to set PTY window size")?;

    // Get command to run
    let command = cli.get_command();

    // Spawn child process
    let child_pid = spawn_child(pty.slave_fd(), &command)
        .context("Failed to spawn child process")?;

    // Close slave fd in parent
    pty.close_slave().context("Failed to close PTY slave")?;

    // Enable raw mode (will be restored on drop)
    let _raw_mode_guard = RawModeGuard::new().context("Failed to enable raw mode")?;

    // Clear screen and hide cursor initially
    print!("\x1b[2J\x1b[H");
    io::stdout().flush()?;

    // Create and run event loop
    let mut event_loop = EventLoop::new(
        pty,
        child_pid,
        screen,
        sprite,
        config.animation.fps,
        config.general.enabled,
    )
    .context("Failed to create event loop")?;

    let result = event_loop.run();

    // Cleanup: show cursor and reset attributes
    print!("{}{}", raw_mode::show_cursor(), raw_mode::reset_attributes());
    io::stdout().flush()?;

    result.context("Event loop error")?;

    Ok(())
}
