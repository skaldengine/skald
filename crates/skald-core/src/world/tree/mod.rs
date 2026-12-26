mod order;
mod settle;
mod world;

#[cfg(test)]
mod counts;
#[cfg(test)]
mod equal;
#[cfg(test)]
mod living;
#[cfg(test)]
mod simple;
#[cfg(test)]
mod tests;

pub(crate) use settle::Stage;
pub(super) use settle::{Seat, Stood};

use super::AttachTo;
use crate::scene::object::{DEPTH, Place};
use anyhow::{Result, ensure};
use order::Ids;

const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub parent: Option<u32>,
    pub local: Place,
    pub socket: AttachTo,
    pub active: bool,
}
impl Default for Link {
    fn default() -> Self {
        Self { parent: None, local: Place::default(), socket: AttachTo::Root, active: true }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bond {
    pub linked: bool,
    pub parent: Option<u32>,
    pub off: bool,
    pub veiled: bool,
}

#[derive(Clone, Copy)]
struct Node {
    id: u32,
    parent: u32,
    end: u32,
    depth: u8,
    active: bool,
    off: bool,
    veils: bool,
    socket: AttachTo,
    local: Place,
}
impl Node {
    fn up(&self) -> Option<u32> {
        (self.parent != NONE).then_some(self.parent)
    }
}

#[derive(Clone, Default)]
pub struct Tree {
    nodes: Vec<Node>,
    slot: Ids<u32>,
    below: Ids<Vec<u32>>,
    loose: Vec<u32>,
    touched: Vec<u32>,
    open: Vec<(u32, u8)>,
    hands: Vec<u32>,
    gaps: usize,
    changes: u64,
}
impl Tree {
    pub fn is_empty(&self) -> bool {
        self.slot.is_empty()
    }
    pub fn has(&self, id: u32) -> bool {
        self.slot.contains_key(&id)
    }
    pub fn link(&self, id: u32) -> Link {
        self.node(id).map_or_else(Link::default, |n| Link {
            parent: n.up(),
            local: n.local,
            socket: n.socket,
            active: n.active,
        })
    }
    pub fn parent(&self, id: u32) -> Option<u32> {
        self.node(id)?.up()
    }
    pub fn children(&self, id: u32) -> &[u32] {
        self.below.get(&id).map_or(&[], Vec::as_slice)
    }
    pub fn above(&self, id: u32) -> impl Iterator<Item = u32> {
        std::iter::successors(self.parent(id), |up| self.parent(*up))
    }
    pub fn stretch(&self, id: u32) -> Vec<u32> {
        let Some(at) = self.slot.get(&id).map(|at| *at as usize) else { return vec![id] };
        if self.loose.is_empty() {
            let all = &self.nodes[at..self.nodes[at].end as usize];
            return all.iter().map(|n| n.id).filter(|id| *id != NONE).collect();
        }
        let (mut all, mut open) = (vec![], vec![id]);
        while let Some(id) = open.pop() {
            all.push(id);
            open.extend(self.children(id).iter().rev());
        }
        all
    }
    pub fn is_active(&self, id: u32) -> bool {
        self.link(id).active && self.above(id).all(|up| self.link(up).active)
    }
    pub(super) fn changes(&self) -> u64 {
        self.changes
    }
    pub(crate) fn hands(&self) -> &[u32] {
        &self.hands
    }
    pub fn hang(&mut self, id: u32, parent: Option<u32>, local: Place, socket: AttachTo) -> Result<()> {
        if let Some(up) = parent {
            ensure!(up != id && !self.above(up).any(|a| a == id), "an object cannot hang below itself");
            let depth = 1 + self.above(up).count() + self.height(id);
            ensure!(depth <= DEPTH, "objects can hang below each other {DEPTH} levels deep, not {depth}");
        }
        let (known, was) = (self.has(id), self.parent(id));
        self.cut(id);
        if let Some(up) = parent {
            self.enter(up);
        }
        match parent.filter(|up| !known && self.is_last(*up)) {
            Some(up) => self.append(id, up),
            None => {
                self.enter(id);
                if parent.is_some() || was.is_some() {
                    self.loose.push(id);
                }
            }
        }
        if let Some(n) = self.node_mut(id) {
            (n.parent, n.local, n.socket) = (parent.unwrap_or(NONE), local, socket);
        }
        if let Some(up) = parent {
            self.below.entry(up).or_default().push(id);
        }
        self.touched.push(id);
        self.changes += 1;
        Ok(())
    }
    pub(super) fn refit(&mut self, id: u32, local: Place, socket: AttachTo) {
        if let Some(n) = self.node_mut(id) {
            (n.local, n.socket) = (local, socket);
            self.touched.push(id);
            self.changes += 1;
        }
    }
    pub fn set_local(&mut self, id: u32, local: Place) {
        self.refit(id, local, self.link(id).socket);
    }
    pub fn switch(&mut self, id: u32, on: bool) {
        if on && !self.has(id) {
            return;
        }
        self.enter(id);
        if let Some(n) = self.node_mut(id) {
            n.active = on;
        }
        self.touched.push(id);
        self.changes += 1;
    }
    pub(super) fn is_idle(&self) -> bool {
        self.slot.is_empty() && self.touched.is_empty()
    }
    pub fn touch(&mut self, id: u32) {
        self.touched.push(id);
    }
    pub fn remove(&mut self, id: u32) -> Vec<u32> {
        let all = self.stretch(id);
        let Some(at) = self.slot.get(&id).map(|at| *at as usize) else { return all };
        let last = self.is_last(id);
        if last && let Some(up) = self.parent(id) {
            self.widen(up, at as u32);
        }
        self.cut(id);
        for id in &all {
            self.drop_node(*id);
        }
        if last {
            self.gaps -= self.nodes.len() - at;
            self.nodes.truncate(at);
        }
        self.changes += 1;
        all
    }
    fn node(&self, id: u32) -> Option<&Node> {
        self.slot.get(&id).map(|at| &self.nodes[*at as usize])
    }
    fn node_mut(&mut self, id: u32) -> Option<&mut Node> {
        self.slot.get(&id).map(|at| &mut self.nodes[*at as usize])
    }
    fn height(&self, id: u32) -> usize {
        1 + self.children(id).iter().map(|c| self.height(*c)).max().unwrap_or(0)
    }
    fn cut(&mut self, id: u32) {
        let Some(up) = self.parent(id) else { return };
        let Some(list) = self.below.get_mut(&up) else { return };
        list.retain(|child| *child != id);
        if list.is_empty() {
            self.touched.push(up);
        }
    }
}
