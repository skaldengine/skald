use super::{Stage, Tree, simple::Simple};
use crate::{scene::object::Place, world::AttachTo};
use glam::{Quat, Vec3};

const MANY: u32 = 60;

#[derive(Clone, Default)]
struct Field {
    places: Vec<Place>,
    free: Vec<bool>,
}
impl Stage for Field {
    fn place(&self, id: u32) -> Place {
        self.places[id as usize]
    }
    fn put(&mut self, id: u32, place: Place) {
        self.places[id as usize] = place;
    }
    fn is_free(&self, id: u32) -> bool {
        self.free[id as usize]
    }
    fn socket(&self, id: u32, socket: AttachTo) -> Place {
        let aside = match socket {
            AttachTo::Root | AttachTo::Fixed => return self.place(id),
            AttachTo::Hand(k) => k as f32 + 0.3,
            AttachTo::Bone(k) => k as f32 * 0.7 - 5.0,
        };
        self.place(id).below(Place::at(Vec3::X * aside))
    }
}
struct Dice(u64);
impl Dice {
    fn below(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % n as u64) as u32
    }
    fn one(&mut self) -> f32 {
        self.below(20_001) as f32 / 10_000.0 - 1.0
    }
    fn id(&mut self) -> u32 {
        self.below(MANY)
    }
    fn place(&mut self) -> Place {
        let axis = Vec3::new(self.one(), self.one(), 1.5).normalize();
        Place {
            pos: Vec3::new(self.one(), self.one(), self.one()) * 9.0,
            rot: Quat::from_axis_angle(axis, self.one() * 3.0),
            scale: Vec3::splat(1.0 + self.one() * 0.4),
        }
    }
    fn socket(&mut self) -> AttachTo {
        match self.below(8) {
            0 => AttachTo::Hand(1),
            1 => AttachTo::Bone(3),
            2 => AttachTo::Fixed,
            _ => AttachTo::Root,
        }
    }
}
fn bits(p: Place) -> Vec<u32> {
    let all = [&p.pos.to_array()[..], &p.rot.to_array(), &p.scale.to_array()].concat();
    all.into_iter().map(f32::to_bits).collect()
}
fn change(dice: &mut Dice, (slow, a): (&mut Simple, &mut Field), (fast, b): (&mut Tree, &mut Field)) {
    let id = dice.id();
    match dice.below(10) {
        0..=2 => {
            let place = dice.place();
            a.put(id, place);
            b.put(id, place);
            fast.touch(id);
        }
        3..=5 => {
            let (up, local, socket) = (dice.id(), dice.place(), dice.socket());
            let was = slow.hang(id, Some(up), local, socket).map_err(|e| e.to_string());
            assert_eq!(was, fast.hang(id, Some(up), local, socket).map_err(|e| e.to_string()));
        }
        6 => {
            let local = dice.place();
            slow.hang(id, None, local, AttachTo::Root).unwrap();
            fast.hang(id, None, local, AttachTo::Root).unwrap();
        }
        7 => {
            let local = dice.place();
            slow.set_local(id, local);
            fast.set_local(id, local);
        }
        8 => {
            let on = dice.below(2) == 0;
            slow.switch(id, on);
            fast.switch(id, on);
        }
        _ if dice.below(3) == 0 => assert_eq!(slow.remove(id), fast.remove(id)),
        _ => {
            let free = !a.free[id as usize];
            (a.free[id as usize], b.free[id as usize]) = (free, free);
            fast.touch(id);
        }
    }
}
fn compare(slow: &Simple, fast: &Tree) {
    for id in 0..MANY {
        assert_eq!(slow.parent(id), fast.parent(id), "parent of {id}");
        assert_eq!(slow.children(id), fast.children(id), "children of {id}");
        assert_eq!(slow.above(id).collect::<Vec<_>>(), fast.above(id).collect::<Vec<_>>(), "above {id}");
        assert_eq!(slow.stretch(id), fast.stretch(id), "stretch of {id}");
        assert_eq!(slow.is_active(id), fast.is_active(id), "{id} is active");
    }
}
fn run(seed: u64) -> Vec<Vec<u32>> {
    let mut dice = Dice(seed);
    let places: Vec<Place> = (0..MANY).map(|_| dice.place()).collect();
    let mut a = Field { places, free: vec![false; MANY as usize] };
    let mut b = a.clone();
    let (mut slow, mut fast, mut all) = (Simple::default(), Tree::default(), vec![]);
    for step in 0..500 {
        for _ in 0..1 + dice.below(5) {
            change(&mut dice, (&mut slow, &mut a), (&mut fast, &mut b));
        }
        compare(&slow, &fast);
        slow.settle(&mut a);
        fast.settle(&mut b);
        compare(&slow, &fast);
        for id in 0..MANY {
            let (was, is) = (bits(a.place(id)), bits(b.place(id)));
            assert_eq!(was, is, "place of {id} in step {step} with {seed}");
            if slow.parent(id).is_some() {
                let (was, is) = (slow.link(id), fast.link(id));
                assert_eq!(bits(was.local), bits(is.local), "local of {id} in step {step} with {seed}");
                assert_eq!((was.socket, was.active), (is.socket, is.active));
            }
            all.push(is);
        }
        assert_eq!(fast.settle(&mut b), 0);
        if dice.below(20) == 0 {
            fast = fast.clone();
        }
    }
    for id in 0..MANY {
        assert_eq!(slow.remove(id), fast.remove(id));
    }
    assert!(slow.is_empty() && fast.is_empty());
    all
}

#[test]
fn the_fast_tree_equals_the_simple_one_after_every_step() {
    for seed in 1..=12 {
        run(seed);
    }
}
#[test]
fn the_same_moves_give_the_same_bits() {
    let (one, two) = (run(77), run(77));
    assert!(one == two);
}
