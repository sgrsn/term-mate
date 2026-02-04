use nix::sys::termios::{self, InputFlags, LocalFlags, SetArg, Termios};
use std::io;
use std::os::fd::BorrowedFd;
use std::os::unix::io::AsRawFd;
use std::sync::Mutex;

use crate::error::{Result, TermmateError};

static ORIGINAL_TERMIOS: Mutex<Option<Termios>> = Mutex::new(None);

pub struct RawModeGuard {
    _private: (),
}

impl RawModeGuard {
    pub fn new() -> Result<Self> {
        enable_raw_mode()?;
        Ok(Self { _private: () })
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        if let Err(e) = disable_raw_mode() {
            eprintln!("Warning: Failed to restore terminal: {}", e);
        }
    }
}

fn enable_raw_mode() -> Result<()> {
    let stdin = io::stdin();
    let fd = stdin.as_raw_fd();
    let borrowed_fd = unsafe { BorrowedFd::borrow_raw(fd) };

    let original = termios::tcgetattr(&borrowed_fd)
        .map_err(|e| TermmateError::Terminal(format!("tcgetattr failed: {}", e)))?;

    {
        let mut guard = ORIGINAL_TERMIOS.lock().unwrap();
        *guard = Some(original.clone());
    }

    let mut raw = original;

    // Input flags: disable CR-to-NL, disable input flow control
    raw.input_flags
        .remove(InputFlags::ICRNL | InputFlags::IXON | InputFlags::IXOFF | InputFlags::ISTRIP);

    // Local flags: disable echo, canonical mode, signals, extended processing
    raw.local_flags.remove(
        LocalFlags::ECHO
            | LocalFlags::ICANON
            | LocalFlags::ISIG
            | LocalFlags::IEXTEN
            | LocalFlags::ECHONL,
    );

    termios::tcsetattr(&borrowed_fd, SetArg::TCSANOW, &raw)
        .map_err(|e| TermmateError::Terminal(format!("tcsetattr failed: {}", e)))?;

    Ok(())
}

fn disable_raw_mode() -> Result<()> {
    let stdin = io::stdin();
    let fd = stdin.as_raw_fd();
    let borrowed_fd = unsafe { BorrowedFd::borrow_raw(fd) };

    let guard = ORIGINAL_TERMIOS.lock().unwrap();
    if let Some(ref original) = *guard {
        termios::tcsetattr(&borrowed_fd, SetArg::TCSANOW, original)
            .map_err(|e| TermmateError::Terminal(format!("tcsetattr restore failed: {}", e)))?;
    }
    Ok(())
}

/// Hide cursor
pub fn hide_cursor() -> &'static str {
    "\x1b[?25l"
}

/// Show cursor
pub fn show_cursor() -> &'static str {
    "\x1b[?25h"
}

/// Reset all attributes
pub fn reset_attributes() -> &'static str {
    "\x1b[0m"
}
