use nix::pty::{openpty, OpenptyResult};
use std::io::{self, Read, Write};
use std::os::unix::io::{AsRawFd, FromRawFd, OwnedFd, RawFd};

use crate::error::{Result, TermmateError};
use crate::pty::winsize;

pub struct PtyMaster {
    master_fd: OwnedFd,
    slave_fd: Option<OwnedFd>,
}

impl PtyMaster {
    pub fn new() -> Result<Self> {
        let OpenptyResult { master, slave } =
            openpty(None, None).map_err(TermmateError::PtyCreation)?;

        Ok(Self {
            master_fd: master,
            slave_fd: Some(slave),
        })
    }

    pub fn master_fd(&self) -> RawFd {
        self.master_fd.as_raw_fd()
    }

    pub fn slave_fd(&self) -> RawFd {
        self.slave_fd
            .as_ref()
            .map(|fd| fd.as_raw_fd())
            .unwrap_or(-1)
    }

    /// Close the slave fd (to be called after fork in parent)
    pub fn close_slave(&mut self) -> Result<()> {
        self.slave_fd = None;
        Ok(())
    }

    /// Set window size on the PTY
    pub fn set_window_size(&self, rows: u16, cols: u16) -> Result<()> {
        winsize::set_window_size(self.master_fd.as_raw_fd(), rows, cols)
    }

    /// Read from PTY master
    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        let fd = self.master_fd.as_raw_fd();
        let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
        let result = file.read(buf);
        // Don't close the fd when file is dropped
        std::mem::forget(file);
        result
    }

    /// Write to PTY master
    pub fn write_all(&self, buf: &[u8]) -> io::Result<()> {
        let fd = self.master_fd.as_raw_fd();
        let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
        let result = file.write_all(buf);
        std::mem::forget(file);
        result
    }

    /// Forward a signal to the child process group
    pub fn forward_signal(&self, signal: i32) -> Result<()> {
        let fd = self.master_fd.as_raw_fd();
        let pgrp = unsafe { nix::libc::tcgetpgrp(fd) };
        if pgrp > 0 {
            unsafe {
                nix::libc::killpg(pgrp, signal);
            }
        }
        Ok(())
    }

    /// Set non-blocking mode
    pub fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        use nix::fcntl::{fcntl, FcntlArg, OFlag};

        let fd = self.master_fd.as_raw_fd();
        let flags =
            fcntl(fd, FcntlArg::F_GETFL).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

        let mut flags = OFlag::from_bits_truncate(flags);
        if nonblocking {
            flags.insert(OFlag::O_NONBLOCK);
        } else {
            flags.remove(OFlag::O_NONBLOCK);
        }

        fcntl(fd, FcntlArg::F_SETFL(flags)).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

        Ok(())
    }
}

impl AsRawFd for PtyMaster {
    fn as_raw_fd(&self) -> RawFd {
        self.master_fd.as_raw_fd()
    }
}
