use std::time::{Duration, Instant};

pub struct Clock {
    interval: Duration,
    last_tick: Instant,
}

impl Clock {
    pub fn new(initial_ms: u64) -> Self {
        Self {
            interval: Duration::from_millis(initial_ms),
            last_tick: Instant::now(),
        }
    }

    pub fn tick_ready(&mut self) -> bool {
        if self.last_tick.elapsed() >= self.interval {
            self.last_tick = Instant::now();
            true
        } else {
            false
        }
    }

    pub fn time_until_next_tick(&self) -> Duration {
        let elapsed = self.last_tick.elapsed();
        if elapsed >= self.interval {
            Duration::from_millis(0)
        } else {
            self.interval - elapsed
        }
    }

    pub fn set_interval(&mut self, ms: u64) {
        self.interval = Duration::from_millis(ms);
    }
}
