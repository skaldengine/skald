use super::{F, Seen};
use crate::{
    net::stage::Name,
    scene::object::Place,
    world::{AttachTo, Link},
};
use glam::{Quat, Vec3};
use skald_net::share::Value;

const ROOT: u32 = 1023;
const LOOSE: u32 = 4;
const IDLE: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Home,
    Nowhere,
    Below(Name),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tie {
    pub way: Way,
    pub loose: bool,
    pub idle: bool,
    pub socket: AttachTo,
    local: Option<Place>,
}
impl Tie {
    pub fn of((link, follows): (Link, bool), home: Option<(Link, bool)>, name: impl Fn(u32) -> Option<Name>) -> Self {
        let (home, first) = home.unwrap_or_default();
        let same = link.parent == home.parent && link.socket == home.socket;
        let way = match link.parent {
            None if home.parent.is_none() => Way::Home,
            None => Way::Nowhere,
            Some(_) if same && (!follows || link.local == home.local) => Way::Home,
            Some(up) => name(up).map_or(Way::Nowhere, Way::Below),
        };
        let told = follows && way != Way::Nowhere;
        let free = !told && link.parent.is_some() && way != Way::Nowhere;
        let loose = free != (way == Way::Home && home.parent.is_some() && !first);
        let socket = if way == Way::Home || free { AttachTo::Fixed } else { link.socket };
        Self { way, loose, idle: !link.active, socket, local: told.then_some(link.local) }
    }
    pub fn follows(&self) -> bool {
        self.local.is_some()
    }
    pub fn place(&self, own: Place) -> Place {
        self.local.unwrap_or(own)
    }
    pub(super) fn spot(&self) -> Value {
        let way = match self.way {
            Way::Home => 0,
            Way::Nowhere => 1,
            Way::Below(Name::Net(_)) => 2,
            Way::Below(Name::Scene(_)) => 3,
        };
        let flag = |on: bool, bit: u32| if on { bit } else { 0 };
        let socket = match self.socket {
            AttachTo::Fixed => 0,
            AttachTo::Hand(k) => 1 + k as u32,
            AttachTo::Bone(k) => (3 + k as u32).min(ROOT - 1),
            AttachTo::Root => ROOT,
        };
        Value::Number(((way | flag(self.loose, LOOSE) | flag(self.idle, IDLE)) << 10 | socket) as f64)
    }
    pub(super) fn on(&self) -> Value {
        match self.way {
            Way::Below(Name::Net(n)) => Value::Number(n as f64),
            Way::Below(Name::Scene(n)) => Value::Number(n as i32 as f64),
            _ => Value::None,
        }
    }
    pub(super) fn local(&self) -> Option<Place> {
        self.local.filter(|_| self.way != Way::Home)
    }
}
impl Seen<'_> {
    fn first(&self, f: F) -> Option<Value> {
        let at = &self.mirror.plans[self.copy.plan].fields[self.parts[f as usize]?];
        Some(at.kind.unpack(&self.span.a[at.span()], &self.mirror.texts))
    }
    pub fn tie(&self) -> Option<Tie> {
        let (Value::Number(spot), Value::Number(on)) = (self.first(F::Spot)?, self.first(F::On)?) else { return None };
        let (code, socket) = (spot as u32 >> 10, spot as u32 & 1023);
        let way = match code & 3 {
            0 => Way::Home,
            1 => Way::Nowhere,
            2 => Way::Below(Name::Net(on as i32 as u16)),
            _ => Way::Below(Name::Scene(on as i32 as u32)),
        };
        let socket = match socket {
            0 => AttachTo::Fixed,
            k @ (1 | 2) => AttachTo::Hand(k as usize - 1),
            ROOT => AttachTo::Root,
            k => AttachTo::Bone(k as usize - 3),
        };
        Some(Tie { way, loose: code & LOOSE != 0, idle: code & IDLE != 0, socket, local: None })
    }
    pub fn local(&self, scale: Vec3) -> Option<Place> {
        let still = |f: F| {
            let at = &self.mirror.plans[self.copy.plan].fields[self.parts[f as usize]?];
            (self.span.a[at.span()] == self.span.b[at.span()]).then_some(())
        };
        let still = still(F::On).and_then(|()| still(F::Spot)).is_some();
        let get = |f: F| if still { self.get(f) } else { self.first(f) };
        let Value::Vector(pos) = get(F::Off)? else { return None };
        let rot = if let Value::Turn(q) = get(F::Twist)? { q } else { Quat::IDENTITY };
        let scale = if let Some(Value::Vector(s)) = get(F::Scale) { s } else { scale };
        Some(Place { pos, rot, scale })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::rules::Make;
    #[test]
    fn a_name_of_a_parent_survives_the_line() {
        let kind = F::On.kind(0.004, Make::Thing);
        let link = Link { parent: Some(9), ..Default::default() };
        for name in [Name::Net(0), Name::Net(65_534), Name::Scene(7), Name::Scene(1 << 31 | 5 << 20 | 77)] {
            let tie = Tie::of((link, true), None, |_| Some(name));
            let (mut c, mut texts) = (vec![0], Default::default());
            kind.pack(&tie.on(), &mut texts, &mut c).unwrap();
            let Value::Number(on) = kind.unpack(&c, &texts) else { panic!("{name:?}") };
            match name {
                Name::Net(n) => assert_eq!(on as i32 as u16, n),
                Name::Scene(n) => assert_eq!(on as i32 as u32, n),
            }
        }
    }
    #[test]
    fn what_hangs_as_in_the_file_says_nothing() {
        let home = Link { parent: Some(4), local: Place::at(Vec3::X), ..Default::default() };
        let blank = |t: Tie| t.spot() == Value::Number(0.0) && t.on() == Value::None && t.local().is_none();
        assert!(blank(Tie::of((home, true), Some((home, true)), |_| None)));
        assert!(blank(Tie::of((home, false), Some((home, false)), |_| None)));
        assert!(blank(Tie::of((Link::default(), false), None, |_| None)));
        let moved = Link { local: Place::at(Vec3::Y), ..home };
        assert!(!blank(Tie::of((moved, true), Some((home, true)), |_| Some(Name::Scene(4)))));
        assert!(blank(Tie::of((moved, false), Some((home, false)), |_| None)), "a body moves by itself");
        assert!(!blank(Tie::of((home, false), Some((home, true)), |_| None)), "it came loose");
        assert!(!blank(Tie::of((Link { active: false, ..home }, true), Some((home, true)), |_| None)));
        assert_eq!(Tie::of((Link::default(), false), Some((home, true)), |_| None).way, Way::Nowhere);
    }
}
