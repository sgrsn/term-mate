use nix::libc::{dup2, STDERR_FILENO, STDIN_FILENO, STDOUT_FILENO};
use nix::sys::signal::{sigaction, SaFlags, SigAction, SigHandler, SigSet, Signal};
use nix::unistd::{close, execvp, fork, setsid, ForkResult, Pid};
use std::ffi::CString;
use std::os::unix::io::RawFd;

use crate::error::{Result, TermmateError};

/// Fork and exec a shell/command in the PTY slave
///
/// # Safety
/// This function performs fork() which is inherently unsafe in multi-threaded programs.
/// It should be called early before spawning any threads.
pub fn spawn_child(slave_fd: RawFd, command: &[String]) -> Result<Pid> {
    match unsafe { fork() }.map_err(TermmateError::Fork)? {
        ForkResult::Parent { child } => Ok(child),
        ForkResult::Child => {
            // Child process setup
            child_setup(slave_fd, command);
        }
    }
}

fn child_setup(slave_fd: RawFd, command: &[String]) -> ! {
    // Create new session (become session leader)
    if let Err(_) = setsid() {
        std::process::exit(1);
    }

    // Set controlling terminal
    unsafe {
        if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY, 0) < 0 {
            std::process::exit(1);
        }
    }

    // Redirect stdio to slave fd
    unsafe {
        dup2(slave_fd, STDIN_FILENO);
        dup2(slave_fd, STDOUT_FILENO);
        dup2(slave_fd, STDERR_FILENO);
    }

    // Close the original slave fd if it's not one of stdio
    if slave_fd > STDERR_FILENO {
        let _ = close(slave_fd);
    }

    // Reset signal handlers to default
    let default_action = SigAction::new(SigHandler::SigDfl, SaFlags::empty(), SigSet::empty());
    let _ = unsafe { sigaction(Signal::SIGINT, &default_action) };
    let _ = unsafe { sigaction(Signal::SIGQUIT, &default_action) };
    let _ = unsafe { sigaction(Signal::SIGTSTP, &default_action) };
    let _ = unsafe { sigaction(Signal::SIGTTIN, &default_action) };
    let _ = unsafe { sigaction(Signal::SIGTTOU, &default_action) };
    let _ = unsafe { sigaction(Signal::SIGCHLD, &default_action) };

    // Prepare command for exec
    let cmd = if command.is_empty() {
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string())
    } else {
        command[0].clone()
    };

    let c_cmd = CString::new(cmd.as_str()).unwrap_or_else(|_| CString::new("/bin/sh").unwrap());

    let args: Vec<CString> = if command.is_empty() {
        vec![c_cmd.clone()]
    } else {
        command
            .iter()
            .map(|s| CString::new(s.as_str()).unwrap_or_else(|_| CString::new("").unwrap()))
            .collect()
    };

    // Execute the shell/command
    match execvp(&c_cmd, &args) {
        Ok(_) => unreachable!(),
        Err(_) => std::process::exit(127),
    }
}
