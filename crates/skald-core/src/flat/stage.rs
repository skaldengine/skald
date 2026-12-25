//! Karten einer 2D-Szene und alles Feste: Kacheln laden, Umrisse bilden und beides erneuern, wenn ein Skript an der
//! Karte ändert.
use super::{Plane, shelf::Laid};
use crate::{tally, world::World};
use anyhow::{Context, Result};
use glam::Vec2;
use skald_scene::{
    EntityDesc, PrefabDesc, SceneDesc,
    flat2d::{
        solid::{Solid, Solids},
        tiles::{Edge, MapDesc, TileMap, edges, is_drawn, open, solids, triangles},
    },
};
use std::sync::Arc;

/// Eine Karte an ihrem Platz
#[derive(Clone)]
pub struct Placed {
    pub map: TileMap,
    /// Wie sie in der Datei steht, für den Spielstand. Kostet nichts, bis ein Skript eine Kachel ändert
    pub first: TileMap,
    pub laid: Arc<Laid>,
    pub layer: usize,
    pub order: f32,
    pub tint: [f32; 3],
}
/// Alles Feste aus den Karten. Kopien teilen sich, was groß ist
#[derive(Clone, Default)]
pub struct Stage {
    pub maps: Vec<Placed>,
    pub solids: Solids,
    pub edges: Arc<Vec<Edge>>,
    pub mass: Arc<Vec<Vec2>>,
    /// Summe der Stände aller Karten, für die das hier gilt
    built: Option<u32>,
    firm: Vec<Option<Firm>>,
}
#[derive(Clone)]
struct Firm {
    version: u32,
    solids: Arc<Vec<Solid>>,
    edges: Arc<Vec<Edge>>,
    mass: Arc<Vec<Vec2>>,
}
impl Firm {
    fn of(m: &TileMap) -> Self {
        tally::add("tile map made solid", 1);
        let dark = m.shades(24);
        Self {
            version: m.version,
            solids: Arc::new(solids(m)),
            edges: Arc::new(edges(&dark)),
            mass: Arc::new(triangles(&dark)),
        }
    }
}
/// Was in einer Karte steht: Name eines Prefabs, Stelle, eigener Name
pub(crate) type Guest = (String, Vec2, String);

impl Stage {
    /// Karten kamen oder gingen: Beim nächsten Mal alles Feste neu bilden
    pub(crate) fn forget(&mut self) {
        self.built = None;
        self.firm.clear();
    }
}
impl Plane {
    /// Eine Karte laden und dazustellen. Zurück kommt, was in ihr stehen soll
    pub(crate) fn lay(&mut self, d: &MapDesc) -> Result<Vec<Guest>> {
        let texels = self.desc.canvas.texels;
        let tint = d.tint.unwrap_or([1.0; 3]);
        if is_drawn(&d.file) {
            let t = open(d, texels, &|n: &str| self.shelf.read(n))?;
            let mut sets: Vec<Arc<Laid>> = vec![];
            for l in t.layers {
                // Was nur fest ist, gehört zur Spielebene
                let name = if d.layer.is_empty() || l.map.hidden { &l.layer } else { &d.layer };
                let layer = self.desc.layer(name)?;
                // Ebenen mit demselben Satz teilen sich seine Bilder
                let known = sets.iter().find(|s| Arc::ptr_eq(&s.set, &l.map.set)).cloned();
                let laid = known.unwrap_or_else(|| self.shelf.wrap(l.map.set.clone()));
                sets.push(laid.clone());
                self.stage.maps.push(Placed { first: l.map.clone(), map: l.map, laid, layer, order: d.order, tint });
            }
            return Ok(t.things.into_iter().map(|t| (t.class, t.pos, t.name)).collect());
        }
        let laid = self.shelf.tiles(&d.tiles)?;
        let layer = self.desc.layer(&d.layer)?;
        let mut d = d.clone();
        if !d.file.is_empty() {
            d.rows = String::from_utf8(self.shelf.read(&d.file)?).with_context(|| format!("{} is not text", d.file))?;
        }
        let (map, spots) = TileMap::parse(&d, laid.set.clone(), texels)?;
        self.stage.maps.push(Placed { first: map.clone(), map, laid, layer, order: d.order, tint });
        Ok(spots.into_iter().map(|(c, p)| (d.things[&c.to_string()].clone(), p, String::new())).collect())
    }
    /// Zieht diese Ebene mit der Kamera mit? Nur dort ist etwas fest
    fn is_ground(&self, layer: usize) -> bool {
        self.desc.layers[layer].parallax.both() == [1.0; 2]
    }
    /// Festes neu bilden, wenn sich eine Karte geändert hat
    pub(crate) fn renew(&mut self) {
        let now = self.stage.maps.iter().fold(self.stage.maps.len() as u32, |n, m| n.wrapping_add(m.map.version));
        if self.stage.built == Some(now) {
            return;
        }
        self.stage.built = Some(now);
        self.stage.solids.clear();
        self.stage.firm.resize_with(self.stage.maps.len(), || None);
        let (mut lines, mut mass) = (vec![], vec![]);
        for i in 0..self.stage.maps.len() {
            if !self.is_ground(self.stage.maps[i].layer) {
                continue;
            }
            let Stage { maps, solids, firm, .. } = &mut self.stage;
            let (m, old) = (&maps[i].map, &mut firm[i]);
            if old.as_ref().is_none_or(|f| f.version != m.version) {
                *old = None;
            }
            let f = old.get_or_insert_with(|| Firm::of(m));
            (lines.extend_from_slice(&f.edges), mass.extend_from_slice(&f.mass));
            f.solids.iter().for_each(|s| solids.add(*s));
        }
        (self.stage.edges, self.stage.mass) = (Arc::new(lines), Arc::new(mass));
        self.space.set_ground(self.stage.solids.still());
    }
    /// Karten auf der Spielebene, die oberste zuerst
    pub fn grounds(&self) -> impl Iterator<Item = &Placed> {
        self.stage.maps.iter().rev().filter(|m| self.is_ground(m.layer))
    }
}
impl World {
    /// Karten und Gelenke der Szene aufbauen, und was in den Karten steht
    pub(crate) fn lay_maps(&mut self, born: impl FnMut(u32, &EntityDesc)) -> Result<()> {
        let Some(p) = &mut self.flat else { return Ok(()) };
        let mut guests = vec![];
        for (i, m) in p.desc.maps.clone().iter().enumerate() {
            let at = || format!("scene {}, [[map]] no. {} '{}'", self.scene_name, i + 1, m.name);
            guests.extend(p.lay(m).with_context(at)?);
        }
        p.renew();
        self.host(guests, born)?;
        let joints = self.flat.as_ref().map(|p| p.desc.joints.clone()).unwrap_or_default();
        joints.iter().try_for_each(|j| self.join2(j))
    }
    /// Was in Karten steht, an seinen Platz
    pub(crate) fn host(&mut self, guests: Vec<Guest>, mut born: impl FnMut(u32, &EntityDesc)) -> Result<()> {
        for (name, at, own) in guests {
            let put = || format!("'{name}' in a map at {}, {}", at.x, at.y);
            let prefab = self.scene.prefabs.get(&name).cloned();
            let prefab = prefab.with_context(|| format!("prefabs/{name}.toml is missing, {}", put()))?;
            let mut s = SceneDesc::default();
            let (pos, rot) = (at.extend(0.0), [0.0; 3]);
            let d = PrefabDesc { prefab: name.clone(), name: own, pos, rot, scale: 1.0, ground: false };
            s.put(&prefab, &d, None);
            let mut ids = vec![];
            for e in &s.entity {
                let id = self.spawn(e).with_context(put)?;
                (ids.push(Some(id)), born(id, e));
            }
            self.hang_objects(&s.entity, &ids)?;
            for p in &s.place {
                let first = self.entities.len();
                self.place(p).with_context(put)?;
                let all = self.entities.iter().skip(first).zip(&p.rows);
                all.for_each(|(e, r)| born(e.id, &p.single(r)));
            }
            for l in &s.light {
                let light = Some(skald_scene::LightDesc { pos: glam::Vec3::ZERO, ..l.clone() });
                let e = EntityDesc { pos: l.pos, light, ..Default::default() };
                born(self.spawn(&e).with_context(put)?, &e);
            }
        }
        Ok(())
    }
}
