//! Ein Strom: Bytes, die in der richtigen Reihenfolge ankommen, in beliebigen Stücken. Darin Nachrichten mit Länge.
use std::collections::{BTreeMap, VecDeque};

/// Größte Nachricht
pub const MOST: usize = 4 << 20;
/// So weit darf der Sender dem Empfänger voraus sein. So viel Speicher kann ein Fremder hier also höchstens belegen
const AHEAD: u64 = 128 << 10;
/// Lücken, die der Empfänger sich merkt
const HOLES: usize = 256;

#[derive(Default)]
pub(super) struct Outlet {
    buf: VecDeque<u8>,
    /// Stelle des ersten Bytes in `buf`: Alles davor ist angekommen
    base: u64,
    /// Bis hierher wurde schon einmal gesendet
    next: u64,
    /// Verlorenes: Anfang → Ende
    again: BTreeMap<u64, u64>,
    /// Angekommenes hinter `base`
    there: BTreeMap<u64, u64>,
}
/// Bereich dazunehmen und mit seinen Nachbarn verschmelzen
fn join(m: &mut BTreeMap<u64, u64>, mut a: u64, mut b: u64) {
    while let Some((x, y)) = m.range(..=b).next_back().map(|(x, y)| (*x, *y)).filter(|(_, y)| *y >= a) {
        m.remove(&x);
        (a, b) = (a.min(x), b.max(y));
    }
    m.insert(a, b);
}
impl Outlet {
    pub fn len(&self) -> usize {
        self.buf.len()
    }
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
    pub fn write(&mut self, data: &[u8]) -> bool {
        if data.len() > MOST || self.buf.len() + data.len() > MOST * 2 {
            return false;
        }
        self.buf.extend((data.len() as u32).to_le_bytes());
        self.buf.extend(data);
        true
    }
    /// Das nächste Stück mit höchstens `room` Bytes, Verlorenes zuerst
    pub fn take(&mut self, room: usize) -> Option<(u64, Vec<u8>)> {
        if room == 0 {
            return None;
        }
        let (a, b) = match self.again.pop_first() {
            Some((a, b)) => {
                // Inzwischen vielleicht doch angekommen
                let a = a.max(self.base);
                if a >= b {
                    return self.take(room);
                }
                let c = b.min(a + room as u64);
                if c < b {
                    self.again.insert(c, b);
                }
                (a, c)
            }
            None => {
                let end = (self.base + self.buf.len() as u64).min(self.base + AHEAD);
                let c = end.min(self.next + room as u64);
                if c <= self.next {
                    return None;
                }
                let a = std::mem::replace(&mut self.next, c);
                (a, c)
            }
        };
        let (i, j) = ((a - self.base) as usize, (b - self.base) as usize);
        Some((a, self.buf.range(i..j).copied().collect()))
    }
    pub fn arrived(&mut self, at: u64, n: usize) {
        let end = at + n as u64;
        if end <= self.base {
            return;
        }
        join(&mut self.there, at.max(self.base), end);
        if let Some((a, b)) = self.there.first_key_value().map(|(a, b)| (*a, *b)).filter(|r| r.0 <= self.base) {
            self.there.remove(&a);
            self.buf.drain(..(b - self.base) as usize);
            self.base = b;
        }
    }
    pub fn lost(&mut self, at: u64, n: usize) {
        let (mut a, end) = (at.max(self.base), at + n as u64);
        // Nur, was nicht auf einem anderen Weg angekommen ist
        for (x, y) in self.there.range(..end).map(|(x, y)| (*x, *y)).collect::<Vec<_>>() {
            if y <= a {
                continue;
            }
            if x > a {
                join(&mut self.again, a, x);
            }
            a = y;
        }
        if a < end {
            join(&mut self.again, a, end);
        }
    }
}

#[derive(Default)]
pub(super) struct Inlet {
    next: u64,
    early: BTreeMap<u64, Vec<u8>>,
    ready: VecDeque<u8>,
}
impl Inlet {
    /// `None`: Damit hält sich die andere Seite nicht an die Regeln
    pub fn take(&mut self, at: u64, data: &[u8]) -> Option<()> {
        let end = at.checked_add(data.len() as u64)?;
        if end > self.next + AHEAD {
            return None;
        }
        if end <= self.next {
            return Some(());
        }
        if at > self.next {
            let old = self.early.get(&at).map_or(0, Vec::len);
            if self.early.len() < HOLES && old < data.len() {
                self.early.insert(at, data.to_vec());
            }
            return Some(());
        }
        self.ready.extend(&data[(self.next - at) as usize..]);
        self.next = end;
        while let Some(e) = self.early.first_entry().filter(|e| *e.key() <= self.next) {
            let (at, d) = e.remove_entry();
            if let Some(new) = d.get((self.next - at) as usize..) {
                self.ready.extend(new);
                self.next += new.len() as u64;
            }
        }
        Some(())
    }
    /// Bytes, die der Reihe nach da sind, aber noch nicht gelesen
    pub fn waiting(&self) -> usize {
        self.ready.len()
    }
    /// Nächste vollständige Nachricht. Länger als `most` darf sie nicht sein
    pub fn message(&mut self, most: usize) -> Result<Option<Vec<u8>>, ()> {
        if self.ready.len() < 4 {
            return Ok(None);
        }
        let n = (0..4).fold(0, |n, k| n | (self.ready[k] as usize) << (8 * k));
        if n > most {
            return Err(());
        }
        if self.ready.len() < 4 + n {
            return Ok(None);
        }
        self.ready.drain(..4);
        Ok(Some(self.ready.drain(..n).collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::Dice;
    #[test]
    fn pieces_in_any_order_make_the_same_messages() {
        let mut d = Dice(3);
        for round in 0..60 {
            let (mut o, mut i) = (Outlet::default(), Inlet::default());
            let all: Vec<Vec<u8>> = (0..40).map(|_| (0..d.below(9000)).map(|_| d.next() as u8).collect()).collect();
            all.iter().for_each(|m| assert!(o.write(m)));
            let (mut got, mut air) = (vec![], vec![]);
            for _ in 0..200_000 {
                if let Some(p) = o.take(1 + d.below(1100) as usize) {
                    air.push(p);
                }
                if air.is_empty() {
                    break;
                }
                let k = d.below(air.len() as u32) as usize;
                if air.len() > 20 || d.chance(0.5) {
                    let (at, data) = air.swap_remove(k);
                    let fate = d.below(10);
                    if fate > 1 {
                        i.take(at, &data).unwrap();
                    }
                    // Mal wird auch ein angekommenes Stück für verloren gehalten
                    if fate > 2 { o.arrived(at, data.len()) } else { o.lost(at, data.len()) }
                }
                while let Some(m) = i.message(MOST).unwrap() {
                    got.push(m);
                }
            }
            assert!(got == all && o.is_empty(), "round {round}: {} of {}", got.len(), all.len());
        }
    }
    #[test]
    fn strangers_cannot_fill_the_memory() {
        let mut i = Inlet::default();
        assert!(i.take(AHEAD, &[0]).is_none() && i.take(u64::MAX, &[0]).is_none());
        for k in 0..5000 {
            i.take(1 + k * 2, &[0]).unwrap();
        }
        assert_eq!(i.early.len(), HOLES);
        i.take(0, &[255; 4]).unwrap();
        assert!(i.message(1000).is_err());
    }
}
