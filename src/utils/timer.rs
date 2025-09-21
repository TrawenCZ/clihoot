use std::time::{Duration, Instant};

pub struct Timer {
    remaining: Duration,
    last_update: Instant,
}

#[allow(unused)]
impl Timer {
    pub fn new(duration: Duration) -> Self {
        Self {
            remaining: duration,
            last_update: Instant::now(),
        }
    }

    pub fn tick(&mut self, n: u64) {
        let elapsed = self.last_update.elapsed();
        if self.remaining > Duration::new(0, 0) && elapsed >= Duration::from_millis(n) {
            self.remaining = if self.remaining > Duration::from_millis(n) {
                self.remaining - Duration::from_millis(n)
            } else {
                Duration::new(0, 0)
            };

            self.last_update = Instant::now();
        }
    }

    // Format remaining time into a string
    pub fn formatted_time(&self) -> String {
        let mins = self.remaining.as_secs() / 60;
        let secs = self.remaining.as_secs() % 60;
        format!("{mins}:{:02}", secs)
    }

    pub fn remaining(&self) -> Duration {
        self.remaining
    }

    #[allow(unused)]
    pub fn is_done(&self) -> bool {
        self.remaining == Duration::new(0, 0)
    }
}
