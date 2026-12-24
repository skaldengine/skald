//! Raumakustik aus der Geometrie: Strahlen gegen die Kollisionskörper messen Größe, Dämpfung und Offenheit der
//! Umgebung, finden Wände für Echos und Wege um Ecken. Rechnet mit der Welt im festen Takt, gleiche Aufzeichnung
//! ergibt also gleichen Raum. Ohne `[sound] space = true` gibt es davon nichts.
mod echo;
mod near;
mod portal;
mod room;
mod route;
mod trace;

pub use near::Near;
pub use portal::Portal;
pub use room::{Room, corner};
pub use route::{Heard, Route};

use crate::{
    audio::book::Surfaces,
    scene::SceneSound,
    world::{Entity, World},
};
use echo::Walls;
use glam::{Vec3, Vec3Swizzles};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    mem::take,
    sync::Arc,
};

/// Mittlere Frequenz der drei Bänder in Hz
pub const HZ: [f32; 3] = [200.0, 1200.0, 5500.0];
/// Was Luft je Meter schluckt, als Energie (20 °C, 50 % Feuchte)
pub const AIR: [f32; 3] = [0.0001, 0.0012, 0.0085];
/// So viele verfolgte Wege bleiben im Gedächtnis
const MEMORY: usize = 256;
/// Nach einem Schnitt oder Sprung sofort so viele
const BURST: usize = 160;
/// Teilen sich mehrere Spieler die Strahlen, bekommt jeder wenigstens so viele
const LEAST: usize = 6;

pub struct Acoustics {
    pub desc: SceneSound,
    pub surfaces: Arc<Surfaces>,
    /// Oberfläche von Gelände und allem Unbekannten
    ground: u16,
    walls_are: u16,
    /// Oberfläche zu allem, woran sie hängt, siehe [`look`]
    known: HashMap<u64, u16>,
    count: u32,
    /// Um das Ohr des ersten Spielers und um die der anderen am selben Bildschirm
    pub here: Near,
    pub more: Vec<Near>,
    pub portals: Vec<Portal>,
    /// Zahl der Zonen, für die die Durchgänge stimmen
    key: u64,
    /// Strahlen im letzten Bild
    pub spent: usize,
}
/// Zwei Dinge desselben Modells sind nicht aus demselben: Eines hat andere Materialien, das andere ein Stichwort
fn look(e: &Entity) -> u64 {
    let mut h = DefaultHasher::new();
    (&e.model, &e.paint, &e.tags).hash(&mut h);
    h.finish()
}
impl Acoustics {
    pub fn new(desc: &SceneSound, surfaces: Arc<Surfaces>) -> Self {
        let find = |n: &str| surfaces.index(n).unwrap_or(0) as u16;
        Self {
            ground: find(&desc.ground),
            walls_are: find(&desc.walls),
            portals: vec![],
            key: u64::MAX,
            desc: desc.clone(),
            surfaces,
            known: HashMap::new(),
            count: 0,
            here: Near::default(),
            more: vec![],
            spent: 0,
        }
    }
    /// Oberfläche des Dings mit diesem Modell und diesen Materialien
    pub fn surface(&mut self, w: &World, entity: u32) -> u16 {
        let Some(e) = w.get(entity).filter(|_| entity != 0) else { return self.ground };
        let look = look(e);
        if let Some(s) = self.known.get(&look) {
            return *s;
        }
        let s = w.surface_of(&self.surfaces, e).map_or(self.walls_are, |s| s as u16);
        self.known.insert(look, s);
        s
    }
    /// Dasselbe, ohne nachzuschlagen: Was noch kein Strahl traf, ist eine Wand wie jede
    fn surface_known(&self, w: &World, entity: u32) -> u16 {
        match w.get(entity).filter(|_| entity != 0) {
            Some(e) => self.known.get(&look(e)).copied().unwrap_or(self.walls_are),
            None => self.ground,
        }
    }
    /// Durchgänge der geladenen Orte
    fn renew(&mut self, w: &World) {
        let key = w.zone_key();
        if self.key != key {
            self.key = key;
            portal::renew(&mut self.portals, w);
        }
    }
    fn step(&mut self, w: &World) {
        self.renew(w);
        self.spent = 0;
        let others = &w.panes.more;
        let rays = (self.desc.rays / (others.len() + 1)).max(self.desc.rays.min(LEAST));
        let (mut here, mut more) = (take(&mut self.here), take(&mut self.more));
        self.listen(w, &mut here, (w.seen_from.unwrap_or(w.cam.pos), w.cut), rays);
        more.resize_with(others.len(), Near::default);
        for (near, (cam, cut)) in more.iter_mut().zip(others) {
            self.listen(w, near, (cam.pos, *cut), rays);
        }
        (self.here, self.more) = (here, more);
    }
    /// Den Raum um ein Ohr weiter ausmessen. `cut`: Es ist mit einem Schnitt dorthin gekommen
    fn listen(&mut self, w: &World, near: &mut Near, (ear, cut): (Vec3, bool), rays: usize) {
        // Ein Ort, der keiner ist, bliebe im Gedächtnis und mit ihm ein Raum, den niemand hört
        if !ear.is_finite() {
            return;
        }
        // Wer mit einem Schritt woanders ist, hört auch sofort den anderen Raum
        let jump = cut || ear.distance(near.ear) > 6.0;
        let n = if jump { BURST } else { rays };
        if jump {
            near.chains.clear();
            near.next = 0;
            near.echo = Walls::default();
        }
        near.ear = ear;
        for _ in 0..n {
            let c = self.follow(w, ear);
            self.spent += c.n as usize + 1;
            near.echo.learn(&c, &self.surfaces);
            if near.chains.len() < MEMORY {
                near.chains.push(c);
            } else {
                near.chains[near.next] = c;
            }
            near.next = (near.next + 1) % MEMORY;
        }
        let secs = w.input.dt.clamp(0.001, 0.1);
        near.echo.fade(secs);
        let r = room::measure(&near.chains, ear, &self.surfaces, &self.desc);
        if jump { near.room = r } else { near.room.approach(&r, 1.0 - (-secs / 0.35).exp()) }
    }
}
impl World {
    /// Skripte stellen Türen schon, bevor das erste Mal gemessen wurde
    pub(crate) fn renew_portals(&mut self) {
        if let Some(mut a) = self.acoustics.take() {
            a.renew(self);
            self.acoustics = Some(a);
        }
    }
    /// Umgebung des Hörers weiter ausmessen, falls die Szene das will
    pub(crate) fn step_acoustics(&mut self) {
        if let Some(mut a) = self.acoustics.take() {
            a.step(self);
            self.acoustics = Some(a);
        }
    }
    /// Oberfläche des Geländes an einer Stelle: die der Straße oder des Bodens eines Landes, sonst `[sound] ground`
    pub fn soil_at(&self, p: Vec3) -> String {
        let all = &self.book.surfaces;
        let own = self.scape.as_ref().and_then(|s| {
            let (land, p) = (&s.country.land, p.xz());
            for l in land.lines.iter().rev().filter(|l| !l.desc.surface.is_empty()) {
                if l.way.within(p, l.widest * 0.5).is_some_and(|n| n.away <= l.way.at(n.s).width * 0.5) {
                    return all.find([&l.desc.surface[..]]);
                }
            }
            let g = &land.desc.ground[land.ground_on(p, self.dug().map(|d| &**d))?];
            let set = g.material.get("set").and_then(|s| s.as_str()).unwrap_or_default();
            let at = all.find([&g.name[..], set])?;
            // „wood“ als Boden ist der Wald und nicht die Diele
            if all.get(at).name == "wood" { all.find(["leaves"]) } else { Some(at) }
        });
        own.map_or_else(|| self.scene.sound.ground.clone(), |i| all.get(i).name.clone())
    }
    /// Oberfläche nach den Materialien und dem Namen des Modells
    pub fn surface_of(&self, s: &Surfaces, e: &Entity) -> Option<usize> {
        let painted = |m: &String| e.paint.as_ref().and_then(|p| p.get(m)).unwrap_or(m).clone();
        let mats: Vec<String> = self.materials_of(&e.model).iter().map(painted).collect();
        let names = mats.iter().map(|m| m.as_str()).chain([e.model.as_str()]);
        s.find(names.clone().chain(e.tags.iter().map(|t| t.as_str())))
    }
}

#[cfg(test)]
mod tests;
