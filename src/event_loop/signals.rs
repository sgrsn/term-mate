use mio::{Interest, Registry, Token};
use signal_hook::consts::{SIGCHLD, SIGINT, SIGTERM, SIGWINCH};
use signal_hook_mio::v1_0::Signals;
use std::io;

pub const TOKEN_SIGNAL: Token = Token(2);

pub struct SignalHandler {
    signals: Signals,
}

impl SignalHandler {
    pub fn new() -> io::Result<Self> {
        let signals = Signals::new([SIGWINCH, SIGCHLD, SIGINT, SIGTERM])?;
        Ok(Self { signals })
    }

    pub fn register(&mut self, registry: &Registry) -> io::Result<()> {
        registry.register(&mut self.signals, TOKEN_SIGNAL, Interest::READABLE)
    }

    pub fn pending(&mut self) -> impl Iterator<Item = i32> + '_ {
        self.signals.pending()
    }
}

/// Check if a signal indicates resize
pub fn is_resize_signal(signal: i32) -> bool {
    signal == SIGWINCH
}

/// Check if a signal indicates child process event
pub fn is_child_signal(signal: i32) -> bool {
    signal == SIGCHLD
}

/// Check if a signal should be forwarded to child
pub fn should_forward_signal(signal: i32) -> bool {
    matches!(signal, SIGINT | SIGTERM)
}
