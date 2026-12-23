//! Buchführung der Seiten: welche wo auf der Karte liegt, welche fehlt, und welche als nächste gehen darf.
use std::collections::BTreeMap;

pub const NONE: u32 = u32::MAX;
/// So viele Seiten aller geladenen Netze zusammen kann die Tabelle benennen: 32 GB Geometrie
pub const PAGES: usize = 262_144;
/// Seiten je Stück Speicher
pub const CHUNK: usize = 512;
/// So lange war eine Seite in keinem Bild, bevor ihr Platz neu vergeben wird
const REST: u64 = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Away,
    /// Bestellt, die Zahl unterscheidet Bestellungen
    Ordered(u32),
    Here(u32),
    /// Nicht zu lesen, oder etwas, worauf sie aufbaut. Wird nicht noch einmal bestellt
    Lost,
}
#[derive(Clone, Debug)]
struct Page {
    state: State,
    /// Zuletzt gebraucht in diesem Bild
    used: u64,
    /// So viele geladene Seiten setzen diese voraus
    kids: u32,
}
#[derive(Default)]
pub struct Book {
    pages: Vec<Page>,
    /// Voraussetzungen jedes Netzes, nach seiner ersten Seite: Beginn und Länge je Seite, dann alle hintereinander
    needs: BTreeMap<u32, (Vec<[u32; 2]>, Vec<u32>)>,
    /// Freie Abschnitte der Tabelle: Beginn → Länge
    gaps: BTreeMap<u32, u32>,
    /// Je Platz seine Seite
    slots: Vec<u32>,
    free: Vec<u32>,
    hand: usize,
    orders: u32,
    /// Geänderte Zeilen der Tabelle: Seite und ihr Platz
    pub news: Vec<(u32, u32)>,
}

impl Book {
    pub fn new() -> Self {
        Self { gaps: [(0, PAGES as u32)].into(), ..Default::default() }
    }
    /// Netz anmelden. Liefert seine erste Seite, `None`: die Tabelle ist voll
    pub fn add(&mut self, spans: Vec<[u32; 2]>, needs: Vec<u32>) -> Option<u32> {
        let n = spans.len() as u32;
        if n == 0 {
            return Some(0);
        }
        let (&at, &len) = self.gaps.iter().find(|g| *g.1 >= n)?;
        self.gaps.remove(&at);
        if len > n {
            self.gaps.insert(at + n, len - n);
        }
        let end = (at + n) as usize;
        if self.pages.len() < end {
            self.pages.resize(end, Page { state: State::Away, used: 0, kids: 0 });
        }
        self.needs.insert(at, (spans, needs));
        Some(at)
    }
    /// Netz abmelden, seine Plätze werden frei
    pub fn remove(&mut self, first: u32, n: u32) {
        if n == 0 {
            return;
        }
        for p in first..first + n {
            if let State::Here(s) = self.pages[p as usize].state {
                self.slots[s as usize] = NONE;
                self.free.push(s);
                self.news.push((p, NONE));
            }
            self.pages[p as usize] = Page { state: State::Away, used: 0, kids: 0 };
        }
        self.needs.remove(&first);
        let (mut at, mut len) = (first, n);
        if let Some((&a, &l)) = self.gaps.range(..first).next_back()
            && a + l == first
        {
            self.gaps.remove(&a);
            (at, len) = (a, l + n);
        }
        if let Some(l) = self.gaps.remove(&(first + n)) {
            len += l;
        }
        self.gaps.insert(at, len);
    }
    fn needs(&self, p: u32) -> impl Iterator<Item = u32> + '_ {
        let (first, (spans, all)) = self.needs.range(..=p).next_back().expect("a page belongs to a mesh");
        let [from, n] = spans[(p - first) as usize];
        all[from as usize..(from + n) as usize].iter().map(move |k| first + k)
    }
    /// Erste Seite des Netzes, zu dem `p` gehört
    pub fn owner(&self, p: u32) -> Option<u32> {
        self.needs.range(..=p).next_back().filter(|(f, n)| ((p - **f) as usize) < n.0.len()).map(|(f, _)| *f)
    }
    pub fn grow(&mut self) {
        let n = self.slots.len() as u32;
        self.slots.extend([NONE; CHUNK]);
        self.free.extend((n..n + CHUNK as u32).rev());
    }
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }
    pub fn resident(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    /// Die Karte brauchte die Seite in Bild `n`. Fehlt sie, kommt sie mit allen Voraussetzungen auf die Liste
    pub fn touch(&mut self, p: u32, weight: f32, n: u64, want: &mut BTreeMap<u32, f32>) {
        let Some(page) = self.pages.get_mut(p as usize) else { return };
        if page.state != State::Away {
            page.used = n;
            return;
        }
        // Netze können zwischen Frage und Antwort gegangen sein
        if self.owner(p).is_none() {
            return;
        }
        self.pages[p as usize].used = n;
        if want.get(&p).is_some_and(|w| *w >= weight) {
            return;
        }
        want.insert(p, weight);
        // Gröberes hat mehr Gewicht, damit es zuerst kommt
        for k in self.needs(p).collect::<Vec<_>>() {
            self.touch(k, weight * 1.001 + 1e-3, n, want);
        }
    }
    pub fn order(&mut self, p: u32) -> u32 {
        self.orders = self.orders.wrapping_add(1);
        self.pages[p as usize].state = State::Ordered(self.orders);
        self.orders
    }
    /// Bestellung zurücknehmen
    pub fn cancel(&mut self, p: u32, order: u32) {
        if self.waits(p, order) {
            let lost = self.needs(p).any(|k| self.pages[k as usize].state == State::Lost);
            self.pages[p as usize].state = if lost { State::Lost } else { State::Away };
        }
    }
    /// Die Seite ließ sich nicht lesen
    pub fn lose(&mut self, p: u32, order: u32) {
        if self.waits(p, order) {
            self.pages[p as usize].state = State::Lost;
        }
    }
    /// Gilt diese Bestellung noch?
    pub fn waits(&self, p: u32, order: u32) -> bool {
        self.pages.get(p as usize).is_some_and(|x| x.state == State::Ordered(order))
    }
    /// `Some(true)`: alle Voraussetzungen sind da, `None`: Eine fehlt und kommt auch nicht
    pub fn ready(&self, p: u32) -> Option<bool> {
        let mut all = true;
        for k in self.needs(p) {
            match self.pages[k as usize].state {
                State::Here(_) => {}
                State::Ordered(_) => all = false,
                State::Away | State::Lost => return None,
            }
        }
        Some(all)
    }
    /// Der Seite einen Platz geben. `None`: Alles wird gerade gebraucht
    pub fn seat(&mut self, p: u32, n: u64) -> Option<u32> {
        let s = self.free.pop().or_else(|| self.evict(n))?;
        self.slots[s as usize] = p;
        self.pages[p as usize].state = State::Here(s);
        self.pages[p as usize].used = n;
        for k in self.needs(p).collect::<Vec<_>>() {
            self.pages[k as usize].kids += 1;
        }
        self.news.push((p, s));
        Some(s)
    }
    /// Reihum die nächste Seite, die länger niemand sah und auf der nichts aufbaut
    fn evict(&mut self, n: u64) -> Option<u32> {
        for _ in 0..self.slots.len() {
            let s = self.hand;
            self.hand = (self.hand + 1) % self.slots.len();
            let p = self.slots[s];
            if p == NONE || self.pages[p as usize].kids > 0 || self.pages[p as usize].used + REST > n {
                continue;
            }
            self.pages[p as usize].state = State::Away;
            for k in self.needs(p).collect::<Vec<_>>() {
                self.pages[k as usize].kids -= 1;
            }
            self.news.push((p, NONE));
            return Some(s as u32);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kette: Seite k setzt k - 1 voraus
    fn chain(b: &mut Book, n: u32) -> u32 {
        let spans = (0..n).map(|k| [k.saturating_sub(1), (k > 0) as u32]).collect();
        b.add(spans, (0..n - 1).collect()).unwrap()
    }

    #[test]
    fn a_page_brings_what_it_needs_and_holds_it() {
        let mut b = Book::new();
        b.grow();
        let (f, mut want) = (chain(&mut b, 4), BTreeMap::new());
        b.touch(f + 3, 2.0, 1, &mut want);
        assert_eq!(want.len(), 4);
        assert!(want[&f] > want[&(f + 3)]);
        assert_eq!(b.ready(f + 1), None);
        for p in f..f + 4 {
            let o = b.order(p);
            assert!(b.waits(p, o) && b.ready(p) == Some(true));
            b.seat(p, 1).unwrap();
        }
        // Nur die letzte darf gehen, danach die vorletzte
        b.free.clear();
        assert_eq!(b.evict(3), None);
        assert_eq!(b.evict(100), Some(3));
        assert_eq!(b.evict(100), Some(2));
        assert_eq!(b.news.last(), Some(&(f + 2, NONE)));
    }

    #[test]
    fn nothing_waits_for_a_page_that_cannot_be_read() {
        let mut b = Book::new();
        b.grow();
        let f = chain(&mut b, 3);
        let o: Vec<_> = (f..f + 3).map(|p| b.order(p)).collect();
        b.lose(f, o[0]);
        for k in 1..3 {
            assert_eq!(b.ready(f + k), None);
            b.cancel(f + k, o[k as usize]);
        }
        let mut want = BTreeMap::new();
        b.touch(f + 2, 2.0, 1, &mut want);
        assert!(want.is_empty());
        // Eine neue Fassung des Netzes fängt von vorn an
        b.remove(f, 3);
        assert_eq!(chain(&mut b, 3), f);
        b.touch(f + 2, 2.0, 2, &mut want);
        assert_eq!(want.len(), 3);
    }

    #[test]
    fn gone_meshes_leave_room() {
        let mut b = Book::new();
        b.grow();
        let (x, y, z) = (chain(&mut b, 5), chain(&mut b, 7), chain(&mut b, 3));
        b.seat(x, 1).unwrap();
        b.remove(x, 5);
        b.remove(y, 7);
        assert_eq!((b.resident(), b.owner(x), b.owner(z + 1)), (0, None, Some(z)));
        assert_eq!(chain(&mut b, 12), 0);
        b.remove(z, 3);
        b.remove(0, 12);
        assert_eq!(b.gaps, [(0, PAGES as u32)].into());
        let mut want = BTreeMap::new();
        b.touch(3, 1.0, 5, &mut want);
        assert!(want.is_empty());
    }
}
