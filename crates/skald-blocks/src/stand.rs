//! Die Welt eines laufenden Spiels: was der [`Maker`] rechnet, und darüber alles, was sich seitdem änderte. Viele
//! Threads lesen, während einer setzt. Behalten wird nur die Änderung, nie das Stück.
use crate::{
    cell::{AIR, CELLS, Cell, EDGE, Key, SIDES, index, inside, place},
    make::{Body, Maker},
};
use glam::IVec3;
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    sync::{Arc, PoisonError, RwLock, RwLockReadGuard},
};

/// Geänderte Zellen eines feinen Stücks
pub type Marks = BTreeMap<u16, Cell>;
/// Alles, was jemand änderte. Eine Kopie kostet fast nichts, solange niemand weiterbaut
pub type Edits = Arc<BTreeMap<Key, Arc<Marks>>>;

/// Ein Block wurde ein anderer
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Change {
    pub at: IVec3,
    pub from: Cell,
    pub to: Cell,
}
#[derive(Default)]
struct Inner {
    edits: Edits,
    /// Feine Stücke mit ihren Änderungen
    bodies: HashMap<Key, Arc<Body>>,
    /// Wann ein feines Stück zuletzt anders aussah, auch weil sich nebenan etwas tat
    turns: BTreeMap<Key, u64>,
    turn: u64,
}
pub struct Stand {
    pub maker: Arc<Maker>,
    inner: RwLock<Inner>,
}
impl Stand {
    pub fn new(maker: Arc<Maker>) -> Self {
        Self { maker, inner: Default::default() }
    }
    fn read(&self) -> RwLockReadGuard<'_, Inner> {
        self.inner.read().unwrap_or_else(PoisonError::into_inner)
    }
    /// Wie dieses feine oder grobe Stück jetzt aussieht
    pub fn body(&self, key: Key) -> Arc<Body> {
        let edits = {
            let r = self.read();
            if key.level == 0 {
                match r.bodies.get(&key) {
                    Some(b) => return b.clone(),
                    None => return self.maker.piece(key),
                }
            }
            r.edits.clone()
        };
        let base = self.maker.piece(key);
        coarse(&self.maker, key, base, &edits)
    }
    pub fn get(&self, p: IVec3) -> Cell {
        self.body(Key::of(p)).get(index(inside(p)))
    }
    /// Zum Nachsehen an vielen Stellen dicht beieinander
    pub fn near(&self) -> Near<'_> {
        Near { stand: self, last: RefCell::default() }
    }
    /// Liegt diese Stelle in der Welt?
    pub fn holds(&self, p: IVec3) -> bool {
        (0..self.maker.desc.height).contains(&p.y)
    }
    /// Rückgabe: was sich änderte, `None` wenn dort schon dasselbe stand oder die Welt da zu Ende ist
    pub fn set(&self, p: IVec3, to: Cell) -> Option<Change> {
        if !self.holds(p) {
            return None;
        }
        let (key, i) = (Key::of(p), index(inside(p)));
        let base = self.maker.piece(key);
        let mut w = self.inner.write().unwrap_or_else(PoisonError::into_inner);
        let body = w.bodies.entry(key).or_insert_with(|| base.clone());
        let from = body.get(i);
        if from == to {
            return None;
        }
        Arc::make_mut(body).set(i, to);
        let all = Arc::make_mut(&mut w.edits);
        let marks = Arc::make_mut(all.entry(key).or_default());
        if base.get(i) == to {
            // Wieder wie am ersten Tag: nichts zu merken
            marks.remove(&(i as u16));
        } else {
            marks.insert(i as u16, to);
        }
        if marks.is_empty() {
            all.remove(&key);
            w.bodies.remove(&key);
        }
        w.touch(p);
        Some(Change { at: p, from, to })
    }
    /// Stand der Änderungen
    pub fn turn(&self) -> u64 {
        self.read().turn
    }
    /// Feine Stücke, die seit diesem Stand anders aussehen, und der Stand jetzt
    pub fn since(&self, turn: u64) -> (u64, Vec<Key>) {
        let r = self.read();
        if r.turn == turn {
            return (turn, vec![]);
        }
        (r.turn, r.turns.iter().filter(|t| *t.1 > turn).map(|t| *t.0).collect())
    }
    /// Wann dieses feine Stück zuletzt anders wurde, 0 = nie
    pub fn turn_of(&self, key: Key) -> u64 {
        self.read().turns.get(&key).copied().unwrap_or(0)
    }
    /// Zum Merken und Speichern
    pub fn edits(&self) -> Edits {
        self.read().edits.clone()
    }
    /// Alles wieder so wie damals
    pub fn restore(&self, new: Edits) {
        let old = self.edits();
        let same = |k: &Key| match (old.get(k), new.get(k)) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
            _ => false,
        };
        let changed: Vec<Key> = old.keys().chain(new.keys().filter(|k| !old.contains_key(*k))).copied().collect();
        let changed: Vec<Key> = changed.into_iter().filter(|k| !same(k)).collect();
        let bodies: Vec<_> = changed
            .iter()
            .filter_map(|k| {
                let mut b = (*self.maker.piece(*k)).clone();
                new.get(k)?.iter().for_each(|(i, c)| b.set(*i as usize, *c));
                Some((*k, Arc::new(b)))
            })
            .collect();
        let mut w = self.inner.write().unwrap_or_else(PoisonError::into_inner);
        for k in &changed {
            w.bodies.remove(k);
            w.turn += 1;
            let turn = w.turn;
            for near in around(*k, IVec3::NEG_ONE, IVec3::ONE) {
                w.turns.insert(near, turn);
            }
        }
        w.bodies.extend(bodies);
        w.edits = new;
    }
}
impl Inner {
    /// Auch Nachbarn sehen anders aus: ihre Seiten und Ecken
    fn touch(&mut self, p: IVec3) {
        self.turn += 1;
        let q = inside(p);
        let lo = IVec3::from(q.to_array().map(|x| -((x == 0) as i32)));
        let hi = IVec3::from(q.to_array().map(|x| (x == EDGE - 1) as i32));
        let turn = self.turn;
        for k in around(Key::of(p), lo, hi) {
            self.turns.insert(k, turn);
        }
    }
}
fn around(k: Key, lo: IVec3, hi: IVec3) -> impl Iterator<Item = Key> {
    let one = move |x: i32, y: i32, z: i32| Key::new(k.level, k.at() + IVec3::new(x, y, z));
    (lo.y..=hi.y).flat_map(move |y| (lo.z..=hi.z).flat_map(move |z| (lo.x..=hi.x).map(move |x| one(x, y, z))))
}

/// Änderungen in einem groben Stück: Eine Zelle füllt sich, wenn darin eine Wand Platz fände, und leert sich, wenn die
/// Hälfte fehlt
fn coarse(m: &Maker, key: Key, base: Arc<Body>, edits: &Edits) -> Arc<Body> {
    let n = 1 << key.level;
    let (a, b) = (key.at() * n, key.at() * n + n - 1);
    // Zu jeder Zelle: Block, so viele kamen dazu und so viele gehen ab
    let mut touched: BTreeMap<usize, (Cell, i32, i32)> = BTreeMap::new();
    // Nach x geordnet, dahinter wird gefiltert
    let first = Key { level: 0, x: a.x, y: i32::MIN, z: i32::MIN };
    let last = Key { level: 0, x: b.x, y: i32::MAX, z: i32::MAX };
    for (k, marks) in edits.range(first..=last) {
        if !(a.y..=b.y).contains(&k.y) || !(a.z..=b.z).contains(&k.z) {
            continue;
        }
        let was = m.piece(*k);
        for (i, c) in marks.iter() {
            let at = (k.lo() + place(*i as usize) - key.lo()) / key.step();
            let t = touched.entry(index(at)).or_default();
            match (m.stock.kind(was.get(*i as usize)).hides, m.stock.kind(*c).hides) {
                (_, true) => *t = (*c, t.1 + 1, t.2),
                (true, false) => t.2 += 1,
                _ => {}
            }
        }
    }
    if touched.is_empty() {
        return base;
    }
    let mut body = (*base).clone();
    for (i, (c, more, less)) in touched {
        if more * 4 >= n * n {
            body.set(i, c);
        } else if less * 2 >= n * n * n {
            body.set(i, AIR);
        }
    }
    Arc::new(body)
}

/// Merkt sich das letzte Stück: Wer eine Bahn oder einen Kasten absucht, fragt fast immer dasselbe
pub struct Near<'a> {
    pub stand: &'a Stand,
    last: RefCell<Option<(Key, Arc<Body>)>>,
}
impl Near<'_> {
    pub fn get(&self, p: IVec3) -> Cell {
        let (key, i) = (Key::of(p), index(inside(p)));
        let mut last = self.last.borrow_mut();
        match &*last {
            Some((k, b)) if *k == key => b.get(i),
            _ => {
                let b = self.stand.body(key);
                let c = b.get(i);
                *last = Some((key, b));
                c
            }
        }
    }
    pub fn is_solid(&self, p: IVec3) -> bool {
        self.stand.maker.stock.is_solid(self.get(p))
    }
    /// Hat sich etwas geändert, gilt das Gemerkte nicht mehr
    pub fn forget(&self) {
        self.last.take();
    }
    pub fn set(&self, p: IVec3, to: Cell) -> Option<Change> {
        self.forget();
        self.stand.set(p, to)
    }
}

/// Ein Stück samt dem Rand seiner Nachbarn, damit jede Zelle weiß, was neben ihr steht
pub struct Piece {
    pub key: Key,
    cells: Vec<Cell>,
}
const SIDE: i32 = EDGE + 2;
impl Piece {
    /// `None`: Darin ist sicher nichts zu sehen
    pub fn new(s: &Stand, key: Key) -> Option<Self> {
        let own = s.body(key);
        let hides = |b: &Body| matches!(b, Body::Same(c) if s.maker.stock.kind(*c).hides);
        let beside = |o: IVec3| s.body(Key::new(key.level, key.at() + o));
        if *own == Body::Same(AIR) || hides(&own) && SIDES.iter().all(|o| hides(&beside(*o))) {
            return None;
        }
        let mut cells = vec![AIR; (SIDE * SIDE * SIDE) as usize];
        for k in around(key, IVec3::NEG_ONE, IVec3::ONE) {
            let b = if k == key { own.clone() } else { s.body(k) };
            // Von jedem Nachbarn nur die Schicht, die anliegt
            let off = (k.at() - key.at()) * EDGE;
            let (lo, hi) = (off.max(IVec3::NEG_ONE), (off + EDGE - 1).min(IVec3::splat(EDGE)));
            for y in lo.y..=hi.y {
                for z in lo.z..=hi.z {
                    for x in lo.x..=hi.x {
                        let p = IVec3::new(x, y, z);
                        cells[Self::at(p)] = b.get(index(p - off));
                    }
                }
            }
        }
        debug_assert!(cells.len() > CELLS);
        Some(Self { key, cells })
    }
    fn at(p: IVec3) -> usize {
        ((p.x + 1) + (p.z + 1) * SIDE + (p.y + 1) * SIDE * SIDE) as usize
    }
    /// Von −1 bis [`EDGE`] auf jeder Achse
    pub fn get(&self, p: IVec3) -> Cell {
        self.cells[Self::at(p)]
    }
}
