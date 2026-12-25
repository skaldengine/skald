//! Zerbrechliches: Ein Ding, dessen Modell in `breakables.toml` steht, zerfällt an seinen Bindungen, wo es getroffen
//! wird. Was den Halt verliert, fällt; was zu viel tragen muss, bricht nach.
mod blast;
mod collapse;
mod crack;
mod debris;
mod gape;
mod guests;
mod judge;
mod load;
mod share;
mod start;
mod tape;
mod truss;

pub use crack::Smash;
use crack::Tear;
pub(crate) use gape::{hurt_of, levels};
pub use judge::{Prop, Verdict, judge};
pub use share::Broken;
pub use tape::{Block, Lie};

use crate::{assets::ShardNames, phys::Shells};
use glam::{Mat4, Quat, Vec3};
use rapier3d::prelude::{ColliderHandle, RigidBodyHandle};
use skald_asset::shatter::{Bond, Grade, Shards, Stuff};
use skald_render::Instance;
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// Alles Zerbrochene einer Welt
#[derive(Clone, Default)]
pub struct Wrecks {
    /// Bruchstücke je Modell
    pub kinds: BTreeMap<String, Arc<Shards>>,
    shells: BTreeMap<String, Arc<Shells>>,
    /// Nach Nummer des Dings
    pub list: BTreeMap<u32, Wreck>,
    /// Schäden an Dingen, die noch ganz sind: Bindung → Anteil
    pub(crate) dents: BTreeMap<u32, Vec<f32>>,
}
/// Ein zerbrochenes Ding
#[derive(Clone)]
pub struct Wreck {
    pub shards: Arc<Shards>,
    pub model: String,
    pub scale: Vec3,
    chips: Vec<Chip>,
    /// Verbleibende Bindungen, Schaden von 0 bis 1
    bonds: Vec<Bind>,
    clumps: Vec<Lump>,
    kind: u16,
    /// So viele Bilder wird die Last noch nachgerechnet
    busy: u32,
    /// So viele Sekunden rutschen die Stücke noch aneinander ab
    slick: f32,
    /// Druck je Stück aus der letzten Rechnung
    lift: Vec<f32>,
    /// Wann es zuletzt unter Last geknackt hat
    creaked: f64,
    /// Nur Bauwerke: ihre Statik und was sich gerade von ihnen löst
    truss: truss::Truss,
    fall: collapse::Fall,
}
#[derive(Clone, Debug)]
struct Chip {
    body: ColliderHandle,
    /// Nummer in `clumps`, `NONE` = verschwunden
    lump: u32,
    mass: f32,
    /// Steht im Boden oder an der Wand
    anchor: bool,
}
const NONE: u32 = u32::MAX;
/// So tief sinkt ein Stück ein, während es verschwindet, Anteil an seinem Halbmesser
const SINK: f32 = 0.8;
#[derive(Clone, Copy, Debug)]
struct Bind {
    /// Nummer in `shards.bonds`
    of: u32,
    hurt: f32,
}
#[derive(Clone, Debug)]
struct Lump {
    body: RigidBodyHandle,
    fixed: bool,
    at: (Vec3, Quat),
    prev: (Vec3, Quat),
    count: u32,
    /// Sekunden in Ruhe
    calm: f32,
    /// 0 = da, 1 = verschwunden
    fade: f32,
    /// Seit wann es lose ist, zum Aufräumen nach Alter
    born: f64,
    /// Diese Zeit nach dem Stillstand verschwindet es
    wait: f32,
    dead: bool,
    /// Liegt so still, dass Wege es kennen
    laid: bool,
}

/// Wie Schläge in einem Ding ankommen
struct Grip {
    /// So weit reicht ein Schlag, m, und wie sehr er mit dem Stoß wächst
    reach: f32,
    /// Kleinere Flächen halten so viel wie diese, m²: Ein Zipfel, der zwei Stücke gerade noch berührt, bräche sonst
    /// beim Hinstellen
    least: f32,
}
fn grip(s: &Shards) -> Grip {
    let reach = [0.24, 0.3, 0.7, 1.1, 0.2][s.kind as usize];
    let mean = s.bonds.iter().map(|b| b.area).sum::<f32>() / s.bonds.len().max(1) as f32;
    Grip { reach, least: mean * 0.4 }
}
/// Ns je m² Fläche, die ein Schlag braucht, und was Zug und Scherung unter Last aushalten, Pa. Druck hält zwölfmal so
/// viel
fn firm(g: &Grade) -> (f32, f32) {
    let (tough, pull) = match g.kind {
        Stuff::Stone => (2600.0, 26e3),
        Stuff::Wood => (7500.0, 260e3),
        Stuff::Clay => (1300.0, 90e3),
        Stuff::Glass => (500.0, 70e3),
        Stuff::Metal => (45000.0, 4e6),
    };
    (tough * g.strength, pull * g.strength)
}
/// Zwei Stoffe halten so gut aneinander wie der schwächere
fn weaker(s: &Shards, b: &Bond) -> Grade {
    let (x, y) = (s.grade(b.a as usize), s.grade(b.b as usize));
    if firm(&y).0 < firm(&x).0 { y } else { x }
}
/// Festigkeit einer Bindung gegen Schläge und gegen Last, siehe `firm`
fn holds(s: &Shards, b: &Bond) -> (f32, f32) {
    let ((tough, pull), k) = (firm(&weaker(s, b)), fibre(b));
    (tough * k, pull * k)
}
/// Holz reißt zwischen den Fasern leicht und quer zu ihnen kaum: Vielfaches der Festigkeit an dieser Bindung
fn fibre(b: &Bond) -> f32 {
    let across = b.dir.dot(b.grain);
    if b.grain == Vec3::ZERO { 1.0 } else { 0.45 + 1.55 * across * across }
}
/// Stoffname für Klang und Staub, wenn das Ding selbst keinen nennt
fn stuff_name(k: Stuff) -> &'static str {
    ["stone", "wood", "clay", "glass", "metal"][k as usize]
}

impl Wreck {
    /// Anteil der Stücke, die noch fest stehen
    pub fn standing(&self) -> f32 {
        let n = self.chips.iter().filter(|c| self.lump(c).is_some_and(|l| l.fixed)).count();
        n as f32 / self.chips.len().max(1) as f32
    }
    fn lump(&self, c: &Chip) -> Option<&Lump> {
        self.clumps.get(c.lump as usize)
    }
    /// Stücke, die es noch gibt
    pub fn left(&self) -> usize {
        self.chips.iter().filter(|c| c.lump != NONE).count()
    }
    /// Ort eines Stücks in der Welt
    fn spot(&self, k: usize) -> Vec3 {
        let s = &self.shards.pieces[k];
        self.lump(&self.chips[k]).map_or(Vec3::ZERO, |l| l.at.0 + l.at.1 * (s.mid * self.scale))
    }
    fn bond_at(&self, b: &Bind) -> Vec3 {
        let b = &self.shards.bonds[b.of as usize];
        let l = self.lump(&self.chips[b.a as usize]);
        l.map_or(Vec3::ZERO, |l| l.at.0 + l.at.1 * (b.at * self.scale))
    }
    /// Diese Bindung, falls sie reißt oder aufgeht
    fn tear(&self, b: &Bind) -> Tear {
        let of = &self.shards.bonds[b.of as usize];
        Tear { at: self.bond_at(b), area: self.area(b.of), kind: weaker(&self.shards, of).kind }
    }
    /// Drehung des Klumpens, in dem eine Bindung steckt
    fn turn(&self, b: &Bind) -> Quat {
        let b = &self.shards.bonds[b.of as usize];
        self.lump(&self.chips[b.a as usize]).map_or(Quat::IDENTITY, |l| l.at.1)
    }
    /// Fläche einer Bindung in der Größe des Dings
    fn area(&self, of: u32) -> f32 {
        self.shards.bonds[of as usize].area * (self.scale.x * self.scale.y * self.scale.z).powf(2.0 / 3.0)
    }
    /// Ein Punkt in den Achsen des ganzen Dings, mitgenommen vom nächsten Stück. `None`: das Stück ist fort
    pub fn carry(&self, p: Vec3) -> Option<Vec3> {
        let far = |k: &usize| (self.shards.pieces[*k].mid * self.scale).distance_squared(p);
        let k = (0..self.chips.len()).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        self.lump(&self.chips[k]).map(|l| l.at.0 + l.at.1 * p)
    }
    /// Orte aller Stücke, die es noch gibt
    pub fn places(&self) -> Vec<Vec3> {
        (0..self.chips.len()).filter(|k| self.chips[*k].lump != NONE).map(|k| self.spot(k)).collect()
    }
    /// Das nächste Stück zu einem Punkt, für Treffer ohne genaue Angabe
    pub fn nearest(&self, p: Vec3) -> Option<Vec3> {
        let all = (0..self.chips.len()).filter(|k| self.chips[*k].lump != NONE).map(|k| self.spot(k));
        all.min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
    }
    /// Alle Stücke fürs Bild. `like` gibt Farbe, Schnee und Tausch der Materialien vor.
    pub fn show(&self, mesh: &HashMap<String, u32>, like: &Instance, out: &mut Vec<Instance>) {
        let mut names = ShardNames::new(&self.model);
        let gapes = gape::gapes(&self.shards, self.bonds.iter().map(|b| (b.of, b.hurt)));
        for (k, c) in self.chips.iter().enumerate() {
            let Some(l) = self.lump(c).filter(|l| !l.dead) else { continue };
            let Some(&m) = mesh.get(names.of(k)) else { continue };
            let mid = self.shards.pieces[k].mid * self.scale;
            let gape = gapes.get(k).map(|g| g.at());
            // Wer verschwindet, sinkt dabei ein
            let sunk = Vec3::Y * (l.fade * l.fade * self.shards.pieces[k].radius * self.scale.y * SINK);
            let at = |(p, q): (Vec3, Quat)| {
                let p = p - sunk;
                let at = Mat4::from_scale_rotation_translation(self.scale, q, p + q * mid);
                gape.map_or(at, |g| at * g)
            };
            let mut i = Instance { mesh: m, xform: at(l.at), prev: at(l.prev), ..like.clone() };
            i.dissolve = like.dissolve.max(l.fade);
            if !l.fixed {
                // Jedes lose Stück ein wenig anders, wie echte Brocken. Was noch steht, behält seine Farbe
                i.variation = (like.variation + (k as f32 * 0.618).fract()).fract();
            }
            i.decals = gape::stuck(&like.decals, &self.shards.pieces[k]);
            i.rt = like.rt && self.shards.pieces[k].radius * self.scale.max_element() > 0.06;
            out.push(i);
        }
    }
}
