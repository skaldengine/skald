//! Eine schlechte Leitung im Speicher: Verlust, Verzögerung, Schwankung, vertauschte und doppelte Pakete, Engpass.
use super::{Dice, HEAD, Line, SEC, Time};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, VecDeque},
    net::SocketAddr,
    rc::Rc,
};

/// Güte einer Leitung, je Richtung
#[derive(Clone, Copy, Debug, Default)]
pub struct Quality {
    /// Anteile 0 bis 1
    pub loss: f64,
    pub reorder: f64,
    pub duplicate: f64,
    /// Hin und zurück
    pub delay: Time,
    /// Mittlere zusätzliche Verzögerung
    pub jitter: Time,
    /// Bytes je Sekunde, 0 = beliebig viele. Was nicht durchpasst, wartet und geht nach einer halben Sekunde verloren
    pub limit: f64,
}
type Mail = VecDeque<(Vec<u8>, SocketAddr)>;
#[derive(Default)]
struct Sky {
    now: Time,
    dice: Option<Dice>,
    quality: Quality,
    /// Abweichende Leitungen einzelner Teilnehmer
    own: HashMap<SocketAddr, Quality>,
    count: u64,
    way: BTreeMap<(Time, u64), (SocketAddr, SocketAddr, Vec<u8>)>,
    boxes: HashMap<SocketAddr, Mail>,
    /// Wann eine Richtung wieder frei ist
    busy: HashMap<(SocketAddr, SocketAddr), Time>,
    /// Frühestens hinter dem vorigen Paket derselben Richtung
    order: HashMap<(SocketAddr, SocketAddr), Time>,
    sent: u64,
    lost: u64,
}
/// Die Luft, durch die alle Pakete fliegen
#[derive(Clone, Default)]
pub struct Air(Rc<RefCell<Sky>>);
/// Anschluss eines Teilnehmers
pub struct Wire(Air, pub SocketAddr);

impl Air {
    pub fn new(seed: u64, quality: Quality) -> Self {
        let a = Self::default();
        (a.0.borrow_mut().dice, a.0.borrow_mut().quality) = (Some(Dice(seed)), quality);
        a
    }
    pub fn wire(&self, at: SocketAddr) -> Wire {
        self.0.borrow_mut().boxes.insert(at, Mail::new());
        Wire(self.clone(), at)
    }
    /// Leitung eines Teilnehmers ändern, in beiden Richtungen
    pub fn set(&self, at: SocketAddr, q: Quality) {
        self.0.borrow_mut().own.insert(at, q);
    }
    /// Uhr stellen und zustellen, was bis dahin ankommt
    pub fn advance(&self, now: Time) {
        let mut s = self.0.borrow_mut();
        s.now = now;
        while let Some(e) = s.way.first_entry().filter(|e| e.key().0 <= now) {
            let (from, to, data) = e.remove();
            if let Some(b) = s.boxes.get_mut(&to) {
                b.push_back((data, from));
            }
        }
    }
    /// Verschickte und verlorene Pakete
    pub fn count(&self) -> (u64, u64) {
        let s = self.0.borrow();
        (s.sent, s.lost)
    }
}
impl Sky {
    fn send(&mut self, from: SocketAddr, to: SocketAddr, data: &[u8]) {
        let q = *self.own.get(&from).or_else(|| self.own.get(&to)).unwrap_or(&self.quality);
        let now = self.now;
        let d = self.dice.get_or_insert(Dice(1));
        self.sent += 1;
        let mut at = now + q.delay / 2;
        if q.limit > 0.0 {
            let free = self.busy.entry((from, to)).or_default();
            let start = (*free).max(now);
            if start - now > SEC / 2 {
                self.lost += 1;
                return;
            }
            *free = start + ((data.len() + HEAD) as f64 / q.limit * SEC as f64) as Time;
            at += *free - now;
        }
        if d.chance(q.loss) {
            self.lost += 1;
            return;
        }
        for _ in 0..1 + d.chance(q.duplicate) as usize {
            let mut t = at + d.tail(q.jitter as f64) as Time;
            // Ohne `reorder` überholt keines das andere, wie auf einem einzelnen Weg
            let last = self.order.entry((from, to)).or_default();
            if d.chance(q.reorder) {
                t += (d.unit() * 30_000.0) as Time;
            } else {
                t = t.max(*last);
                *last = t;
            }
            self.count += 1;
            self.way.insert((t, self.count), (from, to, data.to_vec()));
        }
    }
}
impl Line for Wire {
    fn send(&mut self, to: SocketAddr, data: &[u8]) {
        self.0.0.borrow_mut().send(self.1, to, data);
    }
    fn recv(&mut self, buf: &mut [u8]) -> Option<(usize, SocketAddr)> {
        let (data, from) = self.0.0.borrow_mut().boxes.get_mut(&self.1)?.pop_front()?;
        let n = data.len().min(buf.len());
        buf[..n].copy_from_slice(&data[..n]);
        Some((n, from))
    }
}
impl Drop for Wire {
    fn drop(&mut self) {
        self.0.0.borrow_mut().boxes.remove(&self.1);
    }
}
