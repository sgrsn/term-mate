use serde::{Deserialize, Serialize};

use crate::animation::width::line_display_width;

/// A single frame of an animation
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Frame {
    /// Text art content, each string is a row
    pub lines: Vec<String>,
}

impl Frame {
    /// Get dimensions (height, width)
    pub fn dimensions(&self) -> (usize, usize) {
        let height = self.lines.len();
        let width = self
            .lines
            .iter()
            .map(|l| line_display_width(l))
            .max()
            .unwrap_or(0);
        (height, width)
    }
}

/// Loop mode for animations
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LoopMode {
    #[default]
    Loop,
    Once,
    PingPong,
}

/// An animation consisting of multiple frames
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Animation {
    pub name: String,
    pub frames: Vec<Frame>,
    #[serde(default = "default_fps")]
    pub fps: f32,
    #[serde(default)]
    pub loop_mode: LoopMode,
    #[serde(default = "default_transparent")]
    pub transparent_char: char,
}

fn default_fps() -> f32 {
    10.0
}

fn default_transparent() -> char {
    ' '
}

/// Position on screen
#[derive(Clone, Copy, Debug, Default)]
pub struct Position {
    pub row: usize,
    pub col: usize,
}

/// A sprite instance with positioning and playback state
pub struct Sprite {
    pub animation: Animation,
    pub current_frame: usize,
    pub frame_timer: f64,
    pub position: Position,
    pub ping_pong_forward: bool,
    dimensions: (usize, usize), // Cached max dimensions
}

impl Sprite {
    pub fn new(animation: Animation) -> Self {
        let dimensions = Self::calculate_max_dimensions(&animation);
        Self {
            animation,
            current_frame: 0,
            frame_timer: 0.0,
            position: Position::default(),
            ping_pong_forward: true,
            dimensions,
        }
    }

    fn calculate_max_dimensions(animation: &Animation) -> (usize, usize) {
        let mut max_h = 0;
        let mut max_w = 0;
        for frame in &animation.frames {
            let (h, w) = frame.dimensions();
            max_h = max_h.max(h);
            max_w = max_w.max(w);
        }
        (max_h, max_w)
    }

    /// Get normalized frame dimensions (max across all frames)
    pub fn dimensions(&self) -> (usize, usize) {
        self.dimensions
    }

    /// Update position based on screen size (bottom-right anchor)
    pub fn update_position(&mut self, screen_rows: usize, screen_cols: usize) {
        let (h, w) = self.dimensions();
        self.position = Position {
            row: screen_rows.saturating_sub(h),
            col: screen_cols.saturating_sub(w),
        };
    }

    /// Advance frame based on elapsed time. Returns true if frame changed.
    pub fn advance(&mut self, delta_seconds: f64) -> bool {
        if self.animation.frames.is_empty() {
            return false;
        }

        let frame_duration = 1.0 / self.animation.fps as f64;
        self.frame_timer += delta_seconds;

        let mut frame_changed = false;
        while self.frame_timer >= frame_duration {
            self.frame_timer -= frame_duration;
            frame_changed = true;

            match self.animation.loop_mode {
                LoopMode::Loop => {
                    self.current_frame = (self.current_frame + 1) % self.animation.frames.len();
                }
                LoopMode::Once => {
                    if self.current_frame < self.animation.frames.len() - 1 {
                        self.current_frame += 1;
                    }
                }
                LoopMode::PingPong => {
                    if self.animation.frames.len() <= 1 {
                        // No ping-pong possible
                    } else if self.ping_pong_forward {
                        if self.current_frame < self.animation.frames.len() - 1 {
                            self.current_frame += 1;
                        } else {
                            self.ping_pong_forward = false;
                            self.current_frame = self.current_frame.saturating_sub(1);
                        }
                    } else {
                        if self.current_frame > 0 {
                            self.current_frame -= 1;
                        } else {
                            self.ping_pong_forward = true;
                            self.current_frame += 1;
                        }
                    }
                }
            }
        }
        frame_changed
    }

    pub fn current_frame(&self) -> Option<&Frame> {
        self.animation.frames.get(self.current_frame)
    }

    pub fn transparent_char(&self) -> char {
        self.animation.transparent_char
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_dimensions() {
        let frame = Frame {
            lines: vec!["ABC".to_string(), "DE".to_string()],
        };
        assert_eq!(frame.dimensions(), (2, 3));
    }

    #[test]
    fn test_frame_dimensions_wide_chars() {
        let frame = Frame {
            lines: vec!["漢字".to_string()],
        };
        assert_eq!(frame.dimensions(), (1, 4)); // each CJK char is width 2
    }

    #[test]
    fn test_sprite_advance_loop() {
        let animation = Animation {
            name: "test".to_string(),
            frames: vec![
                Frame {
                    lines: vec!["1".to_string()],
                },
                Frame {
                    lines: vec!["2".to_string()],
                },
            ],
            fps: 10.0,
            loop_mode: LoopMode::Loop,
            transparent_char: ' ',
        };

        let mut sprite = Sprite::new(animation);
        assert_eq!(sprite.current_frame, 0);

        sprite.advance(0.15); // Advance 1.5 frames at 10 fps
        assert_eq!(sprite.current_frame, 1);

        sprite.advance(0.1); // Advance another frame
        assert_eq!(sprite.current_frame, 0); // Loops back
    }

    #[test]
    fn test_sprite_position() {
        let animation = Animation {
            name: "test".to_string(),
            frames: vec![Frame {
                lines: vec!["XX".to_string(), "XX".to_string()],
            }],
            fps: 10.0,
            loop_mode: LoopMode::Loop,
            transparent_char: ' ',
        };

        let mut sprite = Sprite::new(animation);
        sprite.update_position(24, 80);

        assert_eq!(sprite.position.row, 22); // 24 - 2
        assert_eq!(sprite.position.col, 78); // 80 - 2
    }
}
