//! AAP packets, as documented by LibrePods (GPL-3.0).
use crate::{DeviceState, Mode};

pub const HANDSHAKE: [u8; 16] = [0, 0, 4, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub const SUBSCRIBE: [u8; 10] = [4, 0, 4, 0, 0x0F, 0, 0xFF, 0xFF, 0xFF, 0xFF];
pub const FEATURES: [u8; 14] = [4, 0, 4, 0, 0x4D, 0, 0xFF, 0, 0, 0, 0, 0, 0, 0];

pub fn control(id: u8, value: u8) -> [u8; 11] {
    [4, 0, 4, 0, 9, 0, id, value, 0, 0, 0]
}

pub fn mode_byte(mode: Mode) -> u8 {
    match mode { Mode::Unknown => 0, Mode::Off => 1, Mode::NoiseCancellation => 2, Mode::Transparency => 3, Mode::Adaptive => 4 }
}

pub fn parse(p: &[u8], s: &mut DeviceState) {
    if p.len() < 7 || p[..4] != [4, 0, 4, 0] { return; }
    if p[4] == 9 && p.len() >= 8 { s.controls.insert(p[6], p[7]); }
    match p[4] {
        0x04 => {
            for c in p[7..].chunks_exact(5).take(p[6] as usize) {
                // status 4 = disconnected
                let level = (c[3] != 4 && c[2] <= 100).then_some(c[2]);
                let index = match c[0] { 4 | 1 => 0, 2 => 1, _ => 2 };
                s.charging[index] = c[3] == 1;
                match c[0] { 4 | 1 => s.left.battery = level, 2 => s.right.battery = level, 8 => s.case_battery = level, _ => {} }
            }
        }
        // primary, secondary: 0 means in ear
        0x06 if p.len() >= 8 => { s.left.in_ear = p[6] == 0; s.right.in_ear = p[7] == 0; s.in_case = [p[6] == 2, p[7] == 2]; }
        0x09 if p.len() >= 8 => match (p[6], p[7]) {
            (0x0D, 1) => s.mode = Mode::Off,
            (0x0D, 2) => s.mode = Mode::NoiseCancellation,
            (0x0D, 3) => s.mode = Mode::Transparency,
            (0x0D, 4) => s.mode = Mode::Adaptive,
            (0x28, v) => s.conversation = v == 1,
            _ => {}
        },
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mock::Mock, AapTransport};

    #[test]
    fn parses_battery_and_mode() {
        let mut s = Mock::default().state();
        parse(&[4, 0, 4, 0, 4, 0, 1, 8, 1, 56, 2, 1], &mut s);
        assert_eq!(s.case_battery, Some(56));
        parse(&control(0x0D, 2), &mut s);
        assert_eq!(s.mode, Mode::NoiseCancellation);
    }
}

const DATA: [u8; 4] = [4, 0, 4, 0];
const ACK: [u8; 4] = [1, 0, 4, 0];

pub fn is_response(p: &[u8]) -> bool { p.starts_with(&ACK) || (p.len() >= 6 && p.starts_with(&DATA)) }

/// Reassembles split or joined reads. AAP has no length field, so only opcodes with a
/// known size can be rebuilt from pieces; others end at the next header or end of read.
#[derive(Default)]
pub struct Framer { buffer: Vec<u8> }

impl Framer {
    pub fn push(&mut self, chunk: &[u8]) -> Vec<Vec<u8>> {
        self.buffer.extend_from_slice(chunk);
        let mut frames = Vec::new();
        loop {
            let b = &self.buffer;
            if b.len() < 4 {
                if !DATA.starts_with(b) && !ACK.starts_with(b) { self.buffer.clear(); }
                break;
            }
            if !b.starts_with(&DATA) && !b.starts_with(&ACK) { self.buffer.remove(0); continue; }
            let known = if b.starts_with(&ACK) { None } else {
                match b.get(4) {
                    None => break,
                    Some(0x04) => match b.get(6) { Some(&n) if n <= 3 => Some(7 + 5 * n as usize), Some(_) => None, None => break },
                    Some(0x06) => Some(8),
                    Some(0x09) => Some(11),
                    Some(0x4B) => Some(10),
                    Some(_) => None,
                }
            };
            let end = match known {
                Some(n) if b.len() < n => break,
                Some(n) => n,
                None => (4..b.len()).find(|&i| b[i..].starts_with(&DATA)).unwrap_or(b.len()),
            };
            frames.push(self.buffer.drain(..end).collect());
        }
        frames
    }
}

#[cfg(test)]
mod framer_tests {
    use super::*;

    #[test]
    fn split_and_joined_reads() {
        let (a, b) = (control(0x0D, 2), control(0x28, 1));
        let joined = [a, b].concat();
        let mut f = Framer::default();
        assert!(f.push(&joined[..5]).is_empty());
        assert_eq!(f.push(&joined[5..]), vec![a.to_vec(), b.to_vec()]);
    }
}
