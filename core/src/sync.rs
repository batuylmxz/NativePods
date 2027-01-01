//! Origin tagging and debouncing, so our own writes are never mistaken for new input.
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origin { Ui, Windows, Aap, Fade, SafeCap }

pub struct Guard { last: Option<(Origin, u8, Instant)> }

impl Guard {
    pub const fn new() -> Self { Guard { last: None } }
    /// Returns false for a repeat of the same write within 100 ms.
    pub fn record(&mut self, origin: Origin, value: u8, now: Instant) -> bool {
        let repeat = self.last.is_some_and(|(o, v, t)| o == origin && v == value && now - t < Duration::from_millis(100));
        self.last = Some((origin, value, now));
        !repeat
    }
    /// Exact, recent match. Used for mode bytes, where neighbouring values differ in meaning.
    pub fn is_from(&self, origin: Origin, value: u8, now: Instant) -> bool {
        self.last.is_some_and(|(o, v, t)| o == origin && v == value && now - t < Duration::from_millis(600))
    }
    pub fn origin_of(&self, value: u8, now: Instant, fallback: Origin) -> Origin {
        match self.last {
            Some((o, v, t)) if v.abs_diff(value) <= 1 && now - t < Duration::from_millis(600) => o,
            _ => fallback,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aap_echo_is_recognised_exactly() {
        let (mut g, now) = (Guard::new(), Instant::now());
        g.record(Origin::Aap, 2, now);
        assert!(g.is_from(Origin::Aap, 2, now));
        assert!(!g.is_from(Origin::Aap, 3, now));
    }
}

/// Fires once per connection. Re-arms only after the link has stayed down.
pub struct ConnectLatch { armed: bool, down: Option<std::time::Instant> }

impl ConnectLatch {
    pub const HOLD: std::time::Duration = std::time::Duration::from_secs(10);
    pub const fn new() -> Self { ConnectLatch { armed: true, down: None } }
    pub fn update(&mut self, linked: bool, manual_off: bool, now: std::time::Instant) -> bool {
        if linked {
            self.down = None;
            return std::mem::take(&mut self.armed);
        }
        let since = *self.down.get_or_insert(now);
        if manual_off || now.duration_since(since) >= Self::HOLD { self.armed = true; }
        false
    }
}

#[cfg(test)]
mod latch_tests {
    use super::ConnectLatch;
    use std::time::{Duration, Instant};

    #[test]
    fn once_per_connection() {
        let (mut l, t) = (ConnectLatch::new(), Instant::now());
        let at = |s| t + Duration::from_secs(s);
        assert!(l.update(true, false, at(0)));
        assert!(!l.update(true, false, at(1)));
        // A short drop is not a new connection.
        assert!(!l.update(false, false, at(2)));
        assert!(!l.update(true, false, at(5)));
        assert!(!l.update(false, false, at(20)));
        assert!(!l.update(false, false, at(31)));
        assert!(l.update(true, false, at(32)));
    }
}
