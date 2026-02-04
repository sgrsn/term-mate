use std::time::{Duration, Instant};

pub struct FrameTimer {
    frame_interval: Duration,
    last_frame_time: Instant,
}

impl FrameTimer {
    pub fn new(fps: f32) -> Self {
        Self {
            frame_interval: Duration::from_secs_f32(1.0 / fps),
            last_frame_time: Instant::now(),
        }
    }

    /// Get the time until next frame
    pub fn time_until_next_frame(&self) -> Duration {
        let elapsed = self.last_frame_time.elapsed();
        if elapsed >= self.frame_interval {
            Duration::ZERO
        } else {
            self.frame_interval - elapsed
        }
    }

    /// Check if it's time for a new frame and reset timer if so
    /// Returns elapsed time since last frame if a frame is due
    pub fn check_frame(&mut self) -> Option<f64> {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_frame_time);

        if elapsed >= self.frame_interval {
            self.last_frame_time = now;
            Some(elapsed.as_secs_f64())
        } else {
            None
        }
    }

    /// Update FPS
    pub fn set_fps(&mut self, fps: f32) {
        self.frame_interval = Duration::from_secs_f32(1.0 / fps);
    }
}
