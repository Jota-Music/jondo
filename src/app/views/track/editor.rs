use std::time::{Duration, Instant};

pub(crate) const SWITCH: Duration = Duration::from_millis(200);

/// The assign/search slide the editor paints while it switches modes. It is
/// the view's, not the editor data's: render reads the value the clock runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slide {
    from: f32,
    to: f32,
    at: Option<Instant>,
}

impl Slide {
    pub fn value(&self, now: Instant) -> f32 {
        let Some(at) = self.at else {
            return self.to;
        };

        let t = (now.duration_since(at).as_secs_f32() / SWITCH.as_secs_f32()).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        self.from + (self.to - self.from) * eased
    }

    pub fn start(&mut self, to: f32, now: Instant) {
        self.from = self.value(now);
        self.to = to;
        self.at = Some(now);
    }

    pub fn running(&self, now: Instant) -> bool {
        self.at.is_some_and(|at| now.duration_since(at) < SWITCH)
    }
}
