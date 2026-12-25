//! Einen Klang aus der Bibliothek anhören, während nichts gespielt wird.
use crate::session::Session;
use skald_core::{
    audio::Audio,
    world::{AudioCmd, Ring},
};
use skald_editor::{Editor, toast::Tone};
use std::time::{Duration, Instant};

/// So lange bleibt die Tonausgabe nach dem letzten Klang offen
const OPEN: Duration = Duration::from_secs(30);

/// Tonausgabe auf dem Gerät aus den Einstellungen
pub fn open(s: &Session) -> Option<Audio> {
    Audio::open(&s.e.a.sounds(), s.e.a.desk.settings.get("sound.device").text())
}

#[derive(Default)]
pub struct Sound(Option<Instant>);

impl Sound {
    pub fn rings(&self) -> bool {
        self.0.is_some()
    }
    pub fn play(&mut self, s: &mut Session, name: &str, mute: bool, ed: &mut Editor) {
        if mute {
            return ed.toasts.add(Tone::Info, "The sound is off, the editor was started with --mute");
        }
        if ed.play.on() {
            return;
        }
        if s.e.audio.is_none() {
            s.e.audio = open(s);
        }
        let Some(a) = &mut s.e.audio else { return };
        a.silence(0.05);
        let mut w = s.e.game.world.borrow_mut();
        // Effekte, die beim Bearbeiten begannen, sollen jetzt nicht alle auf einmal klingen
        w.audio.clear();
        w.audio.push(AudioCmd::Play { name: name.into(), how: Ring { vol: Some(0.8), ..Default::default() } });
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
