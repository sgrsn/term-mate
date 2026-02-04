use nix::libc::{ioctl, winsize, TIOCGWINSZ, TIOCSWINSZ};
use std::io;
use std::os::unix::io::{AsRawFd, RawFd};

use crate::error::{Result, TermmateError};

/// Get terminal window size from stdin
pub fn get_terminal_size() -> Result<(u16, u16)> {
    get_window_size(io::stdin().as_raw_fd())
}

/// Get window size for a specific file descriptor
pub fn get_window_size(fd: RawFd) -> Result<(u16, u16)> {
    let mut ws = winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };

    let result = unsafe { ioctl(fd, TIOCGWINSZ, &mut ws) };

    if result == -1 {
        return Err(TermmateError::WindowSize(nix::Error::last()));
    }

    Ok((ws.ws_row, ws.ws_col))
}

/// Set window size for a file descriptor
pub fn set_window_size(fd: RawFd, rows: u16, cols: u16) -> Result<()> {
    let ws = winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };

    let result = unsafe { ioctl(fd, TIOCSWINSZ, &ws) };

    if result == -1 {
        return Err(TermmateError::WindowSize(nix::Error::last()));
    }

    Ok(())
}
