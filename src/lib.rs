pub mod animation;
pub mod config;
pub mod error;
pub mod event_loop;
pub mod pty;
pub mod terminal;

pub use animation::{Animation, Sprite};
pub use config::{Cli, Config};
pub use error::{Result, TermmateError};
pub use event_loop::EventLoop;
pub use pty::PtyMaster;
pub use terminal::Screen;
