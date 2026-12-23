//! Führungslicht der Figuren: Richtung aus dem Licht der Umgebung, Stärke danach, wie sie sich vom Hintergrund abheben.
use super::{Entity, World};
use crate::scene::RigDesc;
use glam::{FloatExt, Vec3};
use skald_render::{Lamp, Probe};
use std::collections::HashMap;

/// Dieser Lichtkanal gehört dem Führungslicht. Spiegelungen und Streulicht sehen ihn nie, siehe shaders/trace.slang
pub const CHANNEL: u8 = 1 << 7;
/// Woran der Renderer die Lampen wiedererkennt
const RIG: u64 = 5 << 60;
/// So rot, grün und blau hell ist etwas fürs Auge
const EYE: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);

/// Träge Werte einer Figur
#[derive(Clone, Default)]
pub struct Rigs {
    now: HashMap<u32, Mood>,
    /// Figur, die der Renderer zuletzt gemessen hat
    probed: Option<u32>,
}
#[derive(Clone, Copy)]
struct Mood {
    /// Licht, das ankommt: Richtung zu seiner Quelle, Farbe mal Stärke
    dir: Vec3,
    light: Vec3,
    /// Umgebung aus Himmel und Streulicht
    sky: Vec3,
    /// Seite der Kamera, auf der die Führung steht: -1 bis 1
    side: f32,
    /// Blendenstufen aus dem Messen: Kante, Aufhellung
    gain: [f32; 2],
}

impl World {
    /// `real`: vergangene Zeit. Läuft auch, wenn das Spiel steht, damit ein Halt keine Schatten einfriert
    pub(crate) fn step_rigs(&mut self, real: f32) {
        let on: Vec<u32> = self.rigged().map(|(e, _)| e.id).collect();
        let mut now = HashMap::new();
        for id in on {
            let e = self.get(id).unwrap();
            let new = self.surround(e);
            let k = 1.0 - (-real * 4.0).exp();
            let mood = match self.rigs.now.get(&id).filter(|_| !self.cut) {
                Some(o) => Mood {
                    dir: o.dir.lerp(new.dir, k).normalize_or(new.dir),
                    light: o.light.lerp(new.light, k),
                    sky: o.sky.lerp(new.sky, k),
                    side: o.side.lerp(new.side, k * 0.5),
                    gain: self.gain(o, id, real),
                },
                None => new,
            };
            now.insert(id, mood);
        }
        self.rigs.now = now;
    }
    /// Figuren mit Führungslicht, die nächste zuerst
    fn rigged(&self) -> impl Iterator<Item = (&Entity, &RigDesc)> {
        let eye = self.cam.pos;
        let mut v: Vec<_> = self
            .entities
            .iter()
            .filter(|e| e.visible && e.rig > 0.0)
            .filter_map(|e| Some((e, e.char.as_ref()?.rig.as_deref()?)))
            .filter(|(e, r)| e.pos.distance(eye) < r.far)
            .collect();
        v.sort_by(|a, b| a.0.pos.distance_squared(eye).total_cmp(&b.0.pos.distance_squared(eye)));
        v.truncate(4);
        v.into_iter()
    }
    /// Welches Licht bei der Figur ankommt
    fn surround(&self, e: &Entity) -> Mood {
        let env = self.env();
        let at = e.pos + Vec3::Y * height(e) * 0.75;
        let free = |to: Vec3, far: f32| self.phys.ray(at, to, far, self.height()).is_none();
        let (mut dir, mut light) = (Vec3::ZERO, Vec3::ZERO);
        let mut add = |to: Vec3, c: Vec3| {
            dir += to * c.dot(EYE);
            light += c;
        };
        let sun = env.sun_dir();
        if env.sun_strength > 0.0 && free(sun, 200.0) {
            add(sun, Vec3::from(env.sun_color) * env.sun_strength);
        }
        for l in self.lit().filter(|l| l.pos.distance(at) < l.range) {
            let (to, d) = ((l.pos - at).normalize_or(Vec3::Y), l.pos.distance(at));
            let edge = (1.0 - (d / l.range).powi(4)).max(0.0);
            if free(to, (d - 0.4).max(0.0)) {
                add(to, l.color * edge * edge / (d * d).max(0.2));
            }
        }
        // Unter freiem Himmel kommt er ganz an, in einer Höhle kaum
        let open = [Vec3::Y, Vec3::new(0.7, 0.7, 0.0), Vec3::new(-0.7, 0.7, 0.0), Vec3::new(0.0, 0.7, 0.7)];
        let share = open.iter().filter(|d| free(**d, 40.0)).count() as f32 / open.len() as f32;
        let sky = (Vec3::from(env.zenith) + Vec3::from(env.horizon)) * 0.5 * env.sky * share;
        let right = (self.cam.target - self.cam.pos).cross(Vec3::Y).normalize_or(Vec3::X);
        let dir = dir.normalize_or(Vec3::new(0.3, 0.8, 0.5));
        Mood { dir, light, sky, side: if dir.dot(right) < 0.0 { -1.0 } else { 1.0 }, gain: [0.0; 2] }
    }
    /// Hebt sie sich zu wenig ab, wird die Kante heller. Steht sie als schwarzer Umriss da, die Aufhellung
    fn gain(&self, o: &Mood, id: u32, real: f32) -> [f32; 2] {
        let (Some(e), Some(c)) = (self.get(id), self.contrast.filter(|_| self.rigs.probed == Some(id))) else {
            return o.gain;
        };
        let Some(r) = e.char.as_ref().and_then(|c| c.rig.as_deref()) else { return o.gain };
        let miss = r.contrast - c.abs();
        let dark = -c - r.contrast * 2.2;
        let most = r.adapt.max(0.0);
        let step = |old: f32, want: f32, low: f32| (old + want.clamp(-1.0, 1.0) * real * 1.5).clamp(low, most);
        [step(o.gain[0], miss, -most), step(o.gain[1], dark, 0.0)]
    }
    /// Lampen für alle Figuren mit Führungslicht
    pub(super) fn rig_lights(&self, out: &mut Vec<Lamp>) {
        for (e, r) in self.rigged() {
            let Some(m) = self.rigs.now.get(&e.id) else { continue };
            let h = height(e);
            let at = e.pos + Vec3::Y * h * 0.8;
            let back = (self.cam.pos - at).with_y(0.0).normalize_or(Vec3::Z);
            let side = Vec3::Y.cross(back).normalize_or(Vec3::X) * m.side;
            let far = (at.distance(self.cam.pos) / r.far - 0.7).max(0.0) / 0.3;
            let all = e.rig * (1.0 - far.min(1.0));
            let level = (m.light + m.sky * 3.0).dot(EYE).max(r.floor);
            let warm = tone(m.light + m.sky * 0.3);
            let sky = tone(m.sky + m.light * 0.15);
            // Führung: zwischen der wahren Richtung und einer, die ein Gesicht formt
            let key = (m.dir * 0.7 + side * 0.75 + back * 0.55 + Vec3::Y * 0.45).normalize();
            let rim = (side * -0.55 - back + Vec3::Y * 0.6).normalize();
            let fill = (back - side * 0.5 + Vec3::Y * 0.05).normalize();
            let (rim_gain, fill_gain) = (m.gain[0].exp2(), m.gain[1].exp2());
            let set = [
                (key, r.key * fill_gain, r.key_color.map_or(warm, Vec3::from), 0.35, 1.0),
                (rim, r.rim * rim_gain, r.rim_color.map_or(warm.lerp(sky, 0.5), Vec3::from), 0.12, 1.3),
                (fill, r.fill * fill_gain, r.fill_color.map_or(sky, Vec3::from), 0.6, 1.2),
            ];
            for (i, (dir, share, color, size, dist)) in set.into_iter().enumerate() {
                let d = h * 1.5 * dist;
                out.push(Lamp {
                    id: RIG | (e.id as u64) << 2 | i as u64,
                    pos: at + dir * d,
                    dir: -dir,
                    color: color * level * share * all * d * d,
                    radius: h * size,
                    range: d * 3.0,
                    channels: CHANNEL,
                    // Nur die Figur selbst steht im Weg, dafür reicht der kurze Weg
                    gap: d - h * 0.7,
                    fog: 0.0,
                    ..Default::default()
                });
            }
        }
    }
    /// Was der Renderer messen soll: die nächste Figur mit Führungslicht
    pub(super) fn probe(&self) -> Option<Probe> {
        let (e, _) = self.rigged().next()?;
        let h = height(e);
        Some(Probe { id: e.id, foot: e.pos + Vec3::Y * h * 0.35, head: e.pos + Vec3::Y * h, radius: h * 0.16 })
    }
    /// Ergebnis des Messens: Blendenstufen zwischen Figur und Hintergrund
    pub fn measured(&mut self, m: Option<(u32, f32)>) {
        self.rigs.probed = m.map(|m| m.0);
        self.contrast = m.map(|m| m.1);
    }
    /// Gehört das Ding zu einer Figur mit Führungslicht?
    pub(super) fn channels(&self, e: &Entity) -> u8 {
        let on = e.rig > 0.0 && self.rigs.now.contains_key(&e.id);
        e.channels & !CHANNEL | if on { CHANNEL } else { 0 }
    }
}
fn height(e: &Entity) -> f32 {
    e.char.as_ref().map_or(1.8, |c| c.height).max(0.3)
}
/// Farbe ohne Helligkeit, etwas blasser als das Licht selbst
fn tone(c: Vec3) -> Vec3 {
    let c = c / c.dot(EYE).max(1e-5);
    c.lerp(Vec3::ONE, 0.25)
}
