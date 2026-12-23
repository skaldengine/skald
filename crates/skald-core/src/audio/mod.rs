//! Ton: einmalige Klänge im Raum, Dauerklänge mit weichen Übergängen, Hall und Dämpfung bei Zeitlupe.
//! Dateien: `games/<spiel>/sounds/<name>.wav` oder `cache/art/sounds/<name>.wav`.
mod files;
mod tape;
mod voice;

pub use tape::RATE;

use crate::world::{AudioCmd, World};
use anyhow::Result;
use glam::Vec3;
use kira::{
    AudioManager, AudioManagerSettings, Decibels, Panning, Tween,
    backend::Backend,
    effect::{
        filter::{FilterBuilder, FilterHandle},
        reverb::ReverbBuilder,
    },
    sound::static_sound::{StaticSoundData, StaticSoundHandle},
    track::{SendTrackBuilder, TrackBuilder, TrackHandle},
};
use std::{collections::HashMap, path::PathBuf, time::Duration};

/// Lautstärke, Ort und Reichweite eines Klangs
struct Source {
    vol: f32,
    pos: Option<Vec3>,
    range: f32,
}
struct Looped {
    h: StaticSoundHandle,
    src: Source,
    /// Bis dahin läuft eine Blende, die nicht überschrieben werden darf
    busy: f32,
    /// So lange darf er nach einem nahtlosen Szenenwechsel noch weiterlaufen, ohne dass ihn die neue Szene nennt
    left: Option<f32>,
    name: String,
}
/// Wohin der Ton geht: auf die Lautsprecher oder in den Film
enum Out {
    Device(AudioManager),
    Tape(AudioManager<tape::Tape>),
}
pub struct Audio {
    out: Out,
    fx: TrackHandle,
    music: TrackHandle,
    filter: FilterHandle,
    sounds: HashMap<String, Vec<StaticSoundData>>,
    loops: HashMap<String, Looped>,
    voice: Option<voice::Voice>,
    turn: usize,
    missing: Vec<String>,
    muffled: bool,
}

fn db(v: f32) -> Decibels {
    if v <= 0.0005 { Decibels::SILENCE } else { Decibels(20.0 * v.log10()) }
}
fn tween(s: f32) -> Tween {
    Tween { duration: Duration::from_secs_f32(s.max(0.005)), ..Default::default() }
}
/// Wo die Kamera steht und was für sie rechts ist
struct Ear {
    pos: Vec3,
    right: Vec3,
}
impl Ear {
    /// Lautstärke und Seite für eine Quelle im Raum.
    fn hear(&self, pos: Option<Vec3>, range: f32) -> (f32, f32) {
        let Some(p) = pos else { return (1.0, 0.0) };
        let d = p - self.pos;
        let l = d.length();
        let k = (1.0 - l / range.max(0.1)).clamp(0.0, 1.0);
        (k * k / (1.0 + l * 0.06), (d.dot(self.right) / l.max(0.5)).clamp(-1.0, 1.0) * (l / 1.5).min(1.0) * 0.75)
    }
}

impl Audio {
    /// `None`, wenn es kein Ausgabegerät gibt. Das Spiel läuft dann stumm.
    pub fn open(dirs: &[PathBuf]) -> Option<Self> {
        match Self::new(dirs) {
            Ok(a) => Some(a),
            Err(e) => {
                log::warn!("No sound: {e:#}");
                None
            }
        }
    }
    fn new(dirs: &[PathBuf]) -> Result<Self> {
        let mut m = AudioManager::new(AudioManagerSettings::default()).map_err(|e| anyhow::anyhow!("{e}"))?;
        let t = Self::tracks(&mut m)?;
        Ok(Self::with(Out::Device(m), t, dirs))
    }
    /// Ohne Lautsprecher, [`Audio::record`] holt den Ton ab
    pub fn tape(dirs: &[PathBuf]) -> Result<Self> {
        let mut m = tape::manager()?;
        let t = Self::tracks(&mut m)?;
        Ok(Self::with(Out::Tape(m), t, dirs))
    }
    /// Der Ton der nächsten Sekunden, links und rechts im Wechsel, [`RATE`] Abtastungen je Sekunde.
    /// Leer, wenn er aus den Lautsprechern kommt.
    pub fn record(&mut self, secs: f32) -> Vec<f32> {
        match &mut self.out {
            Out::Tape(m) => tape::wind(m, (secs * RATE as f32).round() as usize),
            Out::Device(_) => vec![],
        }
    }
    /// Spuren: Klänge mit Hall und Filter, Musik ohne beides
    fn tracks<B: Backend>(m: &mut AudioManager<B>) -> Result<(TrackHandle, TrackHandle, FilterHandle)> {
        let hall = m.add_send_track(
            SendTrackBuilder::new().with_effect(ReverbBuilder::new().feedback(0.78).damping(0.55).mix(kira::Mix::WET)),
        )?;
        let mut t = TrackBuilder::new().with_send(&hall, db(0.16)).sound_capacity(96);
        let filter = t.add_effect(FilterBuilder::new().cutoff(20000.0));
        let fx = m.add_sub_track(t)?;
        let music = m.add_sub_track(TrackBuilder::new().sound_capacity(16))?;
        Ok((fx, music, filter))
    }
    fn with(out: Out, (fx, music, filter): (TrackHandle, TrackHandle, FilterHandle), dirs: &[PathBuf]) -> Self {
        let mut a = Self {
            out,
            fx,
            music,
            filter,
            sounds: HashMap::new(),
            loops: HashMap::new(),
            voice: None,
            turn: 0,
            missing: vec![],
            muffled: false,
        };
        a.load(dirs);
        a
    }
    /// Einmal pro Bild: Befehle der Skripte ausführen und Dauerklänge an die Kamera anpassen.
    pub fn update(&mut self, w: &mut World) {
        let ear = Ear { pos: w.cam.pos, right: (w.cam.target - w.cam.pos).cross(Vec3::Y).normalize_or(Vec3::X) };
        for c in std::mem::take(&mut w.audio) {
            match c {
                AudioCmd::Play { name, pos, vol, pitch, range } => self.play(&name, vol, pitch, ear.hear(pos, range)),
                AudioCmd::Loop { key, vol, fade, .. } if vol <= 0.0 => self.stop(&key, fade),
                AudioCmd::Loop { key, name, vol, fade, pos, range } => {
                    self.keep(key, &name, fade, Source { vol, pos, range }, &ear)
                }
                AudioCmd::Voice { file, pos, vol } => {
                    let (k, pan) = ear.hear(pos, 40.0);
                    self.speak(&file, vol * k.max(0.3), pan * 0.6);
                }
                AudioCmd::VoiceStop => self.hush(),
                AudioCmd::Pass => self.loops.values_mut().for_each(|l| l.left = Some(1.0)),
                AudioCmd::StopAll { fade } => self.silence(fade),
            }
        }
        self.move_loops(&ear, w.input.dt);
        self.muffle(w.time_scale < 0.6 && w.time_scale > 0.0);
    }
    /// Einmaliger Klang
    fn play(&mut self, name: &str, vol: f32, pitch: f32, (k, pan): (f32, f32)) {
        if k * vol < 0.004 {
            return;
        }
        if let Some(s) = self.pick(name) {
            let _ = self.fx.play(s.volume(db(k * vol)).panning(Panning(pan)).playback_rate(pitch as f64));
        }
    }
    /// Dauerklang beginnen oder ändern, wenn er schon läuft
    fn keep(&mut self, key: String, name: &str, fade: f32, src: Source, ear: &Ear) {
        let (k, pan) = ear.hear(src.pos, src.range);
        if self.loops.get(&key).is_some_and(|l| l.name != name) {
            // Gleicher Schlüssel, anderer Klang: überblenden
            self.stop(&key, fade);
        }
        if let Some(l) = self.loops.get_mut(&key) {
            l.left = None;
            if (l.src.vol - src.vol).abs() > 1e-3 {
                l.h.set_volume(db(k * src.vol), tween(fade));
                l.busy = fade;
            }
            l.src = src;
            return;
        }
        let Some(s) = self.pick(name) else { return };
        let s = s.loop_region(0.0..).volume(db(k * src.vol)).panning(Panning(pan)).fade_in_tween(tween(fade));
        let t = if key.starts_with("music:") { &mut self.music } else { &mut self.fx };
        if let Ok(h) = t.play(s) {
            self.loops.insert(key, Looped { h, src, busy: fade, left: None, name: name.into() });
        }
    }
    fn stop(&mut self, key: &str, fade: f32) {
        if let Some(mut l) = self.loops.remove(key) {
            l.h.stop(tween(fade));
        }
    }
    /// Dauerklänge im Raum der Kamera nachführen
    fn move_loops(&mut self, ear: &Ear, dt: f32) {
        let over = |l: &mut Looped| {
            l.left = l.left.map(|t| t - dt);
            l.left.is_some_and(|t| t <= 0.0)
        };
        let gone: Vec<_> = self.loops.iter_mut().filter_map(|(k, l)| over(l).then(|| k.clone())).collect();
        gone.iter().for_each(|k| self.stop(k, 2.0));
        for l in self.loops.values_mut() {
            l.busy -= dt;
            if l.src.pos.is_some() && l.busy <= 0.0 {
                let (k, pan) = ear.hear(l.src.pos, l.src.range);
                l.h.set_volume(db(k * l.src.vol), tween(0.08));
                l.h.set_panning(Panning(pan), tween(0.08));
            }
        }
    }
    /// Zeitlupe klingt dumpf
    fn muffle(&mut self, slow: bool) {
        if slow != self.muffled {
            self.muffled = slow;
            self.filter.set_cutoff(if slow { 700.0 } else { 20000.0 }, tween(0.15));
        }
    }
    pub fn silence(&mut self, fade: f32) {
        for (_, mut l) in self.loops.drain() {
            l.h.stop(tween(fade));
        }
    }
    /// Gesamtlautstärke, z. B. 0 wenn das Fenster im Hintergrund ist.
    pub fn volume(&mut self, v: f32) {
        match &mut self.out {
            Out::Device(m) => m.main_track().set_volume(db(v), tween(0.3)),
            Out::Tape(m) => m.main_track().set_volume(db(v), tween(0.3)),
        }
    }
}
