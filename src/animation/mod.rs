pub mod compositor;
mod embedded;
pub mod loader;
pub mod sprite;
mod width;

pub use compositor::Compositor;
pub use loader::{default_animation, find_animation, load_animation};
pub use sprite::{Animation, Frame, LoopMode, Position, Sprite};
