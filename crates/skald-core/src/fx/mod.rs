//! Funken, Schneestaub, Atem, Splitter, Klingenspuren, Blitze, Ringe. Beschrieben als Tabelle, simuliert auf dem
//! Prozessor. Jede Art hat ihre Datei, hier laufen sie zusammen.
mod bolt;
mod particles;
mod ribbon;
mod ring;
mod tracer;
mod trail;

pub use bolt::BoltDesc;
pub use particles::{Emitter, FxDesc, KINDS};
pub use ribbon::beam;
pub use ring::RingDesc;
pub use tracer::TracerDesc;
pub use trail::TrailDesc;

use crate::scene::Rng;
use bolt::Bolt;
use glam::Vec3;
use particles::P;
use ribbon::{Glow, Ribbon};
use ring::Ring;
use skald_render::RibbonVert;
use tracer::Tracer;
use trail::Trail;

pub struct Fx {
    p: Vec<P>,
    trails: Vec<Trail>,
    bolts: Vec<Bolt>,
    rings: Vec<Ring>,
    tracers: Vec<Tracer>,
    pub emitters: Vec<Emitter>,
    rng: Rng,
}
impl Default for Fx {
    fn default() -> Self {
        Self {
            p: vec![],
            trails: vec![],
            bolts: vec![],
            rings: vec![],
            tracers: vec![],
            emitters: vec![],
            rng: Rng(99),
        }
    }
}

impl Fx {
    pub fn trail(&mut self, id: u32, who: u32, d: TrailDesc) {
        self.trails.push(Trail::new(id, who, d));
    }
    pub fn bolt(&mut self, d: BoltDesc) {
        let seed = (self.rng.range(0.0, 1.0) * 1e9) as u64;
        self.bolts.push(Bolt::new(d, seed));
    }
    pub fn tracer(&mut self, d: TracerDesc) {
        self.tracers.push(Tracer::new(d));
    }
    pub fn ring(&mut self, d: RingDesc, floor: Option<Vec3>) {
        self.rings.push(Ring::new(d, floor));
    }
    /// Quelle oder Spur beenden. Was schon fliegt, vergeht von selbst.
    pub fn stop(&mut self, id: u32) {
        self.emitters.retain(|e| e.id != id);
        self.trails.iter_mut().filter(|t| t.id == id).for_each(|t| t.on = false);
    }
    /// Laufende Spuren und wem sie folgen
    pub fn trails(&self) -> Vec<(u32, u32)> {
        self.trails.iter().filter(|t| t.on).map(|t| (t.id, t.who)).collect()
    }
    /// Neue Lage der Klinge eintragen. Ohne Klinge endet die Spur
    pub fn sweep(&mut self, id: u32, blade: Option<(Vec3, Vec3)>) {
        if let Some(t) = self.trails.iter_mut().find(|t| t.id == id) {
            t.sweep(blade);
        }
    }

    /// Ein Bild weiter. `ground`: Höhe des Bodens, `see`: Höhe des Wasserspiegels
    pub fn step(&mut self, dt: f32, wind: Vec3, ground: &dyn Fn(f32, f32) -> f32, see: &dyn Fn(f32, f32) -> f32) {
        self.trails.retain_mut(|t| t.step(dt));
        self.bolts.retain_mut(|b| b.step(dt));
        self.rings.retain_mut(|r| r.step(dt));
        self.tracers.retain_mut(|t| t.step(dt));
        self.emit(dt);
        self.p.retain_mut(|p| p.step(dt, wind, ground, see));
    }
    /// Was in der alten Szene noch flog, fliegt in der neuen um `by` verschoben weiter.
    pub fn inherit(&mut self, old: &mut Fx, by: Vec3) {
        self.p.append(&mut old.p);
        self.p.iter_mut().for_each(|p| p.shift(by));
    }
    /// Lichter der Effekte: Ort, Farbe, Stärke, Reichweite
    pub fn lights(&self) -> Vec<Glow> {
        let mut v = vec![];
        v.extend(self.bolts.iter().filter_map(Bolt::lights).flatten());
        v.extend(self.rings.iter().filter_map(Ring::light));
        v.extend(self.trails.iter().filter_map(Trail::light));
        v
    }
    /// Bänder als Dreiecke: Spuren, Blitze, Ringe
    pub fn ribbons(&self, cam: Vec3, ground: &dyn Fn(f32, f32) -> f32) -> Vec<RibbonVert> {
        let mut o = Ribbon::default();
        self.trails.iter().for_each(|t| t.draw(&mut o));
        self.bolts.iter().for_each(|b| b.draw(&mut o, cam));
        self.rings.iter().for_each(|r| r.draw(&mut o, ground));
        self.tracers.iter().for_each(|t| t.draw(&mut o.verts, cam));
        o.verts
    }
}
