//! Den Stand eines Netzes festhalten und zurückholen, damit ein Spiel ein paar Schritte zurückspulen kann. Danach sind
//! auch alle Nummern wieder dieselben: Wer sich eine gemerkt hat, darf sie behalten.
use crate::{Mesh, Tile, lay::Lay, mesh::Slot};
use std::sync::Arc;

/// Kacheln teilt er sich mit dem Netz, er kostet also nur ein paar Byte je Platz
pub struct Stock {
    tiles: Vec<Option<Arc<Tile>>>,
    lay: Lay,
    version: u32,
    grown: u32,
}
impl Mesh {
    pub fn stock(&self) -> Stock {
        let tiles = self.slots.iter().map(|s| s.tile.clone()).collect();
        Stock { tiles, lay: self.lay.clone(), version: self.version, grown: self.grown }
    }
    /// Nur was seitdem anders wurde, wird neu verbunden
    pub fn put_back(&mut self, k: &Stock) {
        let mut moved = vec![];
        self.slots.resize_with(self.slots.len().max(k.tiles.len()), Slot::default);
        for (s, slot) in self.slots.iter_mut().enumerate() {
            let old = k.tiles.get(s).and_then(Option::as_ref);
            let same = match (&slot.tile, old) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            };
            if !same {
                moved.extend(slot.tile.iter().chain(old).map(|t| t.at));
                *slot = Slot { tile: old.cloned(), ..Default::default() };
            }
        }
        self.slots.truncate(k.tiles.len());
        self.lay = k.lay.clone();
        self.rejoin(self.beside(&moved));
        (self.version, self.grown) = (k.version, k.grown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Body, Filter, Raster, Scratch, Shape, Site, build};
    use glam::Vec3;

    /// Eine Ebene, auf der vielleicht eine Wand quer durch die Kachel steht
    fn tile(x: i32, wall: bool) -> Arc<Tile> {
        let r = Raster::default();
        let (mid, far) = ((x as f32 + 0.5) * r.size(), 60.0);
        let at = |y: f32, z: f32| Vec3::new(mid, y, z);
        let front = [at(0.0, -far), at(0.0, far), at(3.0, far)];
        let back = [at(0.0, -far), at(3.0, far), at(3.0, -far)];
        let turned = |t: [Vec3; 3]| [t[0], t[2], t[1]];
        let shapes = [Shape { tris: vec![front, back, turned(front), turned(back)] }];
        let shapes = if wall { &shapes[..] } else { &[] };
        let land = |_, _| Some((0.0, 1.0));
        let site = Site { shapes, land: &land, hollow: &|_| false, water: &|_, _| None, marks: &[] };
        Arc::new(build(&site, &Body::default(), &r, (x, 0)))
    }
    /// Der Weg von einem Ende zum anderen, wenn es einen gibt, mit allen Nummern
    fn way(m: &Mesh, to: i32) -> Option<String> {
        let at = |x: i32| m.nearest(Vec3::new((x as f32 + 0.2) * m.raster.size(), 0.0, 8.0), 0.8, 0.7);
        let (a, b) = (at(0)?, at(to)?);
        let p = m.path(&mut Scratch::default(), a, b, &Filter::default()).filter(|p| p.whole)?;
        Some(format!("{a:?} {b:?} {:?}", p.legs))
    }
    #[test]
    fn a_mesh_comes_back_with_the_same_numbers() {
        for mut m in [Mesh::new(Raster::default(), (0, 0), (4, 1)), Mesh::loose(Raster::default())] {
            m.set((0..3).map(|x| tile(x, false)).collect());
            let (kept, before) = (m.stock(), (way(&m, 2), m.polys, m.isles, m.version, m.grown));
            assert!(before.0.is_some());
            m.set(vec![tile(1, true), tile(3, false)]);
            assert_eq!((way(&m, 2), m.count()), (None, 4));
            m.lose(&[(0, 0)]);
            for _ in 0..2 {
                m.put_back(&kept);
                assert_eq!((way(&m, 2), m.polys, m.isles, m.version, m.grown), before);
                assert_eq!(m.count(), 3);
                m.set(vec![tile(3, false)]);
                assert!(way(&m, 3).is_some());
            }
        }
    }
}
