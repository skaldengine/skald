//! Einen Klang aus der Bibliothek anhören, während nichts gespielt wird.
use crate::session::Session;
use skald_core::{audio::Audio, world::AudioCmd};
use skald_editor::{Editor, toast::Tone};
use std::time::{Duration, Instant};

/// So lange bleibt die Tonausgabe nach dem letzten Klang offen
const OPEN: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct Sound(Option<Instant>);

impl Sound {
    pub fn play(&mut self, s: &mut Session, name: &str, mute: bool, ed: &mut Editor) {
        if mute {
            return ed.toasts.add(Tone::Info, "The sound is off, the editor was started with --mute");
        }
        if ed.play.on() {
            return;
        }
        if s.e.audio.is_none() {
            s.e.audio = Audio::open(&s.e.a.sounds());
        }
        let Some(a) = &mut s.e.audio else { return };
        a.silence(0.05);
        let mut w = s.e.game.world.borrow_mut();
        w.audio.push(AudioCmd::Play { name: name.into(), pos: None, vol: 0.8, pitch: 1.0, range: 0.0 });
        self.0 = Some(Instant::now());
    }
    /// Einmal je Runde. Beim Spielen kümmert sich das Spiel selbst darum
    pub fn pump(&mut self, s: &mut Session) {
        let Some(t) = self.0 else { return };
        let mut w = s.e.game.world.borrow_mut();
        if t.elapsed() < OPEN {
            s.e.audio.iter_mut().for_each(|a| a.update(&mut w));
        } else {
            (self.0, s.e.audio) = (None, None);
        }
    }
}
