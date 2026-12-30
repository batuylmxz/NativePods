//! H2 features the PC has to carry out itself. Packet layouts follow LibrePods.
use crate::{audio, media};
use std::{sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};

pub static GESTURES: AtomicBool = AtomicBool::new(false);
pub const HEAD_START: [u8; 28] = [4, 0, 4, 0, 0x17, 0, 0, 0, 0x10, 0, 0x10, 0, 0x08, 0xA1, 0x02, 0x42, 0x0B, 0x08, 0x0E, 0x10, 0x02, 0x1A, 0x05, 0x01, 0x40, 0x9C, 0, 0];
pub const HEAD_STOP: [u8; 29] = [4, 0, 4, 0, 0x17, 0, 0, 0, 0x10, 0, 0x11, 0, 0x08, 0x7E, 0x10, 0x02, 0x42, 0x0B, 0x08, 0x4E, 0x10, 0x02, 0x1A, 0x05, 0x01, 0, 0, 0, 0];

/// One axis of head movement: counts large back-and-forth swings.
#[derive(Default)]
struct Axis { anchor: Option<i32>, direction: i32, swings: u8, since: Option<Instant> }

impl Axis {
    fn feed(&mut self, value: i32) -> bool {
        if self.since.is_some_and(|t| t.elapsed() > Duration::from_millis(1500)) {
            *self = Axis::default();
        }
        let anchor = *self.anchor.get_or_insert(value);
        let delta = value - anchor;
        if delta.abs() > 600 && delta.signum() != self.direction {
            self.direction = delta.signum();
            self.swings += 1;
            self.since.get_or_insert_with(Instant::now);
            self.anchor = Some(value);
        } else if delta.signum() == self.direction {
            self.anchor = Some(value);
        }
        self.swings >= 4
    }
}

#[derive(Default)]
pub struct H2 { horizontal: Axis, vertical: Axis, quiet_until: Option<Instant> }

impl H2 {
    pub fn packet(&mut self, p: &[u8]) {
        // Conversation Awareness: lower the PC volume while the wearer speaks.
        if p.len() >= 10 && p[..9] == [4, 0, 4, 0, 0x4B, 0, 2, 0, 1] {
            audio::duck(p[9] <= 2);
        }
        if !GESTURES.load(Ordering::Relaxed) || p.len() < 55 || p[4] != 0x17 { return; }
        if self.quiet_until.is_some_and(|t| Instant::now() < t) { return; }
        let read = |at: usize| i16::from_le_bytes([p[at], p[at + 1]]) as i32;
        let shake = self.horizontal.feed(read(51));
        let nod = self.vertical.feed(read(53));
        if nod || shake {
            media::gesture(nod);
            *self = H2 { quiet_until: Some(Instant::now() + Duration::from_secs(2)), ..H2::default() };
        }
    }
}
