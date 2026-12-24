//! Wo die Zeit eines Bildes bleibt: benannte Abschnitte, ineinander geschachtelt. Jeder Thread misst für sich, und nur,
//! wenn ihn jemand beobachtet (`begin`). Ein Abschnitt kostet zwei Blicke auf die Uhr, rund 60 ns.
use crate::{Clock, alloc::seen, lanes};
use std::cell::{Cell, RefCell};

/// Ein Abschnitt eines Bildes
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: &'static str,
    /// Wie tief er in anderen steckt, 0 = ganz außen. Seine Teile folgen direkt auf ihn
    pub depth: usize,
    pub calls: u32,
    /// Zeit samt seiner Teile
    pub ms: f32,
    /// Zeit ohne seine Teile
    pub own_ms: f32,
    /// Was andere Threads währenddessen für ihn rechneten, zusammen
    pub helped_ms: f32,
    /// Angeforderter Speicher samt seiner Teile
    pub allocs: u32,
    pub bytes: u64,
}
#[derive(Default)]
struct Node {
    name: &'static str,
    up: usize,
    parts: Vec<usize>,
    calls: u32,
    ns: u64,
    helped: u64,
    allocs: u64,
    bytes: u64,
}
struct Open {
    node: usize,
    at: u64,
    mem: (u64, u64),
}
#[derive(Default)]
struct Book {
    clock: Clock,
    /// Das wievielte Bild. Ein Abschnitt aus einem früheren schließt hier nichts mehr
    frame: u32,
    /// Der erste ist das ganze Bild
    nodes: Vec<Node>,
    open: Vec<Open>,
}
thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static BOOK: RefCell<Book> = RefCell::default();
}

/// Wird dieser Thread gerade beobachtet?
#[inline]
pub fn watching() -> bool {
    ON.with(Cell::get)
}
/// Ab hier zählt alles auf diesem Thread zu einem neuen Bild
pub fn begin(clock: Clock) {
    begin_as("frame", clock);
}
/// Dasselbe mit einem anderen Namen für das Ganze
pub fn begin_as(name: &'static str, clock: Clock) {
    BOOK.with_borrow_mut(|b| {
        b.clock = clock;
        b.frame = b.frame.wrapping_add(1);
        b.open.clear();
        if b.nodes.is_empty() {
            b.nodes.push(Node::default());
        }
        b.nodes[0].name = name;
        // Die Knoten bleiben, so fordert ein eingespieltes Bild keinen Speicher an
        for n in &mut b.nodes {
            (n.calls, n.ns, n.helped, n.allocs, n.bytes) = (0, 0, 0, 0, 0);
        }
        b.nodes[0].calls = 1;
        b.open.push(Open { node: 0, at: clock.now(), mem: seen() });
    });
    ON.set(true);
}
/// Das Bild ist zu Ende. Seine Abschnitte in der Reihenfolge, in der sie zum ersten Mal vorkamen, `[0]` ist das Ganze
pub fn end() -> Vec<Part> {
    let mut out = vec![];
    end_into(&mut out);
    out
}
/// Dasselbe in eine Liste, die es schon gibt. Ihr alter Inhalt geht
pub fn end_into(out: &mut Vec<Part>) {
    out.clear();
    if ON.replace(false) {
        BOOK.with_borrow_mut(|b| {
            while !b.open.is_empty() {
                b.leave();
            }
            b.list(0, 0, out);
        });
    }
}
/// Einen Abschnitt betreten, er endet mit dem Wert
#[must_use = "the part ends when this value is dropped"]
#[inline]
pub fn enter(name: &'static str) -> Scope {
    Scope(watching().then(|| BOOK.with_borrow_mut(|b| b.enter(name))))
}
/// Der Abschnitt, in dem dieser Thread gerade steckt
pub(crate) fn current() -> Option<&'static str> {
    watching().then(|| BOOK.with_borrow(|b| b.open.last().map(|o| b.nodes[o.node].name))).flatten()
}
/// Andere Threads haben gerade so lange für den laufenden Abschnitt gerechnet
pub(crate) fn helped(ns: u64) {
    if watching() {
        BOOK.with_borrow_mut(|b| {
            if let Some(n) = b.open.last().map(|o| o.node) {
                b.nodes[n].helped += ns;
            }
        });
    }
}
pub struct Scope(Option<u32>);
impl Drop for Scope {
    #[inline]
    fn drop(&mut self) {
        // Zwischendurch kann das Bild geendet haben, dann ist der Abschnitt schon zu
        if let Some(f) = self.0
            && watching()
        {
            BOOK.with_borrow_mut(|b| {
                if b.frame == f {
                    b.leave()
                }
            });
        }
    }
}
impl Book {
    fn enter(&mut self, name: &'static str) -> u32 {
        let up = self.open.last().map_or(0, |o| o.node);
        let same = |k: &&usize| {
            let n = self.nodes[**k].name;
            std::ptr::eq(n, name) || n == name
        };
        let node = match self.nodes[up].parts.iter().find(same) {
            Some(k) => *k,
            None => {
                self.nodes.push(Node { name, up, ..Default::default() });
                let k = self.nodes.len() - 1;
                self.nodes[up].parts.push(k);
                k
            }
        };
        self.nodes[node].calls += 1;
        self.open.push(Open { node, at: self.clock.now(), mem: seen() });
        self.frame
    }
    fn leave(&mut self) {
        // Außen bleibt offen, bis das Bild endet
        let Some(o) = self.open.pop() else { return };
        let (now, mem) = (self.clock.now(), seen());
        let ns = now.saturating_sub(o.at);
        let n = &mut self.nodes[o.node];
        n.ns += ns;
        n.allocs += mem.0 - o.mem.0;
        n.bytes += mem.1 - o.mem.1;
        if lanes::on() && self.clock == Clock::Wall {
            lanes::note(n.name, o.at, now);
        }
    }
    fn list(&self, k: usize, depth: usize, out: &mut Vec<Part>) -> u64 {
        let n = &self.nodes[k];
        if n.calls == 0 {
            return 0;
        }
        debug_assert!(k == 0 || self.nodes[n.up].calls > 0);
        let at = out.len();
        let ms = |ns: u64| ns as f32 * 1e-6;
        out.push(Part {
            name: n.name,
            depth,
            calls: n.calls,
            ms: ms(n.ns),
            own_ms: 0.0,
            helped_ms: ms(n.helped),
            allocs: n.allocs.min(u32::MAX as u64) as u32,
            bytes: n.bytes,
        });
        let inside: u64 = n.parts.iter().map(|p| self.list(*p, depth + 1, out)).sum();
        out[at].own_ms = ms(n.ns.saturating_sub(inside));
        n.ns
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part;
    fn spin(us: u128) {
        let t = std::time::Instant::now();
        while t.elapsed().as_micros() < us {}
    }
    #[test]
    fn parts_nest_and_add_up() {
        for _ in 0..2 {
            begin(Clock::Wall);
            {
                part!("outer");
                spin(300);
                for _ in 0..3 {
                    part!("inner");
                    spin(100);
                }
            }
            part!("late");
            let p = end();
            let names: Vec<_> = p.iter().map(|p| (p.name, p.depth, p.calls)).collect();
            assert_eq!(names, [("frame", 0, 1), ("outer", 1, 1), ("inner", 2, 3), ("late", 1, 1)]);
            assert!(p[2].ms >= 0.3 && p[1].ms >= p[2].ms + 0.3 && p[0].ms >= p[1].ms);
            assert!((p[1].own_ms + p[2].ms - p[1].ms).abs() < 0.01);
        }
    }
    #[test]
    fn unwatched_threads_measure_nothing() {
        std::thread::spawn(|| {
            part!("nobody");
            assert!(!watching());
            assert_eq!(end(), []);
        })
        .join()
        .unwrap();
    }
    #[test]
    fn a_part_from_the_last_frame_closes_nothing() {
        begin(Clock::Wall);
        let old = enter("old");
        end();
        begin(Clock::Wall);
        let new = enter("new");
        drop(old);
        spin(200);
        drop(new);
        let p = end();
        assert!(p[1].name == "new" && p[1].ms > 0.19, "{p:?}");
    }
    #[test]
    fn a_part_that_did_not_run_is_left_out() {
        begin(Clock::Wall);
        drop(enter("once"));
        end();
        begin(Clock::Wall);
        assert_eq!(end().len(), 1);
    }
}
