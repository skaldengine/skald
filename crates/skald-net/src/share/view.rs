//! Was ein Mitspieler vom Regal weiß und was er als Nächstes bekommt. Knapp ist der Platz im Paket, deshalb sammelt
//! jedes Ding, das etwas Neues hat, Dringlichkeit, bis es an der Reihe ist.
use super::{Birth, Shelf, Thing};
use crate::{bits::Writer, conn::ROOM};
use glam::Vec3;
use std::collections::HashMap;

#[derive(Clone, Copy, Default)]
struct Seen {
    /// Geburt des Dings, das gemeint ist. 0 = keines
    born: u32,
    /// Bestätigter Stand, 0 = keiner
    base: u32,
    /// Zuletzt gesendeter Stand
    sent: u32,
    /// Erste Sendung, seit es (wieder) kommt oder geht. Quittungen von davor gelten einem früheren Leben
    since: u32,
    lost: bool,
    /// Der andere hat es vielleicht
    known: bool,
    /// Sein Verschwinden ist unterwegs
    leaving: bool,
    urge: f32,
    /// Bei diesem Durchgang schon angesehen
    round: u32,
}
struct Parcel {
    tick: u32,
    list: Vec<(u16, u32, bool)>,
}
/// Bytes und Dinge seit Beginn, nach Sorte
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub bits: u64,
    pub updates: u64,
    pub births: u64,
}
pub struct View {
    seat: usize,
    /// Er erfährt auch, was weit weg ist: Er soll das Spiel weiterführen können
    pub whole: bool,
    seen: Vec<Seen>,
    /// Alle, von denen der andere etwas hat oder bekommen soll
    active: Vec<u16>,
    round: u32,
    parcels: HashMap<u32, Parcel>,
    next: u32,
    want: Vec<(f32, u16, Op)>,
    /// Je Sorte, am Ende das Drumherum
    pub tally: Vec<Tally>,
    /// Dinge, die beim letzten Mal keinen Platz fanden
    pub starved: usize,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Op {
    Update = 0,
    Full = 1,
    Gone = 2,
}
/// Dinge je Paket, damit eine Quittung klein bleibt
const EACH: usize = 400;

impl View {
    pub fn new(seat: usize) -> Self {
        Self {
            seat,
            whole: false,
            seen: vec![],
            active: vec![],
            round: 0,
            parcels: HashMap::new(),
            next: 0,
            want: vec![],
            tally: vec![],
            starved: 0,
        }
    }
    /// Von vorn: Der andere hat nichts mehr. Die Nummern der Pakete gehen weiter, sonst gälte eine alte Quittung einem
    /// neuen Paket
    pub fn reset(&mut self) {
        self.seen.clear();
        self.active.clear();
        self.parcels.clear();
    }
    /// Ein Paket kam an oder ging verloren
    pub fn fate(&mut self, tag: u32, arrived: bool) {
        let Some(p) = self.parcels.remove(&tag) else { return };
        for (id, born, gone) in p.list {
            let Some(s) = self.seen.get_mut(id as usize).filter(|s| s.born == born) else { continue };
            match (arrived, gone) {
                (true, true) if s.leaving && p.tick >= s.since => *s = Seen::default(),
                (true, false) if !s.leaving && p.tick >= s.since => s.base = s.base.max(p.tick),
                (false, _) if s.sent == p.tick => s.lost = true,
                _ => {}
            }
        }
    }
    /// Pakete für diesen Augenblick, zusammen höchstens `budget` Bytes. `mine` steht im ersten.
    /// `eye`: Von hier aus zählt die Entfernung
    pub fn pack(&mut self, shelf: &Shelf, eye: Vec3, mine: &[u8], budget: usize) -> Vec<(u32, Vec<u8>)> {
        self.tally.resize(shelf.plans.len() + 1, Tally::default());
        self.choose(shelf, eye);
        self.want.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let (mut out, mut used, mut k) = (vec![], 0, 0);
        // Das Dringendste geht immer hinaus, notfalls in Teilen. Sonst hielte es für immer alles andere auf
        while out.is_empty() || (k < self.want.len() && (k == 0 || used + 40 < budget)) {
            // Ein Byte bleibt für den, der das Paket verschickt
            let room = (ROOM - 1).min(budget.saturating_sub(used).max(mine.len() + 64));
            let mut w = Writer::new();
            w.put(shelf.now, 32);
            w.bit(out.is_empty());
            if out.is_empty() {
                w.blob(mine);
            }
            let head = w.count();
            let (mut list, first) = (vec![], k);
            while let Some((_, id, op)) = self.want.get(k).copied().filter(|_| list.len() < EACH) {
                let m = w.mark();
                let from = w.count();
                w.bit(true);
                self.write(&mut w, shelf, id, op);
                // Ein Bit für das Ende
                if w.count() + 1 > room * 8 && (k > 0 || out.is_empty()) {
                    w.back(m);
                    break;
                }
                let s = &mut self.seen[id as usize];
                if op == Op::Gone && !s.leaving {
                    s.since = shelf.now;
                }
                (s.sent, s.lost, s.urge) = (shelf.now, false, 0.0);
                if op == Op::Full {
                    (s.known, s.leaving) = (true, false);
                }
                s.leaving |= op == Op::Gone;
                list.push((id, s.born, op == Op::Gone));
                if let Some(t) = shelf.get(id) {
                    let t = &mut self.tally[t.plan];
                    t.bits += (w.count() - from) as u64;
                    (t.updates, t.births) = (t.updates + 1, t.births + (op == Op::Full) as u64);
                }
                k += 1;
            }
            w.bit(false);
            self.tally.last_mut().iter_mut().for_each(|t| t.bits += head as u64 + 1);
            let done = w.done();
            used += done.len();
            self.next = self.next.wrapping_add(1);
            self.parcels.insert(self.next, Parcel { tick: shelf.now, list });
            out.push((self.next, done));
            if k == first && k > 0 {
                break;
            }
        }
        self.starved = self.want.len() - k;
        // Quittungen, die nie kommen
        if self.parcels.len() > 1000 {
            let old = shelf.now.saturating_sub(1200);
            self.parcels.retain(|_, p| p.tick > old);
        }
        out
    }
    /// Alles, was etwas Neues hat. Angesehen wird nur, was der andere kennt oder was in seiner Nähe ist
    fn choose(&mut self, shelf: &Shelf, eye: Vec3) {
        self.want.clear();
        self.seen.resize(shelf.things.len().max(self.seen.len()), Seen::default());
        self.round = self.round.wrapping_add(1).max(1);
        for id in std::mem::take(&mut self.active) {
            self.look(shelf, eye, id);
        }
        if self.whole {
            (0..shelf.things.len()).for_each(|id| self.look(shelf, eye, id as u16));
        } else {
            shelf.near(eye, &mut |id| self.look(shelf, eye, id));
        }
    }
    fn look(&mut self, shelf: &Shelf, eye: Vec3, id: u16) {
        let Some(s) = self.seen.get_mut(id as usize).filter(|s| s.round != self.round) else { return };
        s.round = self.round;
        let t = shelf.things.get(id as usize).and_then(Option::as_ref);
        // Dieselbe Nummer, aber ein anderes Ding: Das alte muss erst weg
        let same = t.filter(|t| s.born == 0 || s.born == t.born);
        let away = same.map_or(f32::MAX, |t| t.pos.distance(eye));
        let here = same.is_some_and(|t| {
            let range = shelf.plans[t.plan].range * if s.known { 1.15 } else { 1.0 };
            t.who >> self.seat & 1 == 1 && (self.whole || range <= 0.0 || away < range || t.owner == Some(self.seat))
        });
        let (op, weight) = match same.filter(|_| here) {
            None if !s.known => {
                *s = Seen { round: s.round, ..Default::default() };
                return;
            }
            None if s.leaving && !s.lost => {
                self.active.push(id);
                return;
            }
            None => (Op::Gone, 2.0),
            Some(t) => {
                if s.leaving {
                    // Kommt zurück, bevor sein Gehen bestätigt ist: ganz neu
                    (s.base, s.sent, s.leaving) = (0, 0, false);
                }
                s.born = t.born;
                if s.sent == 0 {
                    s.since = shelf.now;
                }
                let news = t.changed() > s.sent || s.lost || s.sent == 0;
                if !news || (s.base > 0 && t.changed() <= s.base) {
                    self.active.push(id);
                    return;
                }
                (
                    if s.base > 0 && t.at(s.base).is_some() { Op::Update } else { Op::Full },
                    weight(shelf, t, away, self.seat),
                )
            }
        };
        s.urge += weight;
        self.active.push(id);
        self.want.push((s.urge, id, op));
    }
    fn write(&self, w: &mut Writer, shelf: &Shelf, id: u16, op: Op) {
        w.put(id as u32, 16);
        w.put(op as u32, 2);
        let Some(t) = shelf.get(id).filter(|_| op != Op::Gone) else { return };
        let plan = &shelf.plans[t.plan];
        let s = &self.seen[id as usize];
        let old = match t.at(s.base).filter(|_| op == Op::Update) {
            Some(old) => {
                w.small(shelf.now - s.base);
                // Hat es bis eben geruht? Sonst sähe es aus, als hätte es sich die ganze Zeit langsam bewegt
                let before = t.past.len().checked_sub(2).map(|k| &t.past[k].1[..]);
                let rests = before == Some(old);
                w.bit(rests);
                if rests {
                    w.small(shelf.now - t.changed());
                    old.into()
                } else {
                    plan.guess(old, (shelf.now - s.base) as f64 / shelf.rate)
                }
            }
            None => {
                w.put(t.plan as u32, 8);
                let (kind, n) = match t.birth {
                    Birth::Scene(n) => (0, n),
                    Birth::Made(n) => (1, n),
                    Birth::State => (2, 0),
                };
                w.put(kind, 2);
                w.small(n);
                plan.blank()
            }
        };
        let new = t.now();
        for f in &plan.fields {
            w.bit(new[f.span()] != old[f.span()]);
        }
        for f in plan.fields.iter().filter(|f| new[f.span()] != old[f.span()]) {
            f.kind.write(w, &old[f.span()], &new[f.span()], &shelf.texts);
        }
    }
}
/// Nahes und Eigenes zuerst
fn weight(shelf: &Shelf, t: &Thing, away: f32, seat: usize) -> f32 {
    let near = if t.birth == Birth::State { 8.0 } else { (60.0 / (away + 4.0)).clamp(0.2, 8.0) };
    let own = if t.owner == Some(seat) { 10.0 } else { 1.0 };
    shelf.plans[t.plan].priority * near * own
}
#[cfg(test)]
mod tests {
    use super::super::{Birth, Kind, Mirror, Plan, Shelf, Value, View};
    use glam::Vec3;
    /// Ein Ding, das in kein Paket passt, und ein großer eigener Stand halten den Rest nicht auf
    #[test]
    fn what_no_packet_can_hold_blocks_nothing() {
        let mut p = Plan::new("sign");
        p.add("text", Kind::Text(4000));
        let f = p.fields[1].clone();
        let mut s = Shelf::new(vec![p], 60.0);
        let text = |k: u32| "x".repeat(if k == 2 { 3000 } else { 5 });
        let ids: Vec<u16> = (0..4).map(|k| s.add(0, Birth::Scene(k)).unwrap()).collect();
        for (k, id) in ids.iter().enumerate() {
            let mut c = s.plans[0].blank();
            f.kind.pack(&Value::Text(text(k as u32)), &mut s.texts, &mut c[f.span()]).unwrap();
            s.put(*id, &c);
        }
        let (mut v, mut m) = (View::new(0), Mirror::new(s.plans.clone(), 60.0));
        for step in 1..20 {
            s.now = step * 2;
            for (tag, data) in v.pack(&s, Vec3::ZERO, &[7; 2500], 300) {
                m.read(&data).unwrap();
                v.fate(tag, true);
            }
        }
        for (k, id) in ids.iter().enumerate() {
            assert_eq!(m.value(m.get(*id).unwrap(), 1), Value::Text(text(k as u32)));
        }
    }
}
