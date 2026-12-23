//! Wege suchen, ohne dass die Szene ein Netz dafür braucht: ein Raster, dessen Kanten die Figur selbst abgeht
//! (`World::stride`). Es wächst nur dort, wo gesucht wird.
use glam::Vec3;
use skald_core::world::World;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

/// Kante einer Zelle in Metern
pub const CELL: f32 = 0.5;
/// Höhe, in der zwei Böden übereinander als verschieden gelten
const FLOOR: f32 = 1.0;
/// So lange gilt ein Stück Weg, danach wird neu nachgesehen: Türen und Brücken bewegen sich
const FRESH: f32 = 40.0;
/// Mehr Zellen sucht niemand ab
const MOST: usize = 12_000;
/// So lange gilt ein vergeblich abgesuchtes Gebiet, wenn das Ziel stillsteht
const SURE: f32 = 12.0;

pub type Key = (i32, i32, i32);
pub fn key(p: Vec3) -> Key {
    ((p.x / CELL).round() as i32, (p.z / CELL).round() as i32, (p.y / FLOOR).round() as i32)
}
struct Node {
    at: Vec3,
    seen: f32,
    next: Vec<(Key, f32, f32)>,
}
#[derive(Default)]
pub struct Way {
    nodes: HashMap<Key, Node>,
    /// Kanten, an denen er wirklich hängen blieb, und bis wann er sie meidet
    shut: HashMap<(Key, Key), f32>,
    /// Zuletzt vergeblich gesucht: Ziel, Zeit, alles was erreichbar war
    dead: Option<(Vec3, f32, HashSet<Key>)>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// Es geht bis zum Ziel
    There,
    /// Alles Erreichbare abgesucht, das Ziel ist nicht dabei
    Closed,
    /// Zu groß zum Absuchen
    Unknown,
}
pub struct Path {
    pub points: Vec<Vec3>,
    pub end: End,
}
/// Wer sucht: Figur, Uhr und der tiefste Sprung, den er freiwillig macht
#[derive(Clone, Copy)]
pub struct Walker {
    pub id: u32,
    pub t: f32,
    pub drop: f32,
}

impl Way {
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.shut.clear();
        self.dead = None;
    }
    /// Von `a` nach `b` ging es nicht, obwohl es so aussah
    pub fn shut(&mut self, a: Vec3, b: Vec3, until: f32) {
        self.shut.insert((key(a), key(b)), until);
    }
    fn next(&mut self, w: &World, who: Walker, k: Key, at: Vec3) -> &[(Key, f32, f32)] {
        let old = self.nodes.get(&k).is_none_or(|n| n.next.is_empty() || who.t - n.seen > FRESH);
        if old {
            let mut next = Vec::with_capacity(8);
            for (x, z) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] {
                let to = Vec3::new((k.0 + x) as f32 * CELL, at.y, (k.1 + z) as f32 * CELL);
                let Some(p) = w.stride(who.id, at, to) else { continue };
                let (n, deep) = (key(p), (at.y - p.y).max(0.0));
                if n == k {
                    continue;
                }
                self.nodes.entry(n).or_insert(Node { at: p, seen: who.t, next: vec![] });
                let far = Vec3::new(p.x - at.x, 0.0, p.z - at.z).length();
                next.push((n, far + if deep > 0.4 { deep * 3.0 } else { 0.0 }, deep));
            }
            self.nodes.insert(k, Node { at, seen: who.t, next });
        }
        &self.nodes[&k].next
    }
    /// Kürzester Weg zur ersten Stelle, die `goal` gefällt. `toward`: Ort, auf den er zugeht, `None` = in alle Richtungen
    pub fn find(
        &mut self,
        w: &World,
        who: Walker,
        from: Vec3,
        toward: Option<Vec3>,
        goal: impl Fn(Key, Vec3) -> bool,
    ) -> Path {
        let left = |p: Vec3| toward.map_or(0.0, |t| Vec3::new(t.x - p.x, 0.0, t.z - p.z).length());
        let start = key(from);
        // Er steht selten genau in der Mitte. Entfernen darf man die Zelle nicht, andere zeigen auf sie
        self.nodes.insert(start, Node { at: from, seen: who.t, next: vec![] });
        // Kosten bis hier, Vorgänger. Der Haufen ordnet nach Kosten und bei Gleichstand nach der Reihenfolge
        let mut best: HashMap<Key, (f32, Key)> = HashMap::from([(start, (0.0, start))]);
        let mut done: HashMap<Key, Vec3> = HashMap::new();
        let mut open = BinaryHeap::from([(Reverse((left(from) * 1000.0) as u64), Reverse(0u32), start)]);
        let (mut n, mut near) = (0u32, (left(from), start));
        while let Some((_, _, k)) = open.pop() {
            if done.contains_key(&k) {
                continue;
            }
            let at = if k == start { from } else { self.nodes[&k].at };
            done.insert(k, at);
            if left(at) < near.0 {
                near = (left(at), k);
            }
            if goal(k, at) {
                return Path { points: trace(&best, &done, k), end: End::There };
            }
            if done.len() >= MOST {
                return Path { points: trace(&best, &done, near.1), end: End::Unknown };
            }
            let g = best[&k].0;
            let next = self.next(w, who, k, at).to_vec();
            for (to, cost, deep) in next {
                let shut = self.shut.get(&(k, to)).is_some_and(|t| *t > who.t);
                if shut || deep > who.drop || done.contains_key(&to) {
                    continue;
                }
                let c = g + cost;
                if best.get(&to).is_none_or(|b| c < b.0 - 1e-4) {
                    best.insert(to, (c, k));
                    n += 1;
                    let f = ((c + left(self.nodes[&to].at)) * 1000.0) as u64;
                    open.push((Reverse(f), Reverse(n), to));
                }
            }
        }
        let points = trace(&best, &done, near.1);
        if let Some(t) = toward {
            self.dead = Some((t, who.t, done.into_keys().collect()));
        }
        Path { points, end: End::Closed }
    }
    /// Zu einem Ort, höchstens `radius` Meter davon entfernt
    pub fn to(&mut self, w: &World, who: Walker, from: Vec3, goal: Vec3, radius: f32) -> Path {
        let r = radius.max(CELL);
        let known = |d: &(Vec3, f32, HashSet<Key>)| {
            d.0.distance(goal) < 0.1 && who.t - d.1 < SURE && who.t >= d.1 && d.2.contains(&key(from))
        };
        if self.dead.as_ref().is_some_and(known) {
            return Path { points: vec![from], end: End::Closed };
        }
        self.find(w, who, from, Some(goal), |_, p| {
            Vec3::new(goal.x - p.x, 0.0, goal.z - p.z).length() < r && (goal.y - p.y).abs() < 2.2
        })
    }
}
fn trace(best: &HashMap<Key, (f32, Key)>, at: &HashMap<Key, Vec3>, to: Key) -> Vec<Vec3> {
    let mut v = vec![at[&to]];
    let mut k = to;
    while best[&k].1 != k {
        k = best[&k].1;
        v.push(at[&k]);
    }
    v.reverse();
    v
}
