//! Welche Musik läuft: was `play_music` und `music` zuletzt begannen. Nach einem Schnitt geht sie weiter, nach dem Laden
//! beginnt die aus dem Spielstand, solange `start()` keine andere wählt.
use crate::world::{AudioCmd, Ring, Tune, World};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tunes {
    /// Klang aus `play_music` und seine Lautstärke
    song: Option<(String, f32)>,
    /// Stück aus `music/` und der Teil, den ein Skript wählte
    piece: Option<(String, Option<String>)>,
    intensity: f32,
    /// Hat das Skript dieser Szene schon selbst gewählt: Klang, Stück
    #[serde(skip)]
    chosen: [bool; 2],
}
impl Tunes {
    /// Für die nächste Szene. In eine nahtlose kommen Dauerklänge nur mit, wenn sie selbst sie nennt
    pub(crate) fn passed(&self, seam: bool) -> Self {
        let song = self.song.clone().filter(|_| !seam);
        Self { song, piece: self.piece.clone(), intensity: self.intensity, chosen: [false; 2] }
    }
    pub(super) fn is_silent(&self) -> bool {
        self.song.is_none() && self.piece.is_none()
    }
}
fn song(name: &str, vol: f32, fade: f32) -> AudioCmd {
    AudioCmd::Loop { key: format!("music:{name}"), name: name.into(), vol, fade, how: Ring::default() }
}
impl World {
    /// `play_music`: überblenden, ohne Namen aus. Was schon läuft, bleibt, wie es ist
    pub(crate) fn play_song(&mut self, name: Option<String>, vol: f32, fade: f32) {
        let t = &mut self.memory.tunes;
        let known = std::mem::replace(&mut t.chosen[0], true);
        let same = t.song.as_ref().map(|s| &s.0) == name.as_ref();
        if known && same {
            return;
        }
        if let Some((old, _)) = t.song.take().filter(|_| !same) {
            self.audio.push(song(&old, 0.0, fade));
        }
        if let Some(n) = name {
            self.audio.push(song(&n, vol, fade));
            t.song = vol.is_finite().then_some((n, vol));
        }
    }
    pub(crate) fn play_tune(&mut self, to: Tune) {
        let t = &mut self.memory.tunes;
        match &to {
            Tune::Play { name, part, .. } => {
                t.chosen[1] = true;
                if part.is_some() || t.piece.as_ref().is_none_or(|p| p.0 != *name) {
                    t.piece = Some((name.clone(), part.clone()));
                }
            }
            Tune::Part { name, .. } => t.piece.iter_mut().for_each(|p| p.1 = Some(name.clone())),
            Tune::Level(x) if x.is_finite() => t.intensity = *x,
            Tune::Level(_) => {}
            Tune::Stop { .. } => (t.piece, t.chosen[1]) = (None, true),
            Tune::Sting(_) => {}
        }
        self.audio.push(AudioCmd::Music(to));
    }
    pub(crate) fn stop_sound(&mut self, fade: f32) {
        self.memory.tunes = Tunes { chosen: [true; 2], ..Default::default() };
        self.audio.push(AudioCmd::StopAll { fade });
    }
    /// Nach `start()`: weiter mit der Musik von vorhin, wenn das Skript keine wählte
    pub(crate) fn resume_tunes(&mut self) {
        let t = &self.memory.tunes;
        if let Some((n, vol)) = t.song.as_ref().filter(|_| !t.chosen[0]) {
            self.audio.push(song(n, *vol, 1.0));
        }
        // Über einen Schnitt hinweg spielt das Stück von selbst weiter
        if self.memory.restored.is_none() || t.chosen[1] {
            return;
        }
        if let Some((name, part)) = t.piece.clone() {
            self.audio.push(AudioCmd::Music(Tune::Play { name, fade: 1.0, part }));
            self.audio.push(AudioCmd::Music(Tune::Level(t.intensity)));
        }
    }
    /// Nach einem Schnitt: Was die alte Szene zuletzt noch spielen wollte, ist zu hören, aber an seinem Ort statt an
    /// einem Ding, das es hier nicht gibt
    pub(crate) fn hear_from(&mut self, old: &mut World, loaded: bool) {
        let new = std::mem::take(&mut self.audio);
        for mut c in std::mem::take(&mut old.audio) {
            if let AudioCmd::Play { how, .. } | AudioCmd::Loop { how, .. } | AudioCmd::Hit { how, .. } = &mut c
                && let Some(id) = how.on.take()
            {
                let off = how.pos.unwrap_or(Vec3::ZERO);
                how.pos = Some(old.get(id).map_or(off, |e| e.pos + off));
            }
            self.audio.push(c);
        }
        self.audio.push(AudioCmd::Cut { loaded });
        self.audio.extend(new);
    }
}
