use crate::{catalog::MODELS, AapTransport, Bud, Command, DeviceState, Mode, Side};

pub struct Mock { state: DeviceState, auto_paused: bool }

impl Default for Mock {
    fn default() -> Self {
        let bud = Bud { battery: Some(16), in_ear: true };
        Mock {
            auto_paused: false,
            state: DeviceState {
                model: MODELS[0], connected: true, left: bud.clone(), right: bud,
                case_battery: Some(56), lid_open: false, mode: Mode::Transparency,
                volume: 30, conversation: false, playing: true, mock: true, status: "Demo mode".into(), charging: [false; 3], in_case: [false; 2], controls: Default::default(),
            },
        }
    }
}

impl AapTransport for Mock {
    fn state(&self) -> DeviceState { self.state.clone() }

    fn apply(&mut self, command: Command) -> Result<(), String> {
        let s = &mut self.state;
        match command {
            Command::SetMode(mode) => {
                let supported = match mode {
                    Mode::Adaptive => s.model.adaptive,
                    _ => s.model.anc,
                };
                if !s.connected || !supported { return Err("Mode not available".into()); }
                s.mode = mode;
            }
            Command::SetVolume(v) => s.volume = v.min(100),
            Command::SetConversation(on) => s.conversation = on && s.model.conversation,
            Command::ToggleEar(side) => {
                let bud = match side { Side::Left => &mut s.left, Side::Right => &mut s.right };
                bud.in_ear = !bud.in_ear;
                if !bud.in_ear {
                    if s.playing { s.playing = false; self.auto_paused = true; }
                } else if self.auto_paused && s.left.in_ear && s.right.in_ear {
                    s.playing = true;
                    self.auto_paused = false;
                }
            }
            Command::ToggleLid => s.lid_open = !s.lid_open,
            Command::PlayPause => { s.playing = !s.playing; self.auto_paused = false; }
            Command::Control([id, value]) => { s.controls.insert(id, value); }
            Command::HeadGestures(_) => {}
            Command::Handoff => s.connected = !s.connected,
            Command::SelectModel(id) => {
                s.model = *MODELS.iter().find(|m| m.id == id).ok_or("Unknown model")?;
                s.mode = if s.model.anc { Mode::Transparency } else { Mode::Off };
                s.conversation = false;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumes_only_what_ear_detection_paused() {
        let mut m = Mock::default();
        m.apply(Command::ToggleEar(Side::Left)).unwrap();
        assert!(!m.state().playing);
        m.apply(Command::ToggleEar(Side::Left)).unwrap();
        assert!(m.state().playing);
        m.apply(Command::PlayPause).unwrap();
        m.apply(Command::ToggleEar(Side::Left)).unwrap();
        m.apply(Command::ToggleEar(Side::Left)).unwrap();
        assert!(!m.state().playing);
    }
}
