//! Laufende Effekte: wo sie sind, was sie in diesem Schritt ausstoßen und wie sie leuchten.
use super::{Fx, ribbon::Glow};
use crate::effects::{EffectDesc, EmitterDesc, Library};
use glam::{Quat, Vec3};
use skald_render::VolumeView;
use std::sync::Arc;

#[derive(Clone)]
pub struct Source {
    pub id: u32,
    /// Ding, dem die Quelle folgt. `offset` und `turn` gelten dann in dessen Koordinaten
    pub follow: Option<u32>,
    pub offset: Vec3,
    pub turn: Quat,
    pub effect: Arc<EffectDesc>,
    /// Name in der Bibliothek, leer bei Quellen aus `fx:emitter`
    pub name: String,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: f32,
    pub tint: [f32; 4],
    /// Faktor für alle Raten, 0 = Pause
    pub rate: f32,
    /// Tempo, das sie ihren Teilchen mitgibt. Wer einem Ding folgt, misst es selbst
    pub vel: Vec3,
    /// Sein Ding ist unsichtbar
    pub hidden: bool,
    /// Ort im letzten Schritt: Dazwischen verteilen sich die Teilchen, sonst entstünden Klumpen
    last: Vec3,
    age: f32,
    acc: Vec<f32>,
}
impl Source {
    pub fn new(id: u32, effect: Arc<EffectDesc>, pos: Vec3) -> Self {
        Self {
            id,
            follow: None,
            offset: Vec3::ZERO,
            turn: Quat::IDENTITY,
            acc: vec![0.0; effect.emitter.len()],
            effect,
            name: String::new(),
            pos,
            rot: Quat::IDENTITY,
            scale: 1.0,
            tint: [1.0; 4],
            rate: 1.0,
            vel: Vec3::ZERO,
            hidden: false,
            last: Vec3::NAN,
            age: 0.0,
        }
    }
    fn on(&self) -> bool {
        self.rate > 0.0 && !self.hidden
    }
    /// Kommt da noch etwas?
    fn lasts(&self) -> bool {
        let more = |e: &EmitterDesc| {
            self.age <= e.delay
                || (e.rate > 0.0 || e.per_metre > 0.0) && (e.duration <= 0.0 || self.age < e.delay + e.duration)
        };
        let glow = self.effect.light.as_ref().is_some_and(|l| l.life > 0.0 && self.age < l.life);
        // Ein Licht ohne Ende hält eine Quelle nur wach, wenn sie auch Teilchen ausstößt oder keine hat
        let burns = self.effect.volume.iter().any(|v| v.loops || self.age < v.delay + v.seconds);
        glow || burns
            || self.effect.emitter.is_empty() && self.effect.volume.is_empty()
            || self.effect.emitter.iter().any(more)
    }
    fn volumes(&self) -> impl Iterator<Item = VolumeView> {
        let (x, k) = (self.rot * Vec3::X, self.scale);
        self.effect.volume.iter().filter(|_| self.on()).filter_map(move |v| {
            Some(VolumeView {
                file: v.file.clone(),
                pos: self.pos + self.rot * v.at * k,
                height: v.height * k,
                yaw: (-x.z).atan2(x.x),
                part: v.part(self.age + if v.loops { self.id as f32 * 0.37 } else { 0.0 })?,
                loops: v.loops,
                heat: v.heat * if v.loops { self.rate.min(1.5) } else { 1.0 },
                density: v.density * self.tint[3],
                color: v.color,
                tint: std::array::from_fn(|i| v.tint[i] * self.tint[i]),
            })
        })
    }
    fn glow(&self) -> Option<(Glow, f32)> {
        let l = self.effect.light.as_ref().filter(|_| self.on())?;
        let (t, k) = (self.age, self.id as f32 * 1.7);
        let wave = (t * 11.0 + k).sin() * 0.6 + (t * 23.0 + k * 2.0).sin() * 0.4;
        let left = if l.life > 0.0 { (1.0 - t / l.life).max(0.0).powi(2) } else { 1.0 };
        let power = l.power * (1.0 + l.flicker * wave).max(0.0) * left * self.rate.min(1.5);
        let color = std::array::from_fn(|i| l.color[i] * self.tint[i]);
        let pos = self.pos + self.rot * l.at * self.scale;
        (power > 0.0).then_some(((pos, color, power * self.scale, l.range), l.fog))
    }
}

impl Fx {
    /// Alle Quellen stoßen aus, was in dieser Zeit fällig ist.
    pub(super) fn emit(&mut self, l: &Library, dt: f32) {
        let mut all = std::mem::take(&mut self.sources);
        for s in &mut all {
            self.emit_one(l, s, dt);
        }
        all.retain(Source::lasts);
        self.sources = all;
    }
    fn emit_one(&mut self, l: &Library, s: &mut Source, dt: f32) {
        // Ersetzt von `skald set`
        if let Some(new) = l.get(&s.name).ok().filter(|e| !s.name.is_empty() && !Arc::ptr_eq(e, &s.effect)) {
            s.effect = new.clone();
            s.acc.resize(s.effect.emitter.len(), 0.0);
        }
        let (old, effect) = (s.age, s.effect.clone());
        s.age += dt;
        let step = if s.last.is_finite() { s.pos - s.last } else { Vec3::ZERO };
        s.last = s.pos;
        let (way, own) = (step.length(), if s.follow.is_some() && dt > 0.0 { step / dt } else { s.vel });
        if !s.on() {
            return;
        }
        for (k, e) in effect.emitter.iter().enumerate() {
            let first = s.age > e.delay && (old < e.delay || old == 0.0);
            let runs = s.age > e.delay && (e.duration <= 0.0 || old < e.delay + e.duration);
            let mut n = if first { e.burst } else { 0 };
            if runs {
                s.acc[k] += (e.rate * dt + e.per_metre * way.min(20.0) / s.scale.max(0.05)) * s.rate;
                n += s.acc[k] as u32;
                s.acc[k] = s.acc[k].fract();
            }
            let burst = first && e.burst > 0;
            if n == 0 || self.muted && !burst {
                continue;
            }
            let late = if burst { self.begin(&s.name, k, s.pos) } else { Some(0.0) };
            let Some(late) = late else { continue };
            let (from, k) = (s.pos + s.rot * e.at * s.scale, s.scale);
            let r = self.release(l, e, effect.range, (n, late), |b| {
                b.pos = from.into();
                (b.step, b.span) = if e.rate > 0.0 || e.per_metre > 0.0 { (step.into(), dt) } else { ([0.0; 3], 0.0) };
                b.rot = s.rot.into();
                b.area = b.area.map(|v| v * k);
                b.vel = (Vec3::from(b.vel) * k.sqrt() + s.rot.inverse() * own * e.inherit).into();
                b.spread *= k.sqrt();
                b.outward *= k.sqrt();
                b.size = b.size.map(|v| v * k);
                b.tint = s.tint;
            });
            if let Err(e) = r {
                log::warn!("effect '{}': {e:#}", s.name);
            }
        }
    }
    pub fn volumes(&self, cam: Vec3) -> Vec<VolumeView> {
        let near = |s: &&Source| s.pos.distance(cam) < s.effect.range.max(1.0) + s.scale;
        self.sources.iter().filter(near).flat_map(Source::volumes).collect()
    }
    pub(super) fn glows(&self) -> impl Iterator<Item = (Glow, f32)> {
        self.sources.iter().filter_map(Source::glow)
    }
}
