//! Was Figuren voneinander mitbekommen: Sehen (`sight`), Licht am Ort des Gesehenen (`light`), Hören (`sound`).
//! Daraus wächst für jedes Paar eine Aufmerksamkeit von 0 bis 1. Wer bei vielen an der Reihe ist: `crowd`.
mod crowd;
mod light;
mod sight;
mod sound;

pub use sight::clear as sight_clear;

use super::Nav;
use crate::world::{Event, World};
use glam::Vec3;
use light::Lamps;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Ab hier schaut jemand genauer hin
const DOUBT: f32 = 0.35;

/// Was jemand wahrnimmt, `e:senses{…}`
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SenseDesc {
    /// Sichtfeld in Grad und Sichtweite bei Tageslicht
    pub fov: f32,
    pub range: f32,
    /// So nah spürt er jeden, auch hinter sich
    pub close: f32,
    /// Gehör, 0 = taub
    pub hear: f32,
    /// So schnell versteht er, was er sieht
    pub quick: f32,
    /// Sekunden, die er weitersucht
    pub memory: f32,
    pub team: String,
}
impl Default for SenseDesc {
    fn default() -> Self {
        let team = String::new();
        Self { fov: 120.0, range: 26.0, close: 1.6, hear: 1.0, quick: 1.0, memory: 14.0, team }
    }
}
/// Wie auffällig jemand ist, `e:profile{…}`
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    pub team: String,
    /// Lautstärke der Schritte, 0 = lautlos
    pub noise: f32,
    /// Sichtbarkeit, 0 = unsichtbar
    pub visible: f32,
}
impl Default for Profile {
    fn default() -> Self {
        Self { team: String::new(), noise: 1.0, visible: 1.0 }
    }
}
/// Was einer über einen anderen weiß
#[derive(Clone, Debug)]
pub struct Track {
    pub aware: f32,
    /// Gerade jetzt im Blick
    pub seen: bool,
    /// Letzter bekannter Ort und Richtung, in die er ging
    pub at: Vec3,
    pub vel: Vec3,
    pub time: f64,
    /// Zuletzt gemessen: Licht und sichtbarer Anteil des Körpers
    pub light: f32,
    pub part: f32,
    /// "sight", "sound" oder "told"
    pub how: &'static str,
    /// 0 nichts, 1 Verdacht, 2 entdeckt
    pub level: u8,
}
#[derive(Clone, Debug)]
pub struct Noise {
    pub at: Vec3,
    /// So weit ist es im Freien zu hören
    pub radius: f32,
    /// Wer es macht, 0 = niemand Bestimmtes
    pub who: u32,
    pub kind: String,
}
/// Was ein Ohr davon mitbekam, für die Anzeige
#[derive(Clone, Debug)]
pub struct Heard {
    pub who: u32,
    pub at: Vec3,
    /// Von hier scheint es zu kommen
    pub from: Vec3,
    pub loud: f32,
    pub time: f64,
}
#[derive(Clone, Default)]
pub struct Senses {
    pub list: BTreeMap<u32, SenseDesc>,
    pub profiles: BTreeMap<u32, Profile>,
    /// Beobachter und Beobachteter
    pub tracks: BTreeMap<(u32, u32), Track>,
    /// Mannschaften, die einander nichts tun
    pub friends: Vec<(String, String)>,
    pub noises: Vec<Noise>,
    /// Die letzten Geräusche, für die Anzeige
    pub heard: Vec<Heard>,
    lamps: Lamps,
    /// Sehstrahlen im letzten Bild
    pub rays: usize,
}

impl Senses {
    pub fn team(&self, id: u32) -> &str {
        let own = self.profiles.get(&id).map(|p| &p.team[..]).filter(|t| !t.is_empty());
        own.or_else(|| self.list.get(&id).map(|s| &s.team[..])).unwrap_or("")
    }
    pub fn set_team(&mut self, id: u32, team: String) {
        self.profiles.entry(id).or_default().team = team;
    }
    pub fn hostile(&self, a: u32, b: u32) -> bool {
        self.foes(self.team(a), self.team(b))
    }
    /// Diese beiden Mannschaften tun einander nichts. Zweimal gesagt gilt es einmal
    pub fn befriend(&mut self, a: String, b: String) {
        if a != b && self.foes(&a, &b) {
            self.friends.push((a, b));
        }
    }
    /// Sind diese beiden Mannschaften verfeindet?
    pub fn foes(&self, x: &str, y: &str) -> bool {
        let friends = |f: &(String, String)| (f.0 == x && f.1 == y) || (f.0 == y && f.1 == x);
        x != y && !x.is_empty() && !y.is_empty() && !self.friends.iter().any(friends)
    }
    /// Helligkeit an einem Ort. Mit `id` merkt sie sich den Wert kurz für diese Figur
    pub fn light(&mut self, w: &World, p: Vec3, id: Option<u32>) -> f32 {
        self.lamps.at(w, p, id)
    }
    /// Einmal je Bild, nachdem alle gelaufen sind
    pub(super) fn step(&mut self, nav: Option<&mut Nav>, w: &mut World, frame: u32) {
        self.rays = 0;
        if self.list.is_empty() || w.dt <= 0.0 {
            self.noises.clear();
            return;
        }
        let lives = |id: &u32| w.get(*id).is_some();
        self.list.retain(|id, _| lives(id));
        self.profiles.retain(|id, _| lives(id));
        // Alles über einen steht hintereinander, darum genügt es, einmal nach ihm zu fragen
        let mut last = (0, false);
        self.tracks.retain(|(a, b), _| {
            if last.0 != *a {
                last = (*a, self.list.contains_key(a));
            }
            last.1 && lives(b)
        });
        self.overhear(w);
        self.listen(nav, w);
        self.watch(w, frame);
        self.judge(w);
    }
    /// Etwas über einen anderen erfahren: Aufmerksamkeit und Ort nachführen
    pub fn learn(&mut self, who: u32, of: u32, aware: f32, at: Vec3, how: &'static str, now: f64) {
        let new =
            Track { aware: 0.0, seen: false, at, vel: Vec3::ZERO, time: now, light: 0.0, part: 0.0, how, level: 0 };
        let t = self.tracks.entry((who, of)).or_insert(new);
        if t.seen && how != "sight" {
            return;
        }
        (t.aware, t.at, t.time, t.how) = (t.aware.max(aware), at, now, how);
    }
    /// Was er gerade erfuhr, wusste er schon: niemandem melden
    pub fn settle(&mut self, who: u32, of: u32) {
        if let Some(t) = self.tracks.get_mut(&(who, of)) {
            t.level = level(t.aware);
        }
    }
    /// Vergessen und melden
    fn judge(&mut self, w: &mut World) {
        let (now, dt) = (w.time, w.dt);
        let mut last = (0, 10.0);
        for ((who, of), t) in &mut self.tracks {
            let since = (now - t.time) as f32;
            if last.0 != *who {
                last = (*who, self.list.get(who).map_or(10.0, |d| d.memory));
            }
            let memory = last.1;
            if t.level == 2 && since > memory {
                (t.level, t.aware) = (0, DOUBT * 0.9);
                w.events.push(note("lost", *who, *of, t));
            } else if t.level < 2 && since > 1.5 {
                t.aware = (t.aware - dt / 7.0).max(0.0);
            }
            let level = level(t.aware);
            if level > t.level {
                w.events.push(note(if level == 2 { "spotted" } else { "suspicious" }, *who, *of, t));
                t.level = level;
            } else if t.level == 1 && t.aware < DOUBT * 0.5 {
                t.level = 0;
                w.events.push(note("calm", *who, *of, t));
            }
        }
        self.tracks.retain(|_, t| t.aware > 0.0 || t.level > 0);
        self.heard.retain(|h| now - h.time < 2.0);
    }
}
fn level(aware: f32) -> u8 {
    if aware >= 1.0 { 2 } else { u8::from(aware >= DOUBT) }
}
fn note(kind: &'static str, who: u32, by: u32, t: &Track) -> Event {
    Event::Note { kind, who, by, pos: t.at, name: t.how.into(), value: t.aware }
}
