use mio::unix::SourceFd;
use mio::{Events, Interest, Poll, Token};
use nix::sys::wait::{waitpid, WaitPidFlag, WaitStatus};
use nix::unistd::Pid;
use std::io::{self, Read, Write};
use std::os::unix::io::AsRawFd;
use vte::Parser;

use crate::animation::{Compositor, Sprite};
use crate::error::{Result, TermmateError};
use crate::event_loop::signals::{
    is_child_signal, is_resize_signal, should_forward_signal, SignalHandler, TOKEN_SIGNAL,
};
use crate::event_loop::timer::FrameTimer;
use crate::pty::{get_terminal_size, PtyMaster};
use crate::terminal::{Cell, Renderer, Screen, ScreenPerformer};

const TOKEN_STDIN: Token = Token(0);
const TOKEN_PTY: Token = Token(1);

pub struct EventLoop {
    poll: Poll,
    events: Events,
    signal_handler: SignalHandler,
    pty: PtyMaster,
    child_pid: Pid,

    base_screen: Screen,
    prev_composited: Vec<Vec<Cell>>,
    sprite: Option<Sprite>,
    renderer: Renderer,
    parser: Parser,

    frame_timer: FrameTimer,
    running: bool,
    animation_enabled: bool,
}

impl EventLoop {
    pub fn new(
        pty: PtyMaster,
        child_pid: Pid,
        screen: Screen,
        sprite: Option<Sprite>,
        fps: f32,
        animation_enabled: bool,
    ) -> Result<Self> {
        let poll = Poll::new().map_err(TermmateError::Io)?;
        let events = Events::with_capacity(128);

        // Set up signal handler
        let mut signal_handler =
            SignalHandler::new().map_err(|e| TermmateError::Terminal(e.to_string()))?;

        signal_handler
            .register(poll.registry())
            .map_err(|e| TermmateError::Terminal(e.to_string()))?;

        let stdin_fd = io::stdin().as_raw_fd();

        // Register stdin
        poll.registry()
            .register(
                &mut SourceFd(&stdin_fd),
                TOKEN_STDIN,
                Interest::READABLE,
            )
            .map_err(TermmateError::Io)?;

        // Register PTY master
        poll.registry()
            .register(
                &mut SourceFd(&pty.as_raw_fd()),
                TOKEN_PTY,
                Interest::READABLE,
            )
            .map_err(TermmateError::Io)?;

        // Set PTY to non-blocking
        pty.set_nonblocking(true).map_err(TermmateError::Io)?;

        let prev_composited = screen.cells.clone();

        Ok(Self {
            poll,
            events,
            signal_handler,
            pty,
            child_pid,
            base_screen: screen,
            prev_composited,
            sprite,
            renderer: Renderer::new(),
            parser: Parser::new(),
            frame_timer: FrameTimer::new(fps),
            running: true,
            animation_enabled,
        })
    }

    pub fn run(&mut self) -> Result<()> {
        let mut input_buf = [0u8; 4096];
        let mut pty_buf = [0u8; 4096];

        // Initial render
        self.render()?;

        while self.running {
            let timeout = self.frame_timer.time_until_next_frame();

            match self.poll.poll(&mut self.events, Some(timeout)) {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                    // EINTR - interrupted by signal, just continue
                    continue;
                }
                Err(e) => return Err(TermmateError::Io(e)),
            }

            // Collect events to process
            let mut has_stdin = false;
            let mut has_pty = false;
            let mut has_signal = false;

            for event in self.events.iter() {
                match event.token() {
                    TOKEN_STDIN => has_stdin = true,
                    TOKEN_PTY => has_pty = true,
                    TOKEN_SIGNAL => has_signal = true,
                    _ => {}
                }
            }

            // Process events
            if has_stdin {
                self.handle_stdin(&mut input_buf)?;
            }
            if has_pty {
                self.handle_pty_output(&mut pty_buf)?;
            }
            if has_signal {
                self.handle_signals()?;
            }

            // Check if it's time for animation frame
            self.maybe_advance_animation()?;
        }

        Ok(())
    }

    fn handle_stdin(&mut self, buf: &mut [u8]) -> Result<()> {
        let mut stdin = io::stdin();
        match stdin.read(buf) {
            Ok(0) => {
                // EOF on stdin
                self.running = false;
            }
            Ok(n) => {
                // Forward input to PTY
                self.pty.write_all(&buf[..n]).map_err(TermmateError::Io)?;
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
            Err(e) => return Err(TermmateError::Io(e)),
        }
        Ok(())
    }

    fn handle_pty_output(&mut self, buf: &mut [u8]) -> Result<()> {
        loop {
            match self.pty.read(buf) {
                Ok(0) => {
                    // PTY closed
                    self.running = false;
                    break;
                }
                Ok(n) => {
                    // Parse ANSI sequences and update screen model
                    self.parse_and_update_screen(&buf[..n]);
                    self.render()?;
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    break;
                }
                Err(e) if e.raw_os_error() == Some(5) => {
                    // EIO (error 5) is expected when PTY slave closes (e.g., child exits)
                    self.running = false;
                    break;
                }
                Err(e) => return Err(TermmateError::Io(e)),
            }
        }
        Ok(())
    }

    fn handle_signals(&mut self) -> Result<()> {
        // Collect signals first to avoid borrowing issues
        let signals: Vec<i32> = self.signal_handler.pending().collect();

        for signal in signals {
            if is_resize_signal(signal) {
                self.handle_resize()?;
            } else if is_child_signal(signal) {
                self.check_child_status()?;
            } else if should_forward_signal(signal) {
                self.pty.forward_signal(signal)?;
            }
        }
        Ok(())
    }

    fn handle_resize(&mut self) -> Result<()> {
        let (rows, cols) = get_terminal_size()?;

        // Update PTY size
        self.pty.set_window_size(rows, cols)?;

        // Update screen model
        self.base_screen.resize(rows as usize, cols as usize);

        // Update sprite position
        if let Some(ref mut sprite) = self.sprite {
            sprite.update_position(rows as usize, cols as usize);
        }

        // Clear the physical terminal to prevent ghosting from old content
        let mut stdout = io::stdout();
        stdout
            .write_all(b"\x1b[2J\x1b[H")
            .map_err(TermmateError::Io)?;
        stdout.flush().map_err(TermmateError::Io)?;

        // Force full redraw by resetting prev_composited
        self.prev_composited = vec![vec![Cell::default(); cols as usize]; rows as usize];
        self.render()?;

        Ok(())
    }

    fn check_child_status(&mut self) -> Result<()> {
        match waitpid(Some(self.child_pid), Some(WaitPidFlag::WNOHANG)) {
            Ok(WaitStatus::Exited(_, _)) | Ok(WaitStatus::Signaled(_, _, _)) => {
                self.running = false;
            }
            _ => {}
        }
        Ok(())
    }

    fn maybe_advance_animation(&mut self) -> Result<()> {
        if !self.animation_enabled {
            return Ok(());
        }

        if let Some(elapsed) = self.frame_timer.check_frame() {
            if let Some(ref mut sprite) = self.sprite {
                if sprite.advance(elapsed) {
                    self.render()?;
                }
            }
        }
        Ok(())
    }

    fn parse_and_update_screen(&mut self, data: &[u8]) {
        for byte in data {
            self.parser
                .advance(&mut ScreenPerformer::new(&mut self.base_screen), *byte);
        }
    }

    fn render(&mut self) -> Result<()> {
        // Composite sprite onto base screen
        let composited = if self.animation_enabled && !self.base_screen.alternate_screen_active {
            if let Some(ref sprite) = self.sprite {
                Compositor::composite(&self.base_screen, sprite)
            } else {
                self.base_screen.cells.clone()
            }
        } else {
            self.base_screen.cells.clone()
        };

        // Differential render
        let output = self.renderer.diff_render(
            &self.prev_composited,
            &composited,
            &self.base_screen.cursor,
        );

        // Write to real terminal
        let mut stdout = io::stdout();
        stdout
            .write_all(output.as_bytes())
            .map_err(TermmateError::Io)?;
        stdout.flush().map_err(TermmateError::Io)?;

        self.prev_composited = composited;
        Ok(())
    }
}
