//! Was eine Kamera vom Land sieht. Auf der Karte liegt jede Kachel nur einmal, welche davon sie braucht und wie weit
//! deren Übergang ist, weiß jede Kamera für sich.
use super::ahead::Ahead;
use glam::Vec3;
use skald_land::tile::{Key, Known, Pick, Tree};
use std::collections::{HashMap, HashSet};

/// So lange braucht eine neue Kachel von der groben zu ihrer eigenen Gestalt
const GROW: f32 = 0.45;

#[derive(Default)]
pub struct Sight {
    pub draw: Vec<Pick>,
    pub want: Vec<Key>,
    pub ages: Ages,
    pub ahead: Ahead,
}
impl Sight {
    pub fn select(&mut self, tree: &Tree, eye: Vec3, known: &Known) {
        tree.select(eye, known, &mut self.draw, &mut self.want);
    }
}
/// Kacheln dieses und des letzten Bildes, 1 = noch ganz in der Gestalt der gröberen
#[derive(Default)]
pub struct Ages {
    now: HashMap<Key, f32>,
    old: HashMap<Key, f32>,
}
impl Ages {
    /// Einmal je Bild, vor dem ersten [`Self::young`]
    pub fn turn(&mut self) {
        std::mem::swap(&mut self.now, &mut self.old);
        self.now.clear();
    }
    /// Wie weit eine Kachel noch die Gestalt der gröberen hat. Stand an ihrer Stelle bisher diese, beginnt sie dort.
    /// `dt`: Sekunden seit dem letzten Bild, `None` nach einem Schnitt
    pub fn young(&mut self, k: Key, dt: Option<f32>) -> f32 {
        let y = match (dt, self.old.get(&k)) {
            (None, _) => 0.0,
            (Some(dt), Some(y)) => (y - dt / GROW).max(0.0),
            _ => self.old.contains_key(&k.parent()) as u8 as f32,
        };
        self.now.insert(k, y);
        y * y * (3.0 - 2.0 * y)
    }
}
/// Was allen zusammen fehlt: reihum das Wichtigste jeder Kamera, jedes nur einmal
pub fn wishes(all: &[Sight], out: &mut Vec<Key>) {
    out.clear();
    if let [one] = all {
        out.extend_from_slice(&one.want);
        return;
    }
    let most = all.iter().map(|s| s.want.len()).max().unwrap_or(0);
    let mut known = HashSet::new();
    for k in 0..most {
        out.extend(all.iter().filter_map(|s| s.want.get(k)).filter(|k| known.insert(**k)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(level: u8, x: i32) -> Key {
        Key { level, x, z: 0 }
    }
    #[test]
    fn a_tile_grows_out_of_the_one_it_replaces() {
        let mut s = Ages::default();
        s.turn();
        assert_eq!(s.young(key(1, 0), Some(0.1)), 0.0, "nothing stood here before");
        s.turn();
        assert_eq!(s.young(key(0, 1), Some(0.1)), 1.0, "the coarser one did");
        assert_eq!(s.young(key(0, 9), Some(0.1)), 0.0);
        s.turn();
        assert!((s.young(key(0, 1), Some(GROW * 0.5)) - 0.5).abs() < 1e-5);
        s.turn();
        assert_eq!(s.young(key(0, 1), None), 0.0, "after a cut everything has its own shape");
    }
    #[test]
    fn every_camera_gets_its_turn() {
        let see = |x: &[i32]| Sight { want: x.iter().map(|x| key(0, *x)).collect(), ..Default::default() };
        let mut out = vec![];
        wishes(&[see(&[1, 2, 3]), see(&[2, 4])], &mut out);
        assert_eq!(out.iter().map(|k| k.x).collect::<Vec<_>>(), [1, 2, 4, 3]);
        wishes(&[see(&[5, 6])], &mut out);
        assert_eq!(out.len(), 2);
    }
}
