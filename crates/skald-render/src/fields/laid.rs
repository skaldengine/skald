//! Wo in der Tabelle der Dinge die nahen Kopien jeder Kamera liegen. Bei geteiltem Bildschirm hat jede ihren eigenen
//! Platz: Lägen alle auf demselben, müssten sie in jedem Bild von neuem auf die Karte.

/// Ein Platz wächst in solchen Schritten
const STEP: u32 = 4096;
/// Nach so vielen Bildern ohne diese Kamera wird ihr Platz frei
pub(super) const GONE: u64 = 120;

struct Spot {
    who: u64,
    at: u32,
    room: u32,
    /// Bild, in dem die Kamera zuletzt dran war
    seen: u64,
    /// Ihre Kopien stehen schon dort
    there: bool,
}
#[derive(Default)]
pub struct Laid {
    /// Davor liegen die Dinge
    first: u32,
    all: Vec<Spot>,
}
impl Laid {
    /// Beginn des Platzes für `rows` Zeilen der Kamera `who` im Bild `n`
    pub fn take(&mut self, first: u32, who: u64, rows: u32, n: u64) -> u32 {
        if self.first != first {
            self.all.clear();
            self.first = first;
        }
        self.all.retain(|s| s.seen + GONE > n);
        let end = self.end();
        if let Some(k) = self.all.iter().position(|s| s.who == who) {
            let s = &mut self.all[k];
            // Dahinter liegt niemand: Er wächst, wo er ist
            if rows <= s.room || s.at + s.room == end {
                (s.room, s.seen) = (s.room.max(rows.next_multiple_of(STEP)), n);
                return s.at;
            }
            self.all.remove(k);
        }
        if rows == 0 {
            return first;
        }
        // Das meiste steht leer: Alle rücken zusammen, sobald sie an der Reihe sind
        if self.end() - first > 2 * self.all.iter().map(|s| s.room).sum::<u32>() + STEP {
            self.all.clear();
        }
        let at = self.end();
        self.all.push(Spot { who, at, room: rows.next_multiple_of(STEP), seen: n, there: false });
        at
    }
    /// Müssen alle Kopien dieser Kamera hinauf? Danach stehen sie dort
    pub fn fill(&mut self, who: u64) -> bool {
        self.all.iter_mut().find(|s| s.who == who).is_some_and(|s| !std::mem::replace(&mut s.there, true))
    }
    /// Die Tabelle ist neu und leer
    pub fn forget(&mut self) {
        self.all.iter_mut().for_each(|s| s.there = false);
    }
    /// Hinter allen Plätzen
    pub fn end(&self) -> u32 {
        self.all.iter().map(|s| s.at + s.room).max().unwrap_or(self.first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_cameras_do_not_push_each_other_out() {
        let mut l = Laid::default();
        for n in 1..4 {
            for who in 1..5 {
                let at = l.take(2048, who, 5000, n);
                assert_eq!(at, 2048 + (who as u32 - 1) * 8192);
                assert_eq!(l.fill(who), n == 1, "only the first picture brings everything");
            }
        }
        l.forget();
        assert!(l.fill(2) && !l.fill(2));
        assert_eq!(l.end(), 2048 + 4 * 8192);
    }
    #[test]
    fn the_last_one_grows_in_place_and_others_move() {
        let mut l = Laid::default();
        assert_eq!((l.take(0, 1, 100, 1), l.fill(1)), (0, true));
        assert_eq!((l.take(0, 1, 9000, 2), l.fill(1), l.end()), (0, false, 12288));
        assert_eq!(l.take(0, 2, 10, 2), 12288);
        // Davor wäre jetzt das meiste leer, also fängt sie vorn an
        assert_eq!((l.take(0, 1, 13000, 3), l.fill(1)), (0, true));
        assert_eq!((l.take(0, 2, 10, 3), l.fill(2)), (16384, true));
        // Die Dinge davor brauchen mehr Platz: Alles rückt nach hinten
        assert_eq!((l.take(2048, 1, 10, 4), l.fill(1), l.end()), (2048, true, 6144));
    }
    #[test]
    fn a_camera_that_is_gone_leaves_its_place() {
        let mut l = Laid::default();
        assert_eq!([1, 2].map(|who| l.take(0, who, 10, 1)), [0, 4096]);
        assert_eq!((l.take(0, 1, 10, 1 + GONE), l.end()), (0, 4096));
        assert_eq!((Laid::default().take(7, 0, 0, 1), Laid::default().fill(0)), (7, false));
    }
}
