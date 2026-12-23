//! Feste Plätze für Lampen: Eine Lampe behält ihren Platz, solange es sie gibt. So bleibt gültig, was sich die Karte
//! im letzten Bild über sie gemerkt hat. Ein freier Platz ruht erst einige Bilder.
use std::collections::HashMap;

const REST: u64 = 3;

#[derive(Default)]
pub(crate) struct Slots {
    at: HashMap<u64, u32>,
    /// Je Platz: wem er gehört und in welchem Bild er zuletzt gebraucht wurde
    all: Vec<(u64, u64)>,
    free: Vec<u32>,
}
impl Slots {
    /// Platz der Lampe `id` im Bild `n`. Doppelte Nummern bekommen eigene Plätze.
    pub fn of(&mut self, mut id: u64, n: u64) -> u32 {
        loop {
            match self.at.get(&id) {
                Some(&s) if self.all[s as usize].1 == n => id = id.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
                Some(&s) => {
                    self.all[s as usize].1 = n;
                    return s;
                }
                None => break,
            }
        }
        let s = self.free.pop().unwrap_or_else(|| {
            self.all.push((0, 0));
            self.all.len() as u32 - 1
        });
        self.all[s as usize] = (id, n);
        self.at.insert(id, s);
        s
    }
    /// Nach dem letzten `of` eines Bildes: Plätze erloschener Lampen freigeben
    pub fn tidy(&mut self, n: u64) {
        let (all, free) = (&self.all, &mut self.free);
        self.at.retain(|_, s| {
            let keep = all[*s as usize].1 + REST > n;
            if !keep {
                free.push(*s);
            }
            keep
        });
        // Immer in derselben Reihenfolge, damit gleiche Läufe gleich aussehen
        free.sort_unstable_by(|a, b| b.cmp(a));
    }
    pub fn len(&self) -> usize {
        self.all.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lamps_keep_their_place() {
        let mut s = Slots::default();
        assert_eq!([s.of(7, 1), s.of(9, 1), s.of(7, 1)], [0, 1, 2]);
        s.tidy(1);
        assert_eq!(s.of(9, 2), 1);
        s.tidy(2);
        // Der Platz ruht, solange das letzte Bild ihn noch nennen könnte
        assert_eq!(s.of(5, 3), 3);
        s.of(9, 3);
        s.tidy(3);
        s.of(9, 4);
        s.tidy(4);
        assert_eq!((s.of(6, 5), s.len()), (0, 4));
    }
}
