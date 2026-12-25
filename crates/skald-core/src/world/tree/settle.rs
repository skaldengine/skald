use super::{Bond, NONE, Tree};
use crate::{
    scene::object::{DEPTH, Place},
    world::AttachTo,
};

pub struct Seat {
    pub carrier: Option<Place>,
    pub local: Place,
    pub fixed: bool,
    pub bond: Bond,
}
pub struct Stood {
    pub place: Place,
    pub local: Place,
    pub visible: bool,
}

pub trait Stage {
    fn place(&self, id: u32) -> Place;
    fn put(&mut self, id: u32, place: Place);
    fn is_free(&self, id: u32) -> bool;
    fn socket(&self, id: u32, socket: AttachTo) -> Place;
    fn stand(&mut self, id: u32, seat: &Seat) -> Stood {
        let own = || self.place(id);
        let (place, local) = match seat.carrier {
            None => (own(), seat.local),
            Some(c) if !seat.fixed && self.is_free(id) => (own(), own().seen_from(c)),
            Some(c) => (c.below(seat.local), seat.local),
        };
        if seat.carrier.is_some() {
            self.put(id, place);
        }
        Stood { place, local, visible: true }
    }
}

#[derive(Clone, Copy, Default)]
struct Step {
    place: Place,
    off: bool,
    veils: bool,
}

impl Tree {
    pub fn settle<S: Stage + ?Sized>(&mut self, stage: &mut S) -> usize {
        self.hands.clear();
        if self.touched.is_empty() {
            return 0;
        }
        self.order();
        let mut todo = std::mem::take(&mut self.touched);
        todo.iter_mut().for_each(|id| *id = self.slot.get(id).copied().unwrap_or(NONE));
        todo.sort_unstable();
        let mut way = [Step::default(); DEPTH];
        let (mut seen, mut done) = (0, 0);
        for at in todo.iter().copied().take_while(|at| *at != NONE) {
            if at >= done {
                done = self.nodes[at as usize].end;
                seen += self.pass(at as usize..done as usize, &mut way, stage);
            }
        }
        todo.clear();
        self.touched = todo;
        seen
    }
    fn pass<S: Stage + ?Sized>(
        &mut self,
        all: std::ops::Range<usize>,
        way: &mut [Step; DEPTH],
        stage: &mut S,
    ) -> usize {
        let first = self.nodes[all.start];
        if let Some(up) = first.up().and_then(|up| self.node(up)) {
            way[up.depth as usize] = Step { place: stage.place(up.id), off: up.off, veils: up.veils };
        }
        let mut seen = 0;
        for at in all {
            let n = &mut self.nodes[at];
            if n.id == NONE {
                continue;
            }
            seen += 1;
            let depth = n.depth as usize;
            let up = depth.checked_sub(1).map(|d| way[d]);
            let carrier = up.map(|up| if n.socket.on_bone() { stage.socket(n.parent, n.socket) } else { up.place });
            n.off = !n.active || up.is_some_and(|up| up.off);
            let veiled = up.is_some_and(|up| up.veils);
            let lone = depth == 0 && n.active && self.below.get(&n.id).is_none_or(Vec::is_empty);
            let bond = Bond { linked: !lone, parent: n.up(), off: n.off, veiled };
            let stood = stage.stand(n.id, &Seat { carrier, local: n.local, fixed: !n.socket.is_root(), bond });
            n.local = stood.local;
            n.veils = veiled || !stood.visible;
            way[depth] = Step { place: stood.place, off: n.off, veils: n.veils };
            if matches!(n.socket, AttachTo::Hand(_)) {
                self.hands.push(n.id);
            }
            if lone {
                let id = n.id;
                self.drop_node(id);
            }
        }
        seen
    }
}
