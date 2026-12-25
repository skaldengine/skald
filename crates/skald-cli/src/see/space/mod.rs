//! Alle Dinge der Welt mit ihrer sichtbaren Oberfläche, auf der CPU. Fragen wie „liegt etwas darunter?“ und „steckt es
//! in etwas?“ beantwortet so das Bild selbst und nicht der Festkörper, der oft gröber ist oder fehlt.
mod bvh;
mod shape;

pub use shape::Shape;

use anyhow::Result;
use bvh::{Bvh, enter};
use glam::{Mat4, Vec3};
use rayon::prelude::*;
use skald_core::{
    assets::{Assets, Height},
    world::{Entity, World},
};
use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

/// Oberflächen, die schon geladen sind. Bleiben, bis sich das Modell ändert.
#[derive(Default)]
pub struct Shelf {
    shapes: HashMap<String, (f32, Arc<Shape>)>,
    /// Kantenlängen der Textursätze in Punkten
    edges: HashMap<String, u32>,
}
impl Shelf {
    pub fn edge(&mut self, a: &Assets, set: &str) -> u32 {
        *self.edges.entry(set.into()).or_insert_with(|| a.set(set).map_or(1024, |t| t[0].size[0]))
    }
    fn fill(&mut self, a: &Assets, names: BTreeSet<String>) -> Result<()> {
        // Ein neu aufbereitetes Modell hat praktisch immer einen anderen Umkreis oder eine andere Dreieckszahl
        let key = |n: &String| a.models.get(n).map_or(0.0, |m| m.radius + m.source_tris as f32);
        let new: Vec<_> = names.into_iter().filter(|n| self.shapes.get(n).is_none_or(|s| s.0 != key(n))).collect();
        let made: Vec<_> = new
            .into_par_iter()
            .map(|n| Ok((key(&n), Arc::new(Shape::new(&a.mesh(&n)?)?), n)))
            .collect::<Result<_>>()?;
        self.shapes.extend(made.into_iter().map(|(k, s, n)| (n, (k, s))));
        Ok(())
    }
}

/// Ein Ding mit seiner Oberfläche
pub struct Body {
    pub id: u32,
    pub shape: Arc<Shape>,
    pub m: Mat4,
    inv: Mat4,
    pub lo: Vec3,
    pub hi: Vec3,
    /// Größte Streckung
    pub scale: f32,
    /// Pflanzen: bewegen sich im Wind, man geht hindurch, ihre Flächen sind dünn und offen
    pub soft: bool,
}
pub struct Space {
    pub bodies: Vec<Body>,
    bvh: Bvh,
    height: Option<Arc<Height>>,
}
pub struct Hit {
    /// Platz in `bodies`, `None` = Höhenkarte
    pub body: Option<usize>,
    pub tri: u32,
    pub dist: f32,
}

impl Space {
    /// Figuren fehlen, ihre Oberfläche verformt sich. Von anderem zählt, was im Umkreis `far` um `mid` liegt.
    pub fn new(a: &Assets, w: &World, shelf: &mut Shelf, mid: Vec3, far: f32) -> Result<Self> {
        let wanted = |e: &&Entity| {
            let r = a.models.get(&e.model).map_or(0.0, |m| m.radius + m.center.length()) * e.scale.abs().max_element();
            e.char.is_none() && e.visible && !e.model.is_empty() && e.pos.distance(mid) - r < far
        };
        let all: Vec<&Entity> = w.entities.iter().filter(wanted).collect();
        shelf.fill(a, all.iter().map(|e| e.model.clone()).collect())?;
        let body = |e: &&Entity| {
            let b = Body::new(e.id, shelf.shapes[&e.model].1.clone(), e.xform());
            Body { soft: b.soft || e.wind, ..b }
        };
        let bodies = all.iter().map(body).collect();
        Ok(Self::of(bodies, w.height.clone()))
    }
    /// Eine Welt ohne Modelle: 2D
    pub fn empty() -> Self {
        Self::of(vec![], None)
    }
    fn of(bodies: Vec<Body>, height: Option<Arc<Height>>) -> Self {
        let boxes: Vec<_> = bodies.iter().map(|b: &Body| (b.lo, b.hi)).collect();
        Self { bvh: Bvh::new(&boxes), bodies, height }
    }
    pub fn body(&self, id: u32) -> Option<usize> {
        // Kennungen steigen wie in der Welt
        self.bodies.binary_search_by_key(&id, |b| b.id).ok()
    }
    /// Erste Fläche auf dem Weg. `d` hat die Länge 1, `skip` wird durchdrungen.
    pub fn ray(&self, o: Vec3, d: Vec3, max: f32, skip: impl Fn(&Body) -> bool) -> Option<Hit> {
        let (best, found) = (Cell::new(max), Cell::new(None));
        let back = d.recip();
        self.bvh.visit(
            |lo, hi| enter(o, back, best.get(), lo, hi),
            |i| {
                let b = &self.bodies[i as usize];
                if enter(o, back, best.get(), b.lo, b.hi).is_some()
                    && !skip(b)
                    && let Some((t, tri)) = b.ray(o, d, best.get())
                {
                    best.set(t);
                    found.set(Some((i as usize, tri)));
                }
            },
        );
        found.get().map(|(body, tri)| Hit { body: Some(body), tri, dist: best.get() })
    }
    /// Abstand von `p` nach unten bis zur ersten Fläche oder dem Gelände. Negativ: `p` liegt unter dem Gelände
    pub fn drop(&self, p: Vec3, max: f32, skip: impl Fn(&Body) -> bool) -> Option<f32> {
        let soil = self.height.as_ref().map(|h| p.y - h.at(p.x, p.z)).filter(|d| *d < max);
        let solid = self.ray(p, Vec3::NEG_Y, max, skip).map(|h| h.dist);
        match (soil, solid) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }
    /// Dinge, deren Quader diesen berührt
    pub fn near(&self, lo: Vec3, hi: Vec3) -> Vec<usize> {
        let touches = |a: Vec3, b: Vec3| a.cmple(hi).all() && b.cmpge(lo).all();
        let mut out = vec![];
        self.bvh.visit(
            |a, b| touches(a, b).then_some(0.0),
            |i| {
                let b = &self.bodies[i as usize];
                if touches(b.lo, b.hi) {
                    out.push(i as usize);
                }
            },
        );
        out.sort_unstable();
        out
    }
    pub fn soil(&self, p: Vec3) -> Option<f32> {
        self.height.as_ref().map(|h| h.at(p.x, p.z))
    }
}
impl Body {
    pub fn new(id: u32, shape: Arc<Shape>, m: Mat4) -> Self {
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for i in 0..8 {
            let pick = |k: usize| if i >> k & 1 == 0 { shape.min[k] } else { shape.max[k] };
            let p = m.transform_point3(Vec3::new(pick(0), pick(1), pick(2)));
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        let scale = [m.x_axis, m.y_axis, m.z_axis].map(|a| a.truncate().length()).into_iter().fold(0.0, f32::max);
        Self { id, soft: shape.cards, shape, m, inv: m.inverse(), lo, hi, scale }
    }
    pub fn size(&self) -> Vec3 {
        self.hi - self.lo
    }
    /// Gelände, Berge, ganze Höhlen: Sie sind die Umgebung und kein Ding darin
    pub fn land(&self) -> bool {
        self.size().max_element() > 40.0
    }
    pub fn ray(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, u32)> {
        // Ungekürzte Richtung: So bleibt die Strecke im Modell dieselbe wie in der Welt
        self.shape.ray(self.inv.transform_point3(o), self.inv.transform_vector3(d), max)
    }
    /// Liegt `p` innen? Drei Strahlen stimmen ab, falls die Oberfläche kleine Löcher hat.
    pub fn holds(&self, p: Vec3) -> bool {
        const WAYS: [Vec3; 3] =
            [Vec3::new(0.31, 0.92, 0.17), Vec3::new(-0.77, 0.21, 0.58), Vec3::new(0.12, -0.66, -0.74)];
        let q = self.inv.transform_point3(p);
        q.cmpge(self.shape.min).all()
            && q.cmple(self.shape.max).all()
            && WAYS.iter().filter(|d| self.shape.crossings(q, **d) % 2 == 1).count() >= 2
    }
    /// Abstand zur Oberfläche in Metern, bei ungleicher Streckung etwas zu groß
    pub fn distance(&self, p: Vec3, max: f32) -> Option<f32> {
        self.shape.distance(self.inv.transform_point3(p), max / self.scale).map(|d| d * self.scale)
    }
    /// Ecken eines Dreiecks in der Welt
    pub fn tri(&self, i: u32) -> [Vec3; 3] {
        self.shape.tris[i as usize].map(|p| self.m.transform_point3(p))
    }
    /// Bis zu `n` Stellen, gleichmäßig über die Dreiecke verteilt: Mitte und Normale
    pub fn samples(&self, n: usize) -> Vec<(Vec3, Vec3)> {
        let step = (self.shape.tris.len() / n.max(1)).max(1);
        (0..self.shape.tris.len())
            .step_by(step)
            .map(|i| {
                let [a, b, c] = self.tri(i as u32);
                ((a + b + c) / 3.0, (b - a).cross(c - a).normalize_or(Vec3::Y))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::see::find::{Ground, stand::floats};
    use glam::{Quat, Vec3};
    use skald_core::scene::{ColliderDesc, EntityDesc, SceneDesc};
    fn at(id: u32, p: Vec3, s: f32) -> Body {
        let m = Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(0.4), p);
        Body::new(id, Arc::new(shape::tests::cube(0.5)), m)
    }
    #[test]
    fn finds_what_is_below_and_inside() {
        let s = Space::of(vec![at(3, Vec3::ZERO, 2.0), at(5, Vec3::new(0.0, 4.0, 0.0), 1.0)], None);
        // Vom unteren Rand des oberen Würfels bis zum Deckel des unteren
        let p = Vec3::new(0.0, 3.5, 0.0);
        assert!((s.drop(p, 9.0, |b| b.id == 5).unwrap() - 2.5).abs() < 1e-4);
        assert!(s.bodies[0].holds(Vec3::new(0.2, 0.1, 0.3)) && !s.bodies[0].holds(p));
        assert!((s.bodies[1].distance(Vec3::new(0.0, 5.0, 0.0), 2.0).unwrap() - 0.5).abs() < 1e-4);
        assert_eq!(s.near(Vec3::new(-0.1, 0.8, -0.1), Vec3::new(0.1, 3.0, 0.1)), [0]);
        assert_eq!(s.body(5), Some(1));
    }
    #[test]
    fn what_floats_in_a_folder_is_reported_and_what_is_carried_is_not() {
        let dir = std::env::temp_dir().join(format!("skald-floats-{}", std::process::id()));
        let font = r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#;
        let game = "title = \"t\"\nstart = \"s\"\n";
        for (f, t) in [("games/t/game.toml", game), ("games/t/materials.toml", ""), ("cache/cooked/font.json", font)] {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), t).unwrap();
        }
        let a = Assets::open(&skald_core::files::Workspace::flat(dir.clone()), "t").unwrap();
        let mut w = World::new(&a, "s", SceneDesc::default(), 7).unwrap();
        let mut spawn = |name: &str, mass: f32| {
            let collider = Some(ColliderDesc { shape: "box".into(), size: vec![0.5; 3], ..Default::default() });
            let pos = Vec3::Y * 4.0;
            w.spawn(&EntityDesc { name: name.into(), pos, mass, collider, ..Default::default() }).unwrap()
        };
        let (lamp, folder, cart) = (spawn("lamp", 0.0), spawn("folder", 0.0), spawn("cart", 5.0));
        let space = Space::of(vec![at(lamp, Vec3::Y * 4.0, 1.0)], None);
        let mut found = |up: u32| -> Vec<(&'static str, u32)> {
            w.hang_in_place(lamp, Some(up)).unwrap();
            let g = Ground { w: &w, space: &space, moving: &BTreeSet::new() };
            floats(&g).iter().map(|f| (f.kind, f.thing)).collect()
        };
        assert_eq!(found(folder), [("floats", lamp)]);
        assert!(found(cart).is_empty());
        std::fs::remove_dir_all(dir).ok();
    }
}
