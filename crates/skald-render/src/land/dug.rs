//! Gegrabener Boden: Welche Kacheln und welches Gras nicht mehr stimmen, seit sich im Spiel etwas geändert hat. Bis die
//! neue Kachel da ist, bleibt die alte stehen, sonst klaffte dort für ein paar Bilder ein Loch oder die gröbere.
use super::{hands::Done, stream::LandStream};
use skald_land::{Dug, dig::Area, tile::Key};
use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
};

/// So viele Änderungen weiß man noch, wenn eine Kachel fertig wird. Was älter ist, gilt als überholt
const LOG: usize = 256;

#[derive(Default)]
pub(super) struct Soil {
    dug: Option<Arc<Dug>>,
    /// Wievielte Änderung das ist, und wo die letzten waren
    turn: u64,
    log: VecDeque<(u64, Vec<Area>)>,
    /// Liegen auf der Karte, zeigen aber einen alten Stand
    pub stale: HashSet<Key>,
}
/// Reicht etwas davon in diese Kachel? Ihre Übergänge und Normalen sehen auch, was gerade daneben liegt
fn meets(k: Key, cell: f32, all: &[Area]) -> bool {
    let (lo, rim) = (k.lo(cell), k.cell(cell) * 3.0);
    let hi = lo + k.edge(cell);
    all.iter().any(|(a, b)| (hi + rim).cmpge(*a).all() && (lo - rim).cmple(*b).all())
}
impl Soil {
    /// `None`: alles wie zuletzt
    fn turn(&mut self, dug: Option<&Arc<Dug>>) -> Option<Vec<Area>> {
        let same = match (&self.dug, dug) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if same {
            return None;
        }
        let none = Dug::default();
        let areas = self.dug.as_deref().unwrap_or(&none).changes(dug.map_or(&none, |d| &**d));
        self.dug = dug.cloned();
        self.turn += 1;
        self.log.push_back((self.turn, areas.clone()));
        if self.log.len() > LOG {
            self.log.pop_front();
        }
        Some(areas)
    }
    /// Eine Kachel ist fertig. Hat sich der Boden seit ihrem Beginn wieder geändert, bleibt sie nur bis zur nächsten
    pub fn came(&mut self, d: &Done, cell: f32) {
        let lost = self.log.front().is_some_and(|l| l.0 > d.turn + 1);
        if lost || self.log.iter().rev().take_while(|l| l.0 > d.turn).any(|l| meets(d.key, cell, &l.1)) {
            self.stale.insert(d.key);
        } else {
            self.stale.remove(&d.key);
        }
    }
}
impl LandStream {
    /// Was im Spiel gegraben ist. Darf in jedem Bild kommen, auch wenn sich nichts geändert hat
    pub fn dig(&mut self, dug: Option<&Arc<Dug>>) {
        let Some(areas) = self.soil.turn(dug) else { return };
        let cell = self.tree.cell;
        self.soil.stale.extend(self.have.keys().filter(|k| meets(**k, cell, &areas)));
        self.hands.dig(self.soil.dug.clone(), self.soil.turn);
        self.plants.iter_mut().for_each(|p| p.dig(self.soil.dug.as_ref(), &areas));
        // Nicht erst beim nächsten Blick darauf, was fehlt
        self.hands.wish(&self.first());
    }
    /// Was zuerst zu tun ist: erst, was falsch aussieht, das Feinste vorn, dann, was fehlt
    pub(super) fn first(&self) -> Vec<Key> {
        let mut all: Vec<Key> = self.soil.stale.iter().copied().collect();
        all.sort_unstable_by_key(|k| (k.level, k.x, k.z));
        all.extend(&self.want);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use skald_land::{Dig, dig::Rooms};
    #[test]
    fn only_tiles_near_a_hole_are_out_of_date() {
        let d = Dig::new(Vec2::new(10.0, 10.0), 2.0, 1.0);
        let done = Dug::default().dig(&d, &Rooms::free(&d), &|_| 0.0).unwrap();
        let mut s = Soil::default();
        let new = Arc::new(done.dug);
        let areas = s.turn(Some(&new)).unwrap();
        assert!(s.turn(Some(&new)).is_none(), "nothing new");
        let edge = Key { level: 0, x: 0, z: 0 }.edge(0.5);
        let k = Key { level: 0, x: (10.0 / edge) as i32, z: (10.0 / edge) as i32 };
        assert!(meets(k, 0.5, &areas));
        assert!(!meets(Key { x: k.x + 3, ..k }, 0.5, &areas));
        assert_eq!(s.turn(None).unwrap().len(), areas.len(), "everything goes back");
    }
}
