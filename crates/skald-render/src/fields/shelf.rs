//! Plätze für Zeilen, die auf der Karte liegen bleiben: Wer kommt, bekommt einen freien Platz, und niemand muss rücken.

/// So groß ist der kleinste Platz
const LEAST: u32 = 16;
/// Unter dieser Länge lohnt sich kein Aufräumen
const SMALL: u32 = 8192;

/// Beginn und Größe in Zeilen
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Seat {
    pub at: u32,
    pub room: u32,
}
#[derive(Default)]
pub struct Shelf {
    /// Freie Plätze nach Zweierpotenzen
    free: [Vec<u32>; 32],
    end: u32,
    used: u32,
}
impl Shelf {
    /// Ein Platz für so viele Zeilen. Für keine braucht es keinen
    pub fn take(&mut self, rows: usize) -> Option<Seat> {
        if rows == 0 {
            return None;
        }
        let room = (rows as u32).next_power_of_two().max(LEAST);
        let at = self.free[room.trailing_zeros() as usize].pop().unwrap_or_else(|| {
            self.end += room;
            self.end - room
        });
        self.used += room;
        Some(Seat { at, room })
    }
    pub fn give(&mut self, seat: Option<Seat>) {
        if let Some(s) = seat {
            self.free[s.room.trailing_zeros() as usize].push(s.at);
            self.used -= s.room;
        }
    }
    /// Hinter dem letzten Platz
    pub fn end(&self) -> u32 {
        self.end
    }
    /// Das meiste steht leer
    pub fn is_loose(&self) -> bool {
        self.end > SMALL && self.used < self.end / 3
    }
}
impl Seat {
    /// Passt das gut hierher?
    pub fn fits(self, rows: usize) -> bool {
        rows as u32 <= self.room && (rows as u32 * 4 > self.room || self.room == LEAST) && rows > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_free_seat_is_taken_again() {
        let mut s = Shelf::default();
        let (a, b) = (s.take(20), s.take(3));
        assert_eq!((a, b), (Some(Seat { at: 0, room: 32 }), Some(Seat { at: 32, room: 16 })));
        s.give(a);
        assert_eq!((s.take(40), s.take(17), s.take(0)), (Some(Seat { at: 48, room: 64 }), a, None));
        assert_eq!(s.end(), 112);
    }
    #[test]
    fn an_empty_shelf_wants_to_be_tidied() {
        let mut s = Shelf::default();
        let all: Vec<_> = (0..200).map(|_| s.take(64)).collect();
        assert!(!s.is_loose());
        all[..150].iter().for_each(|x| s.give(*x));
        assert!(s.is_loose());
    }
    #[test]
    fn a_seat_fits_until_it_is_far_too_large() {
        let s = Seat { at: 0, room: 64 };
        assert_eq!([64, 17, 16, 65, 0].map(|n| s.fits(n)), [true, true, false, false, false]);
        assert!(Seat { at: 0, room: 16 }.fits(1));
    }
}
