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
