use super::{Link, Stage};
use crate::{
    scene::object::{DEPTH, Place},
    world::AttachTo,
};
use anyhow::{Result, ensure};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Simple {
    links: HashMap<u32, Link>,
    below: HashMap<u32, Vec<u32>>,
    tops: Vec<u32>,
}
impl Simple {
    pub(super) fn is_empty(&self) -> bool {
        self.links.is_empty()
    }
    pub(super) fn link(&self, id: u32) -> Link {
        self.links.get(&id).copied().unwrap_or_default()
    }
    pub(super) fn parent(&self, id: u32) -> Option<u32> {
        self.link(id).parent
    }
    pub(super) fn children(&self, id: u32) -> &[u32] {
        self.below.get(&id).map_or(&[], Vec::as_slice)
    }
    pub(super) fn above(&self, id: u32) -> impl Iterator<Item = u32> {
        std::iter::successors(self.parent(id), |up| self.parent(*up))
    }
    pub(super) fn stretch(&self, id: u32) -> Vec<u32> {
        let (mut all, mut open) = (vec![], vec![id]);
        while let Some(id) = open.pop() {
            all.push(id);
            open.extend(self.children(id).iter().rev());
        }
        all
    }
    pub(super) fn is_active(&self, id: u32) -> bool {
        self.link(id).active && self.above(id).all(|up| self.link(up).active)
    }
    pub(super) fn hang(&mut self, id: u32, parent: Option<u32>, local: Place, socket: AttachTo) -> Result<()> {
        if let Some(up) = parent {
            ensure!(up != id && !self.above(up).any(|a| a == id), "an object cannot hang below itself");
            let depth = 1 + self.above(up).count() + self.height(id);
            ensure!(depth <= DEPTH, "objects can hang below each other {DEPTH} levels deep, not {depth}");
        }
        let active = self.link(id).active;
        self.cut(id);
        self.links.insert(id, Link { parent, local, socket, active });
        if let Some(up) = parent {
            if !self.links.contains_key(&up) {
                self.links.insert(up, Link::default());
                self.tops.push(up);
            }
            self.below.entry(up).or_default().push(id);
        } else {
            self.tops.push(id);
        }
        Ok(())
    }
    pub(super) fn set_local(&mut self, id: u32, local: Place) {
        if let Some(link) = self.links.get_mut(&id) {
            link.local = local;
        }
    }
    pub(super) fn switch(&mut self, id: u32, on: bool) {
        if !self.links.contains_key(&id) {
            self.links.insert(id, Link::default());
            self.tops.push(id);
        }
        if let Some(link) = self.links.get_mut(&id) {
            link.active = on;
        }
    }
    pub(super) fn remove(&mut self, id: u32) -> Vec<u32> {
        let all = self.stretch(id);
        self.cut(id);
        for id in &all {
            self.links.remove(id);
            self.below.remove(id);
        }
        all
    }
    pub(super) fn settle(&mut self, stage: &mut dyn Stage) -> usize {
        let mut seen = 0;
        for top in self.tops.clone() {
            for id in self.stretch(top) {
                seen += 1;
                let link = self.link(id);
                let Some(up) = link.parent else { continue };
                let carrier = stage.socket(up, link.socket);
                if link.socket.is_root() && stage.is_free(id) {
                    self.set_local(id, stage.place(id).seen_from(carrier));
                } else {
                    stage.put(id, carrier.below(link.local));
                }
            }
        }
        seen
    }
    fn height(&self, id: u32) -> usize {
        1 + self.children(id).iter().map(|c| self.height(*c)).max().unwrap_or(0)
    }
    fn cut(&mut self, id: u32) {
        self.tops.retain(|top| *top != id);
        if let Some(up) = self.parent(id)
            && let Some(list) = self.below.get_mut(&up)
        {
            list.retain(|child| *child != id);
        }
    }
}
