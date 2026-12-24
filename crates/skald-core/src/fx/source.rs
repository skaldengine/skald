//! Laufende Effekte: wo sie sind, was sie in diesem Schritt ausstoßen und wie sie leuchten.
use super::{Fx, flow::beside, ribbon::Glow};
use crate::effects::{EffectDesc, EmitterDesc, FlowDesc, Library, Shape};
use glam::{Quat, Vec3};
use skald_render::{EffectGust, Shade, VolumeView};
use std::sync::Arc;

/// Teil eines Dings, auf dem es gerade brennt: Mitte in dessen Richtungen und Umkreis, in Metern
#[derive(Clone, Copy)]
pub struct Patch {
    pub at: Vec3,
    pub reach: f32,
    /// Höhe der Flammen, 0 bis 1
    pub power: f32,
}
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
    /// Faktor für das Licht
    pub light: f32,
    /// Tempo, das sie ihren Teilchen mitgibt. Wer einem Ding folgt, misst es selbst
    pub vel: Vec3,
    /// Sein Ding ist unsichtbar
    pub hidden: bool,
    /// Werte für die Shader des Spiels an seinen Teilchen, sie gehen vor denen aus der Datei
    pub values: Shade,
    /// Mitte und halbe Kanten des Dings, dem sie folgt, in dessen Richtungen. Nur wenn es ringsum brennen soll
    pub body: Option<(Vec3, Vec3)>,
    /// Nur hier auf dem Ding. Der Ort der Quelle ist dann die Mitte davon
    pub patch: Option<Patch>,
    /// Ort im letzten Schritt: Dazwischen verteilen sich die Teilchen, sonst entstünden Klumpen
    last: Vec3,
    pub(super) age: f32,
    acc: Vec<f32>,
    /// Warum nichts kommt, steht schon im Protokoll
    warned: bool,
}
/// Wer in einem Schritt weiter kommt, ist nicht geflogen, sondern woanders hingestellt. Meter
const LEAP: f32 = 30.0;
/// `EffectBatch::shape`: ein Teil der Oberfläche
const SPOT: u32 = 4;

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
            light: 1.0,
            vel: Vec3::ZERO,
            hidden: false,
            values: Shade::new(),
            body: None,
            patch: None,
            last: Vec3::NAN,
            age: 0.0,
            warned: false,
        }
    }
    /// Nach einem nahtlosen Szenenwechsel: Es geht am neuen Ort weiter
    pub fn shift(&mut self, by: Vec3) {
        self.pos += by;
        self.last += by;
    }
    fn on(&self) -> bool {
        let real = self.pos.is_finite() && self.rot.is_finite();
        self.rate > 0.0 && self.scale > 0.0 && !self.hidden && real
    }
    /// Brennt sie gerade so, dass die Karte es strömen lassen kann?
    pub(super) fn flow(&self) -> Option<&FlowDesc> {
        let f = self.effect.flow.as_ref().filter(|_| self.on())?;
        let runs = self.age >= f.delay && (f.seconds <= 0.0 || self.age < f.delay + f.seconds);
        runs.then_some(f)
    }
    /// Kommt da noch etwas?
    fn lasts(&self) -> bool {
        let more = |e: &EmitterDesc| {
            self.age <= e.delay
                || (e.rate > 0.0 || e.per_metre > 0.0) && (e.duration <= 0.0 || self.age < e.delay + e.duration)
        };
        let glow = self.effect.light.as_ref().is_some_and(|l| l.life > 0.0 && self.age < l.delay + l.life);
        // Ein Licht ohne Ende hält eine Quelle nur wach, wenn sie sonst nichts hat
        let lamp = self.effect.emitter.is_empty()
            && self.effect.volume.is_empty()
            && self.effect.push.is_none()
            && self.effect.flow.as_ref().is_none_or(|f| f.seconds <= 0.0)
            && self.effect.light.as_ref().is_none_or(|l| l.life <= 0.0);
        let burns = self.effect.volume.iter().any(|v| v.loops || self.age < v.delay + v.seconds);
        let flows = self.effect.flow.as_ref().is_some_and(|f| self.age < f.delay + f.seconds);
        let blows = self.effect.push.as_ref().is_some_and(|p| self.age < p.delay + p.life);
        glow || burns || flows || blows || lamp || self.effect.emitter.iter().any(more)
    }
    /// `air`: Luft an einem Ort, in m/s
    /// `share`: So viel davon ist noch zu sehen, der Rest strömt
    fn volumes(&self, share: f32, air: &dyn Fn(Vec3) -> Vec3) -> impl Iterator<Item = VolumeView> {
        let (x, k) = (self.rot * Vec3::X, self.scale);
        self.effect.volume.iter().filter(move |_| self.on() && share > 0.01).filter_map(move |v| {
            let (pos, height) = (self.pos + self.rot * v.at * k, v.height * k);
            let part = v.part(self.age + if v.loops { self.id as f32 * 0.37 } else { 0.0 })?;
            // Je höher es ist, desto schneller steigt es, und desto weniger neigt es sich. Eine Explosion treibt erst ab
            let wave = (self.age * 0.9 + self.id as f32).sin() * 0.6 + (self.age * 2.3).sin() * 0.4;
            let bend = v.wind * if v.loops { 1.0 + 0.3 * wave } else { part } / (9.8 * height.max(0.1)).sqrt();
            let lean = (air(pos + Vec3::Y * height * 0.5) * bend).with_y(0.0).clamp_length_max(1.0);
            Some(VolumeView {
                file: v.file.clone(),
                pos,
                height,
                lean: [lean.x, lean.z],
                yaw: (-x.z).atan2(x.x),
                part,
                loops: v.loops,
                heat: v.heat * share * if v.loops { self.rate.min(1.5) } else { 1.0 },
                density: v.density * share * self.tint[3],
                color: v.color,
                tint: std::array::from_fn(|i| v.tint[i] * self.tint[i]),
            })
        })
    }
    fn gust(&self) -> Option<EffectGust> {
        let p = self.effect.push.as_ref().filter(|_| self.on())?;
        let age = self.age - p.delay;
        if !(0.0..p.life).contains(&age) {
            return None;
        }
        // Vorn wird sie immer langsamer, dahinter legt sich die Luft
        let (t, radius) = (1.0 - age / p.life, p.radius * self.scale);
        Some(EffectGust {
            pos: (self.pos + self.rot * p.at * self.scale).into(),
            radius,
            power: p.power * self.scale.sqrt() * t * t,
            front: radius * (1.0 - t * t),
            age,
            pad: 0,
        })
    }
    fn glow(&self) -> Option<(Glow, f32, u32)> {
        let l = self.effect.light.as_ref().filter(|l| self.on() && self.age >= l.delay)?;
        let (t, k) = (self.age - l.delay, self.id as f32 * 1.7);
        let wave = (t * 11.0 + k).sin() * 0.6 + (t * 23.0 + k * 2.0).sin() * 0.4;
        let left = if l.life > 0.0 { (1.0 - t / l.life).max(0.0).powi(2) } else { 1.0 };
        let strong = self.patch.map_or(self.rate.min(1.5), |p| p.power);
        let power = l.power * (1.0 + l.flicker * wave).max(0.0) * left * strong * self.light;
        let color = std::array::from_fn(|i| l.color[i] * self.tint[i]);
        let pos = self.pos + self.rot * l.at * self.scale;
        (power > 0.0).then_some(((pos, color, power * self.scale, l.range), l.fog, self.id))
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
            s.warned = false;
        }
        let (old, effect) = (s.age, s.effect.clone());
        s.age += dt;
        // Nach einem Sprung läge sonst eine Spur durch die ganze Welt
        let near = s.pos.distance_squared(s.last) < LEAP * LEAP;
        let step = if near { s.pos - s.last } else { Vec3::ZERO };
        s.last = s.pos;
        self.stock.settle(s.id, s.pos, s.rot);
        let (way, own) = (step.length(), if s.follow.is_some() && dt > 0.0 { step / dt } else { s.vel });
        if !s.on() {
            return;
        }
        let over = self.flows.over(s.id);
        for (k, e) in effect.emitter.iter().enumerate() {
            let from = s.pos + s.rot * e.at * s.scale;
            let lot = if over.is_some() { self.rng.f() } else { 0.0 };
            let (part, up) = beside(e.beside_flow(), over, from.y, lot);
            let first = s.age > e.delay && (old <= e.delay || old == 0.0);
            let runs = s.age > e.delay && (e.duration <= 0.0 || old < e.delay + e.duration);
            let mut n = if first { (e.burst as f32 * part).round() as u32 } else { 0 };
            if runs {
                let more = (e.rate * dt + e.per_metre * way.min(20.0) / s.scale.max(0.05)) * s.rate * part;
                // Mehr passt nicht auf die Karte
                s.acc[k] += if more.is_finite() { more.min(1e5) } else { 0.0 };
                n = n.saturating_add(s.acc[k] as u32);
                s.acc[k] = s.acc[k].fract();
            }
            let burst = first && e.burst > 0;
            if n == 0 || self.muted && !burst {
                continue;
            }
            let late = if burst { self.begin(&s.name, k, s.pos) } else { Some(0.0) };
            let Some(late) = late else { continue };
            let worn = (!s.values.is_empty() && !e.shader.is_empty()).then(|| e.shaded(&s.values));
            let (e, who) = worn.as_ref().map_or((e, None), |o| (o, Some((s.id, k))));
            let (from, k) = (from + Vec3::Y * up, s.scale);
            let home = if e.is_tied() { self.stock.home(s.id, (s.pos, s.rot, s.scale), e.life[1]) } else { 0 };
            let r = self.release(l, e, effect.range, (n, late, who), |b| {
                (b.home, b.thing) = (home, if e.shape == Shape::Surface { s.follow.unwrap_or(0) } else { 0 });
                b.pos = from.into();
                (b.step, b.span) = if e.rate > 0.0 || e.per_metre > 0.0 { (step.into(), dt) } else { ([0.0; 3], 0.0) };
                b.rot = s.rot.into();
                b.area = b.area.map(|v| v * k);
                b.vel = (Vec3::from(b.vel) * k.sqrt() + s.rot.inverse() * own * e.inherit).into();
                b.spread *= k.sqrt();
                b.outward *= k.sqrt();
                b.size = b.size.map(|v| v * k);
                b.tint = s.tint;
                if let Some(p) = s.patch.filter(|_| b.thing > 0) {
                    // Oberfläche nur in diesem Umkreis, siehe `born` in effect_step.slang
                    (b.shape, b.pos, b.area) = (SPOT, s.pos.into(), [p.reach; 3]);
                }
            });
            if let Err(e) = r
                && !std::mem::replace(&mut s.warned, true)
            {
                log::warn!("effect '{}': {e:#}", s.name);
            }
        }
    }
    /// `wind`: Luft an einem Ort, noch ohne die Druckwellen
    pub fn volumes(&self, cam: Vec3, wind: &dyn Fn(Vec3) -> Vec3) -> Vec<VolumeView> {
        let near = |s: &&Source| s.pos.distance(cam) < s.effect.range.max(1.0) + s.scale;
        let gusts = self.own_gusts();
        let mut all = vec![];
        for s in self.sources.iter().filter(near) {
            // Die eigene Druckwelle steckt schon in der Rechnung
            let air = |p: Vec3| wind(p) + gusts.iter().filter(|g| g.0 != s.id).map(|g| g.1.at(p)).sum::<Vec3>();
            all.extend(s.volumes(self.flows.over(s.id).map_or(1.0, |o| 1.0 - o.0), &air));
        }
        all
    }
    /// Druckwellen mit der Quelle, aus der sie kommen
    pub(super) fn own_gusts(&self) -> Vec<(u32, EffectGust)> {
        self.sources.iter().filter_map(|s| Some((s.id, s.gust()?))).collect()
    }
    /// Druckwellen, die gerade laufen
    pub fn gusts(&self) -> impl Iterator<Item = EffectGust> {
        self.sources.iter().filter_map(Source::gust)
    }
    pub(super) fn glows(&self) -> impl Iterator<Item = (Glow, f32, u32)> {
        self.sources.iter().filter_map(Source::glow)
    }
}
