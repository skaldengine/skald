//! Wo jede Kachel im Netz liegt: in einem festen Rechteck, oder lose, wenn das Netz mit jemandem mitwandert. Dann gibt
//! es nur Plätze für Kacheln, die da sind, und die Welt darf so weit reichen, wie sie will.
use crate::{
    Mesh, Raster,
    mesh::{BITS, Slot},
};
use std::collections::{BTreeMap, VecDeque};

/// Ein frei gewordener Platz bekommt erst nach so vielen Änderungen eine andere Kachel. Bis dahin hat jeder gemerkt,
/// dass sein Weg dort nicht mehr entlangführt
const REST: u32 = 8;

#[derive(Clone)]
pub(crate) enum Lay {
    /// Ecke des Rechtecks aus Kacheln und seine Kanten
    Fixed { corner: (i32, i32), size: (i32, i32) },
    Loose {
        at: BTreeMap<(i32, i32), usize>,
        /// Freie Plätze, und bei welcher Änderung sie frei wurden
        free: VecDeque<(usize, u32)>,
    },
}

impl Mesh {
    /// Ein Netz ohne feste Fläche: Kacheln kommen mit `set` und gehen mit `lose`
    pub fn loose(raster: Raster) -> Self {
        let mut m = Self::new(raster, (0, 0), (0, 0));
        m.lay = Lay::Loose { at: BTreeMap::new(), free: VecDeque::new() };
        m
    }
    /// Das Rechteck: Ecke und Kanten. `None`: Es gibt keines
    pub fn frame(&self) -> Option<((i32, i32), (i32, i32))> {
        match self.lay {
            Lay::Fixed { corner, size } => Some((corner, size)),
            Lay::Loose { .. } => None,
        }
    }
    /// Alle Kacheln, für die es einen Platz gibt
    pub fn tiles(&self) -> Vec<(i32, i32)> {
        match &self.lay {
            Lay::Fixed { .. } => (0..self.slots.len()).map(|s| self.tile_of(s)).collect(),
            Lay::Loose { at, .. } => at.keys().copied().collect(),
        }
    }
    pub fn slot(&self, t: (i32, i32)) -> Option<usize> {
        match &self.lay {
            Lay::Fixed { corner, size } => {
                let (x, z) = (t.0 - corner.0, t.1 - corner.1);
                (x >= 0 && z >= 0 && x < size.0 && z < size.1).then(|| (z * size.0 + x) as usize)
            }
            Lay::Loose { at, .. } => at.get(&t).copied(),
        }
    }
    pub fn tile_of(&self, slot: usize) -> (i32, i32) {
        match &self.lay {
            Lay::Fixed { corner, size } => (corner.0 + slot as i32 % size.0, corner.1 + slot as i32 / size.0),
            Lay::Loose { .. } => self.slots[slot].tile.as_ref().map_or((0, 0), |t| t.at),
        }
    }
    /// Zählt mit jeder Änderung hoch, welcher auch immer
    fn age(&self) -> u32 {
        self.version.wrapping_add(self.grown)
    }
    /// Der Platz dieser Kachel, notfalls ein neuer. `None`: Sie liegt außerhalb des Rechtecks, oder es gibt keinen mehr
    pub(crate) fn seat(&mut self, t: (i32, i32)) -> Option<usize> {
        if let Some(s) = self.slot(t) {
            return Some(s);
        }
        let now = self.age();
        let Lay::Loose { at, free } = &mut self.lay else { return None };
        let rested = free.front().is_some_and(|f| now.wrapping_sub(f.1) > REST);
        let s = if rested { free.pop_front().map_or(0, |f| f.0) } else { self.slots.len() };
        if s >> (32 - BITS) != 0 {
            return None;
        }
        if s == self.slots.len() {
            self.slots.push(Slot::default());
        }
        at.insert(t, s);
        Some(s)
    }
    /// Diese Kacheln gibt es nicht mehr. In einem festen Rechteck bleibt jede
    pub fn lose(&mut self, list: &[(i32, i32)]) {
        let now = self.age();
        let Lay::Loose { at, free } = &mut self.lay else { return };
        let gone: Vec<usize> = list.iter().filter_map(|t| at.remove(t)).collect();
        if gone.is_empty() {
            return;
        }
        for s in gone {
            self.slots[s] = Slot::default();
            free.push_back((s, now));
        }
        self.rejoin(self.beside(list));
        self.grown += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Body, Filter, Scratch, Site, Spot, Tile, build};
    use glam::Vec3;
    use std::sync::Arc;

    /// Eine leere Ebene
    fn plain(t: (i32, i32)) -> Arc<Tile> {
        let land = |_, _| Some((0.0, 1.0));
        let site = Site { shapes: &[], land: &land, hollow: &|_| false, water: &|_, _| None, marks: &[] };
        Arc::new(build(&site, &Body::default(), &Raster::default(), t))
    }
    fn row(x: std::ops::Range<i32>) -> Vec<Arc<Tile>> {
        x.map(|x| plain((x, 0))).collect()
    }
    fn on(m: &Mesh, x: f32) -> Option<Spot> {
        m.nearest(Vec3::new(x, 0.0, 8.0), 0.6, 0.7)
    }
    #[test]
    fn a_mesh_travels_as_far_as_it_likes() {
        let mut m = Mesh::loose(Raster::default());
        let from = 1000;
        m.set(row(from..from + 3));
        let size = m.raster.size();
        let at = |k: i32| (k as f32 + 0.5) * size;
        let (a, b) = (on(&m, at(from)).unwrap(), on(&m, at(from + 2)).unwrap());
        assert!(m.joined(a, b) && m.path(&mut Scratch::default(), a, b, &Filter::default()).unwrap().whole);
        assert_eq!((m.count(), m.tiles().len(), m.frame()), (3, 3, None));
        // Die mittlere geht: Die beiden anderen bleiben, was sie waren, nur ohne Weg dazwischen
        m.lose(&[(from + 1, 0)]);
        assert!(m.valid(a) && m.valid(b) && !m.joined(a, b) && on(&m, at(from + 1)).is_none());
        m.set(row(from + 1..from + 2));
        assert!(m.joined(a, b));
    }
    #[test]
    fn what_comes_and_goes_is_no_change_of_what_stays() {
        let mut m = Mesh::loose(Raster::default());
        m.set(row(0..3));
        let (version, grown) = (m.version, m.grown);
        m.set(row(3..4));
        m.lose(&[(0, 0), (77, 0)]);
        m.lose(&[(77, 0)]);
        assert_eq!((m.version, m.grown), (version, grown + 2));
        m.set(row(2..3));
        assert_eq!((m.version, m.grown), (version + 1, grown + 2));
    }
    #[test]
    fn a_place_rests_before_another_tile_gets_it() {
        let mut m = Mesh::loose(Raster::default());
        m.set(row(0..1));
        let old = on(&m, 8.0).unwrap();
        let n = 40;
        for k in 0..n {
            m.lose(&[(k, 0)]);
            m.set(row(k + 1..k + 2));
            // Wer noch das alte Vieleck nennt, meint nie versehentlich ein anderes
            assert!(k as u32 >= REST / 2 || !m.has(old.poly), "after {k}");
        }
        assert!(m.slots.len() < 10, "{} places for one tile", m.slots.len());
    }
    #[test]
    fn a_fixed_mesh_stays() {
        let mut m = Mesh::new(Raster::default(), (0, 0), (2, 1));
        m.set(row(0..3));
        m.lose(&[(0, 0)]);
        assert_eq!((m.count(), m.grown, m.frame()), (2, 0, Some(((0, 0), (2, 1)))));
    }
}
