use super::{NONE, Node, Tree};
use crate::{
    scene::object::{DEPTH, Place},
    world::AttachTo,
};
use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

const FEW: usize = 64;

pub(super) type Ids<T> = HashMap<u32, T, BuildHasherDefault<Mix>>;

#[derive(Default)]
pub struct Mix(u64);
impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u32(*b as u32));
    }
    fn write_u32(&mut self, n: u32) {
        self.0 = (self.0 ^ n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

impl Tree {
    pub(super) fn enter(&mut self, id: u32) {
        if !self.has(id) {
            self.push(id, NONE, 0);
            self.touched.push(id);
        }
    }
    pub(super) fn append(&mut self, id: u32, up: u32) {
        let depth = self.node(up).map_or(0, |n| n.depth + 1);
        self.push(id, up, depth);
        self.widen(up, self.nodes.len() as u32);
    }
    pub(super) fn is_last(&self, id: u32) -> bool {
        self.loose.is_empty() && self.node(id).is_some_and(|n| n.end as usize == self.nodes.len())
    }
    pub(super) fn widen(&mut self, from: u32, end: u32) {
        let mut next = Some(from);
        while let Some(n) = next.and_then(|id| self.node_mut(id)) {
            n.end = end;
            next = n.up();
        }
    }
    pub(super) fn drop_node(&mut self, id: u32) {
        if let Some(at) = self.slot.remove(&id) {
            self.nodes[at as usize].id = NONE;
            self.gaps += 1;
        }
        self.below.remove(&id);
    }
    pub(super) fn order(&mut self) {
        let first = self.nodes.len();
        let mut loose = std::mem::take(&mut self.loose);
        for id in loose.drain(..) {
            if self.slot.get(&id).is_some_and(|at| (*at as usize) < first) {
                let top = self.above(id).last().unwrap_or(id);
                self.lay_out(top);
            }
        }
        self.loose = loose;
        if self.gaps > FEW && self.gaps * 2 > self.nodes.len() {
            self.close_gaps();
        }
    }
    fn push(&mut self, id: u32, parent: u32, depth: u8) {
        let at = self.nodes.len() as u32;
        self.slot.insert(id, at);
        self.nodes.push(Node {
            id,
            parent,
            end: at + 1,
            depth,
            active: true,
            off: false,
            veils: false,
            socket: AttachTo::Root,
            local: Place::default(),
        });
    }
    fn lay_out(&mut self, top: u32) {
        let first = self.nodes.len();
        self.open.push((top, 0));
        while let Some((id, depth)) = self.open.pop() {
            let at = self.nodes.len() as u32;
            let Some(slot) = self.slot.get_mut(&id) else { continue };
            let old = std::mem::replace(slot, at) as usize;
            self.nodes.push(Node { depth, ..self.nodes[old] });
            self.nodes[old].id = NONE;
            self.gaps += 1;
            if let Some(all) = self.below.get(&id) {
                self.open.extend(all.iter().rev().map(|child| (*child, depth + 1)));
            }
        }
        self.find_ends(first);
    }
    fn close_gaps(&mut self) {
        self.nodes.retain(|n| n.id != NONE);
        for (at, n) in self.nodes.iter().enumerate() {
            self.slot.insert(n.id, at as u32);
        }
        self.gaps = 0;
        self.find_ends(0);
    }
    fn find_ends(&mut self, first: usize) {
        let (mut way, mut open) = ([0; DEPTH], 0);
        for at in first..=self.nodes.len() {
            let depth = self.nodes.get(at).map_or(0, |n| n.depth as usize);
            while open > depth {
                open -= 1;
                self.nodes[way[open]].end = at as u32;
            }
            if at < self.nodes.len() {
                way[depth] = at;
                open = depth + 1;
            }
        }
    }
}
