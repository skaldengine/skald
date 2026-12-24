//! Effekte im Studio: wie weit sie reichen, wann man sie am besten sieht, und wie ihre Zeit vergeht.
use super::stage::Size;
use anyhow::Result;
use glam::Vec3;
use skald_core::{
    assets::Assets,
    effects::{EffectDesc, EmitterDesc, Library, Shape},
    world::World,
};
use skald_editor::{asset::AssetKind, preview::Want};
use std::{sync::Arc, time::Instant};

/// Pause, bevor beginnt, was von selbst endet. So lange wartet es höchstens auf die letzten Teilchen
const REST: [f32; 2] = [0.5, 3.0];

/// Ein Kasten um das, was fliegt, geschätzt: Wo ein Teilchen wirklich ist, weiß nur die Karte
pub fn size(d: &EffectDesc) -> Size {
    let (mut min, mut max, mut fall) = (Vec3::INFINITY, Vec3::NEG_INFINITY, 0.0f32);
    let mut add = |mid: Vec3, half: Vec3| (min, max) = (min.min(mid - half), max.max(mid + half));
    if on_a_thing(d) {
        add(Vec3::Y * THING, Vec3::splat(THING));
    }
    for e in d.emitter.iter().filter(|e| e.shape != Shape::Surface) {
        let (way, air) = flight(e);
        let grown = e.grow.iter().map(|g| g[1]).fold(1.0, f32::max);
        let wide = Vec3::splat((e.spread * 0.6 + e.outward) * air + e.size[1] * grown);
        add(e.at, e.area + Vec3::splat(e.size[1]));
        add(e.at + way, e.area + wide);
        // Was tropft und rieselt, braucht Luft unter sich. Was hochspringt, darf auf den Boden zurückfallen
        if e.gravity > 0.5 && e.vel.y + e.spread + e.outward < 0.5 {
            fall = fall.max((-way.y - e.at.y).min(1.5));
        }
        fall = fall.max(e.area.y - e.at.y);
    }
    for v in &d.volume {
        add(v.at + Vec3::Y * v.height * 0.5, Vec3::new(0.35, 0.5, 0.35) * v.height);
    }
    if let Some(p) = &d.push {
        add(p.at, Vec3::splat(p.radius * 0.3));
    }
    if min.x > max.x {
        return Size { mid: Vec3::ZERO, r: 0.6, low: -0.3 };
    }
    let low = -fall.max(0.0);
    let min = min.max(Vec3::new(f32::MIN, low, f32::MIN));
    let max = max.max(min);
    // Weiter weg als `range` entsteht nichts
    let r = ((max - min).length() / 2.0).clamp(0.12, 6.0).min(d.range * 0.2);
    Size { mid: (min + max) / 2.0, r: r.max(0.05), low }
}
/// Halbmesser der Kugel, von der abfällt, was von Oberflächen kommt
pub const THING: f32 = 0.5;
/// Kommt etwas von der Oberfläche eines Dings? Dann braucht die Bühne eines
fn on_a_thing(d: &EffectDesc) -> bool {
    d.emitter.iter().any(|e| e.shape == Shape::Surface)
}
/// Der Effekt, den das Studio zeigen soll. Was sich nicht lesen lässt, meldet später die Welt
pub fn wanted(a: &Assets, w: &Want) -> Option<Arc<EffectDesc>> {
    let l = Library::load(a).ok().filter(|_| w.asset.kind == AssetKind::Effect)?;
    l.get(&w.asset.name).ok().cloned()
}
pub fn needs_thing(a: &Assets, w: &Want) -> bool {
    wanted(a, w).is_some_and(|d| on_a_thing(&d))
}
/// Kann die Bühne, die schon steht, auch diese Fassung zeigen? Sonst fehlt ihr ein Modell oder die Kugel
pub fn fits(stage: &Assets, w: &World, new: &EffectDesc) -> bool {
    let known = |m: &String| m.is_empty() || stage.models.contains_key(m);
    let thing = w.entities.iter().any(|e| e.effect.is_some() && !e.model.is_empty());
    new.emitter.iter().all(|e| known(&e.model)) && (thing || !on_a_thing(new))
}
/// Weg eines Teilchens, bis es blass wird, und wie weit es ein Tempo von 1 m/s dabei trägt
fn flight(e: &EmitterDesc) -> (Vec3, f32) {
    let (t, drag) = (((e.life[0] + e.life[1]) * 0.5).min(4.0) * 0.8, e.drag.max(0.01));
    let air = (1.0 - (-drag * t).exp()) / drag;
    (e.vel * air - Vec3::Y * e.gravity * (t - air) / drag, air)
}
/// Nach so vielen Sekunden zeigt ein einzelnes Bild am meisten
fn moment(d: &EffectDesc) -> f32 {
    let life = |e: &EmitterDesc| (e.life[0] + e.life[1]) * 0.5;
    let runs = |e: &&EmitterDesc| e.rate > 0.0 || e.per_metre > 0.0;
    let long = d.emitter.iter().filter(runs).map(life).fold(0.0, f32::max);
    if long > 0.0 {
        return long.clamp(0.8, 2.6);
    }
    let first = d.emitter.iter().map(|e| e.delay + life(e) * 0.3);
    let smoke = d.volume.iter().map(|v| v.delay + v.seconds * 0.35);
    first.chain(smoke).reduce(f32::max).unwrap_or(0.1).clamp(0.05, 1.2)
}
/// Nur eine Quelle, wenn jemand sie für sich sehen will
pub fn alone(w: &mut World, want: &Want) -> Result<()> {
    let Some(k) = want.run.only.filter(|_| want.asset.kind == AssetKind::Effect) else { return Ok(()) };
    let d = w.effects.get(&want.asset.name)?.clone();
    let Some(e) = d.emitter.get(k) else { return Ok(()) };
    w.effects.put(&want.asset.name, EffectDesc { range: d.range, emitter: vec![e.clone()], ..Default::default() })
}

/// Zeit eines Effekts auf der Bühne
#[derive(Default)]
pub struct Pace {
    last: Option<Instant>,
    /// So lange stößt schon nichts mehr
    idle: f32,
    age: f32,
    moment: f32,
    /// Spuren entstehen nur, wo sich etwas bewegt: So weit fährt die Quelle hin und her, Meter
    path: f32,
}
impl Pace {
    pub fn of(w: &World, want: &Want) -> Self {
        let effect = w.effects.get(&want.asset.name).ok().filter(|_| want.asset.kind == AssetKind::Effect);
        let Some(d) = effect else { return Self::default() };
        let path = if d.emitter.iter().any(|e| e.per_metre > 0.0) { 1.2 } else { 0.0 };
        Self { moment: moment(d), path, ..Default::default() }
    }
    /// Ein Bild weiter. `fixed`: Nach so vielen Bildern soll der beste Augenblick da sein, sonst gilt die Uhr
    pub fn pass(&mut self, w: &mut World, want: &Want, fixed: Option<u32>) {
        let real = self.last.replace(Instant::now()).map_or(1.0 / 60.0, |t| t.elapsed().as_secs_f32().min(0.05));
        if want.asset.kind != AssetKind::Effect {
            return w.breathe(if want.runs() { real * want.run.speed } else { 0.0 });
        }
        let dt = fixed.map_or(real * want.run.speed, |n| self.moment / n as f32);
        self.age += dt;
        w.breathe(dt);
        let id = w.entities.iter().find(|e| e.effect.is_some()).map(|e| e.id);
        if let Some(e) = id.filter(|_| self.path > 0.0).and_then(|id| w.get_mut(id)) {
            e.pos.x = (self.age * 1.6).sin() * self.path;
        }
        w.run_effects();
        // Hier hört niemand zu
        w.audio.clear();
        if fixed.is_some() || dt == 0.0 || !w.fx.sources.is_empty() {
            return;
        }
        self.idle += real;
        if self.idle > REST[1] || self.idle > REST[0] && !w.fx.busy() {
            self.restart(w);
        }
    }
    pub fn restart(&mut self, w: &mut World) {
        (self.idle, self.age) = (0.0, 0.0);
        let ids: Vec<u32> = w.entities.iter().filter(|e| e.effect.is_some()).map(|e| e.id).collect();
        for id in ids {
            if let Err(e) = w.renew_effect(id) {
                log::debug!("{e:#}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::effects::built_in_texts;

    fn of(name: &str) -> EffectDesc {
        toml::from_str(built_in_texts().iter().find(|t| t.0 == name).unwrap().1).unwrap()
    }
    #[test]
    fn every_effect_fits_the_stage() {
        for (n, t) in built_in_texts() {
            let d: EffectDesc = toml::from_str(t).unwrap();
            let s = size(&d);
            assert!(s.mid.is_finite() && s.r > 0.0 && s.r <= 6.0 && s.low <= 0.0, "{n}: {s:?}");
            assert!((0.05..=2.6).contains(&moment(&d)), "{n}: {}", moment(&d));
        }
    }
    #[test]
    fn drops_have_room_to_fall() {
        assert!(size(&of("drip")).low < -1.0);
        assert_eq!(size(&of("stone_hit")).low, 0.0);
    }
}
