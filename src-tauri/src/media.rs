use crate::audio;
use std::{sync::atomic::Ordering, thread, time::{Duration, Instant}};
use nativepods_core::sync::Origin;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};

/// Resumes only the session that ear removal paused.
#[derive(Default)]
pub struct EarMedia { paused: Option<(Session, Instant, usize)> }

impl EarMedia {
    pub fn changed(&mut self, before: usize, after: usize) {
        let config = crate::monitor::get_config();
        if after < before && self.paused.is_none() && config.auto_pause {
            if let Ok(session) = playing_session() {
                let level = audio::level().filter(|_| config.micro_fade);
                audio::FADING.store(true, Ordering::SeqCst);
                if let Some(v) = level { audio::fade(v, 0); }
                let paused = session.TryPauseAsync().and_then(|op| op.get()).unwrap_or(false);
                if let Some(v) = level {
                    thread::sleep(Duration::from_millis(100));
                    let _ = audio::set_level(v, Origin::Fade);
                }
                audio::FADING.store(false, Ordering::SeqCst);
                if paused {
                    self.paused = Some((session, Instant::now(), before));
                }
            }
        } else if after > before {
            if let Some((session, at, needed)) = &self.paused {
                if after >= *needed {
                    if config.auto_resume && at.elapsed() < Duration::from_secs(300) {
                        let level = audio::level().filter(|_| config.micro_fade);
                        audio::FADING.store(true, Ordering::SeqCst);
                        if level.is_some() { let _ = audio::set_level(0, Origin::Fade); }
                        let _ = session.TryPlayAsync().and_then(|op| op.get());
                        if let Some(v) = level { audio::fade(0, v); }
                        audio::FADING.store(false, Ordering::SeqCst);
                    }
                    self.paused = None;
                }
            }
        }
    }
}

fn playing_session() -> windows::core::Result<Session> {
    let session = Manager::RequestAsync()?.get()?.GetCurrentSession()?;
    if session.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing {
        Ok(session)
    } else {
        Err(windows::core::Error::from(windows::core::HRESULT(-1)))
    }
}

/// Nod toggles play/pause, shake skips to the next track.
pub fn gesture(nod: bool) {
    let _ = (|| -> windows::core::Result<bool> {
        let session = Manager::RequestAsync()?.get()?.GetCurrentSession()?;
        if nod { session.TryTogglePlayPauseAsync()?.get() } else { session.TrySkipNextAsync()?.get() }
    })();
}
