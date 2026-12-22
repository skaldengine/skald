//! Ton: einmalige Klänge im Raum, Dauerklänge mit weichen Übergängen, Hall und Dämpfung bei Zeitlupe.
//! Dateien: `games/<spiel>/sounds/<name>.wav` oder `cache/art/sounds/<name>.wav`. Mehrere Fassungen `<name>_1.wav`, `<name>_2.wav` … wechseln sich ab.
mod tape;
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
use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    time::Duration,
};

struct Looped {
    h: StaticSoundHandle,
    vol: f32,
    pos: Option<Vec3>,
    range: f32,
    /// Bis dahin läuft eine Blende, die nicht überschrieben werden darf
    busy: f32,
}
pub use tape::RATE;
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
/// Lautstärke und Seite für eine Quelle im Raum.
fn place(ear: Vec3, right: Vec3, pos: Option<Vec3>, range: f32) -> (f32, f32) {
    let Some(p) = pos else { return (1.0, 0.0) };
    let d = p - ear;
    let l = d.length();
    let k = (1.0 - l / range.max(0.1)).clamp(0.0, 1.0);
    (k * k / (1.0 + l * 0.06), (d.dot(right) / l.max(0.5)).clamp(-1.0, 1.0) * (l / 1.5).min(1.0) * 0.75)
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
    /// Der Ton der nächsten Sekunden, links und rechts im Wechsel, [`RATE`] Abtastungen je Sekunde. Leer, wenn er aus den Lautsprechern kommt.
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
            turn: 0,
            missing: vec![],
            muffled: false,
        };
        a.load(dirs);
        a
    }
    /// Alle Klänge (neu) laden. Gibt es einen Namen in mehreren Ordnern, zählt der erste.
    pub fn load(&mut self, dirs: &[PathBuf]) {
        let mut found: BTreeMap<String, Vec<StaticSoundData>> = BTreeMap::new();
        for d in dirs {
            let mut files: Vec<_> = std::fs::read_dir(d)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "wav" || x == "ogg"))
                .collect();
            files.sort();
            let mut here: BTreeMap<String, Vec<StaticSoundData>> = BTreeMap::new();
            for p in files {
                let stem = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                let name = match stem.rsplit_once('_') {
                    Some((n, k)) if k.parse::<u32>().is_ok() => n.to_string(),
                    _ => stem,
                };
                if found.contains_key(&name) {
                    continue;
                }
                match StaticSoundData::from_file(&p) {
                    Ok(s) => here.entry(name).or_default().push(s),
                    Err(e) => log::warn!("{}: {e}", p.display()),
                }
            }
            found.extend(here);
        }
        self.sounds = found.into_iter().collect();
        self.missing.clear();
    }
    pub fn names(&self) -> Vec<String> {
        let mut v: Vec<_> = self.sounds.keys().cloned().collect();
        v.sort();
        v
    }
    fn pick(&mut self, n: &str) -> Option<StaticSoundData> {
        self.turn = self.turn.wrapping_add(1);
        let Some(v) = self.sounds.get(n) else {
            if !self.missing.iter().any(|m| m == n) {
                log::warn!("Sound '{n}' is missing (sounds/{n}.wav in the game or in cache/art)");
                self.missing.push(n.into());
            }
            return None;
        };
        Some(v[self.turn % v.len()].clone())
    }

    /// Einmal pro Bild: Befehle der Skripte ausführen und Dauerklänge an die Kamera anpassen.
    pub fn update(&mut self, w: &mut World) {
        let ear = w.cam.pos;
        let right = (w.cam.target - w.cam.pos).cross(Vec3::Y).normalize_or(Vec3::X);
        let real = w.input.dt;
        for c in std::mem::take(&mut w.audio) {
            match c {
                AudioCmd::Play { name, pos, vol, pitch, range } => {
                    let (k, pan) = place(ear, right, pos, range);
                    if k * vol < 0.004 {
                        continue;
                    }
                    if let Some(s) = self.pick(&name) {
                        let _ = self.fx.play(s.volume(db(k * vol)).panning(Panning(pan)).playback_rate(pitch as f64));
                    }
                }
                AudioCmd::Loop { key, name, vol, fade, pos, range } => {
                    if vol <= 0.0 {
                        if let Some(mut l) = self.loops.remove(&key) {
                            l.h.stop(tween(fade));
                        }
                        continue;
                    }
                    let (k, pan) = place(ear, right, pos, range);
                    if let Some(l) = self.loops.get_mut(&key) {
                        if (l.vol - vol).abs() > 1e-3 {
                            l.h.set_volume(db(k * vol), tween(fade));
                            l.busy = fade;
                        }
                        (l.vol, l.pos, l.range) = (vol, pos, range);
                        continue;
                    }
                    let Some(s) = self.pick(&name) else { continue };
                    let s = s.loop_region(0.0..).volume(db(k * vol)).panning(Panning(pan)).fade_in_tween(tween(fade));
                    let t = if key.starts_with("music:") { &mut self.music } else { &mut self.fx };
                    if let Ok(h) = t.play(s) {
                        self.loops.insert(key, Looped { h, vol, pos, range, busy: fade });
                    }
                }
                AudioCmd::StopAll { fade } => self.silence(fade),
            }
        }
        for l in self.loops.values_mut() {
            l.busy -= real;
            if l.pos.is_some() && l.busy <= 0.0 {
                let (k, pan) = place(ear, right, l.pos, l.range);
                l.h.set_volume(db(k * l.vol), tween(0.08));
                l.h.set_panning(Panning(pan), tween(0.08));
            }
        }
        // Zeitlupe klingt dumpf
        let slow = w.time_scale < 0.6 && w.time_scale > 0.0;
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
