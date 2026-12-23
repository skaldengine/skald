//! Weite Wege: erst über die Inseln der Kacheln, dann nur dort genau. Kostet auch in großen Welten wenig.
use super::Scratch;
use crate::mesh::{Mesh, Spot, split};
use glam::Vec3;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};

impl Mesh {
    /// Welche Inseln irgendwie zusammenhängen: für jede die kleinste Nummer ihrer Gruppe
    pub(crate) fn connect(&self) -> Vec<u32> {
        let mut own: Vec<u32> = (0..self.isles).collect();
        fn root(own: &mut [u32], mut i: u32) -> u32 {
            while own[i as usize] != i {
                own[i as usize] = own[own[i as usize] as usize];
                i = own[i as usize];
            }
            i
        }
        for s in 0..self.slots.len() {
            for (a, b) in self.bridges(s) {
                let (a, b) = (root(&mut own, a), root(&mut own, b));
                own[a.max(b) as usize] = a.min(b);
            }
        }
        (0..self.isles).map(|i| root(&mut own, i)).collect()
    }
    /// Übergänge und Sprünge aus einer Kachel als Paare von Inseln
    fn bridges(&self, slot: usize) -> impl Iterator<Item = (u32, u32)> + '_ {
        let s = &self.slots[slot];
        let isle = move |p: u16| s.isle + s.tile.as_ref().map_or(0, |t| t.polys[p as usize].island as u32);
        let gates = s.gates.iter().map(move |g| (isle(g.poly), self.isle(g.to) as u32));
        gates.chain(s.hops.iter().map(move |h| (isle(h.jump.poly), self.isle(h.to) as u32)))
    }
    /// Kommt man irgendwie von hier nach dort? Sprünge zählen in beide Richtungen, Türen gelten als offen.
    pub fn joined(&self, a: Spot, b: Spot) -> bool {
        self.get(a.poly).is_some()
            && self.get(b.poly).is_some()
            && self.parts[self.isle(a.poly)] == self.parts[self.isle(b.poly)]
    }
    /// Inseln auf dem groben Weg und ihre Nachbarn markieren. `false`: Es gibt keinen.
    pub(super) fn route(&self, s: &mut Scratch, from: Spot, to: Spot) -> bool {
        let size = self.raster.size();
        let middle = |slot: usize| {
            let t = self.tile_of(slot);
            Vec3::new((t.0 as f32 + 0.5) * size, 0.0, (t.1 as f32 + 0.5) * size)
        };
        let (first, last) = (self.isle(from.poly) as u32, self.isle(to.poly) as u32);
        // Insel → Kosten, Vorgänger, Kachel
        let mut seen: BTreeMap<u32, (u32, u32, usize)> = BTreeMap::new();
        let mut open = BinaryHeap::new();
        let goal = middle(split(to.poly).0);
        let rest = |slot: usize| (crate::flat(middle(slot) - goal).length() * 10.0) as u32;
        let start = split(from.poly).0;
        seen.insert(first, (0, first, start));
        open.push(Reverse((rest(start), 0, first)));
        while let Some(Reverse((_, cost, isle))) = open.pop() {
            if isle == last {
                break;
            }
            let (c, _, slot) = seen[&isle];
            if cost > c {
                continue;
            }
            let sl = &self.slots[slot];
            let mine = |p: u16| sl.isle + sl.tile.as_ref().map_or(0, |t| t.polys[p as usize].island as u32) == isle;
            let gates = sl.gates.iter().filter(|g| mine(g.poly)).map(|g| (g.to, 0));
            let hops = sl.hops.iter().filter(|h| mine(h.jump.poly)).map(|h| (h.to, 40));
            for (r, extra) in gates.chain(hops) {
                let (n, m) = (self.isle(r) as u32, split(r).0);
                let c = cost + extra + 1 + (crate::flat(middle(m) - middle(slot)).length() * 10.0) as u32;
                if seen.get(&n).is_none_or(|e| c < e.0) {
                    seen.insert(n, (c, isle, m));
                    open.push(Reverse((c + rest(m), c, n)));
                }
            }
        }
        if !seen.contains_key(&last) {
            return false;
        }
        s.isle_stamp += 1;
        s.isle.resize(s.isle.len().max(self.isles as usize), 0);
        let mut i = last;
        loop {
            let (_, back, slot) = seen[&i];
            // Auch alles in den acht Kacheln daneben, sonst schneidet der Weg keine Ecke ab
            let t = self.tile_of(slot);
            for (dx, dz) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
                if let Some(m) = self.slot((t.0 + dx, t.1 + dz)) {
                    let from = self.slots[m].isle;
                    let n = self.slots[m].tile.as_ref().map_or(0, |t| t.islands as u32);
                    (from..from + n).for_each(|k| s.isle[k as usize] = s.isle_stamp);
                }
            }
            if i == back {
                return true;
            }
            i = back;
        }
    }
}
