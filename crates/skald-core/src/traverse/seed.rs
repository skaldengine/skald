//! Stand der Fortbewegung in wenigen Zahlen: genug, um beim Mitspieler dort weiterzumachen, wo die Figur beim Server ist.
//! Griffe stehen nicht darin. Wer im selben Zustand war, behält seine, sonst greifen Hände und Füße neu.
use super::{
    Mode, Travel, clips,
    ctx::{Ctx, Me},
    hang::Hang,
    holds::Plane,
    ledge::Lip,
    rope::Swing,
    rungs::Rungs,
    squeeze::Squeeze,
    swim::Swim,
    wall::Wall,
    way::{Then, Way},
};
use crate::world::World;
use glam::Vec3;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Seed {
    /// Zustand, 0 = auf eigenen Füßen
    pub tag: u8,
    /// Ding, an dem sie hängt, 0 = Gelände
    pub on: u32,
    pub at: Vec<f32>,
}
const FOOT: u8 = 0;
const HANG: u8 = 1;
const WALL: u8 = 2;
const LADDER: u8 = 3;
const ROPE: u8 = 4;
const SWIM: u8 = 5;
const DIVE: u8 = 6;
const SQUEEZE: u8 = 7;
const WAY: u8 = 8;
const MODES: [&str; 8] = ["foot", "hang", "climb", "ladder", "rope", "swim", "dive", "squeeze"];
/// Wege und ihre Haltung
const WAYS: [(&str, &str); 12] = [
    ("vault", "tr_vault"),
    ("step_up", "tr_mantle"),
    ("mantle", "tr_mantle"),
    ("climb_up", "tr_mantle"),
    ("climb_out", "tr_mantle"),
    ("climb_on", "tr_mantle"),
    ("rope_on", "tr_mantle"),
    ("let_down", "tr_mantle"),
    ("leap", "tr_leap"),
    ("reach_up", "tr_leap"),
    ("drop_to", "tr_leap"),
    ("catch", "tr_leap"),
];
impl Seed {
    /// So viele Zustände gibt es, und mehr Zahlen braucht keiner
    pub const TAGS: u8 = WAY + WAYS.len() as u8;
    pub const MOST: usize = 16;
}
/// So weit darf ein Weg anderswo enden und ist doch derselbe, Meter
const NEAR: f32 = 0.25;

/// Zahlen der Reihe nach
#[derive(Default)]
struct Out(Vec<f32>);
impl Out {
    fn one(mut self, v: f32) -> Self {
        self.0.push(v);
        self
    }
    fn three(mut self, v: Vec3) -> Self {
        self.0.extend(v.to_array());
        self
    }
}
struct In<'a>(&'a [f32]);
impl In<'_> {
    fn one(&mut self) -> f32 {
        let Some((v, rest)) = self.0.split_first() else { return 0.0 };
        self.0 = rest;
        *v
    }
    fn three(&mut self) -> Vec3 {
        Vec3::new(self.one(), self.one(), self.one())
    }
}

impl Travel {
    pub(crate) fn tag(&self) -> u8 {
        match &self.mode {
            Mode::Foot => FOOT,
            Mode::Way(w) => WAY + WAYS.iter().position(|n| n.0 == w.name).unwrap_or(1) as u8,
            Mode::Hang(_) => HANG,
            Mode::Wall(_) => WALL,
            Mode::Ladder(_) => LADDER,
            Mode::Rope(_) => ROPE,
            Mode::Swim(s) if s.under => DIVE,
            Mode::Swim(_) => SWIM,
            Mode::Squeeze(_) => SQUEEZE,
        }
    }
    /// Was ein Skript über sie erfährt. `far`: Zustand, den nur der Server kennt
    pub(crate) fn doing(&self, far: u8) -> &'static str {
        match far {
            FOOT => self.mode.name(),
            f if f < WAY => MODES[f as usize],
            f => WAYS.get((f - WAY) as usize).map_or("mantle", |w| w.0),
        }
    }
    pub(crate) fn seed(&self) -> Seed {
        let o = Out::default();
        let (on, o) = match &self.mode {
            Mode::Foot => {
                let (fly, top) = (self.flight, self.top);
                let calm = self.cool <= 0.0 && self.push == 0.0 && fly.is_none() && top.is_none();
                let all = |o: Out| {
                    let o = o.one(self.cool.max(0.0)).one(self.push);
                    let o = o.one(f32::from(fly.is_some())).three(fly.unwrap_or_default());
                    o.one(f32::from(top.is_some())).one(top.unwrap_or_default())
                };
                (0, if calm { o } else { all(o) })
            }
            Mode::Way(w) => {
                let end = w.stops.last().map_or(Vec3::ZERO, |s| s.pos);
                let o = o.one(w.t).one(w.len() - w.t).three(end).one(w.yaw[1]);
                match &w.then {
                    Then::Walk(v) => (w.on, o.one(0.0).three(*v)),
                    Then::Fall(v) => (w.on, o.one(1.0).three(*v)),
                    Then::Hang(l) => (l.id, o.one(2.0).three(l.n).three(l.p)),
                    Then::Ladder(id, h) => (*id, o.one(3.0).one(*h)),
                    Then::Rope(id, at) => (*id, o.one(4.0).one(*at)),
                }
            }
            Mode::Hang(h) => (h.lip.id, o.three(h.lip.p).three(h.lip.n).one(h.v).one(h.t)),
            Mode::Wall(w) => (w.id, o.three(w.plane.p).three(w.plane.n).three(w.v).three(w.vel).one(w.t)),
            Mode::Ladder(r) => (r.id, o.one(r.h).one(r.v).one(r.t)),
            Mode::Rope(r) => {
                let (t, all) = r.throw.unwrap_or((0.0, 0.0));
                (r.id, o.one(r.s).three(r.hand).three(r.v).one(r.t).one(r.reel).one(t).one(all))
            }
            Mode::Swim(s) => (0, o.three(s.v).one(s.pitch).one(s.roll).one(s.t).one(s.below)),
            Mode::Squeeze(q) => (0, o.three(q.dir).three(q.n).one(q.v).one(q.t)),
        };
        Seed { tag: self.tag(), on, at: o.0 }
    }
    /// Diesen Stand annehmen. `false`: Woran sie hängt, gibt es hier nicht
    fn resume(&mut self, s: &Seed, me: &Me, cx: &Ctx) -> bool {
        let mut n = In(&s.at);
        if self.tag() != s.tag {
            self.bare();
            self.push = 0.0;
        }
        let mode = match s.tag {
            FOOT => {
                (self.cool, self.push) = (n.one(), n.one());
                let (flies, v) = (n.one(), n.three());
                let (high, top) = (n.one(), n.one());
                (self.flight, self.top) = ((flies > 0.5).then_some(v), (high > 0.5).then_some(top));
                Some(Mode::Foot)
            }
            HANG => {
                let lip = Lip { p: n.three(), n: n.three().normalize_or(Vec3::Z), id: s.on };
                let mut h = if let Mode::Hang(h) = &self.mode { h.clone() } else { Hang::new(lip) };
                let by = lip.p - h.lip.p;
                h.side.iter_mut().for_each(|l| l.p += by);
                (h.lip, h.v, h.t) = (lip, n.one(), n.one());
                Some(Mode::Hang(h))
            }
            WALL => {
                let plane = Plane { p: n.three(), n: n.three().normalize_or(Vec3::Z) };
                let (v, vel, t) = (n.three(), n.three(), n.one());
                let turn = if let Mode::Wall(w) = &self.mode { w.turn } else { 0 };
                Some(Mode::Wall(Wall { plane, id: s.on, v, vel, go: v, t, turn, soil: self.soil(), lost: 0.0 }))
            }
            LADDER => {
                let (h, v, t) = (n.one(), n.one(), n.one());
                let own = if let Mode::Ladder(r) = &self.mode { Some(r.clone()) } else { None };
                let r = own.filter(|r| r.id == s.on).or_else(|| Rungs::at(s.on, h, cx));
                r.map(|mut r| {
                    (r.h, r.v, r.t) = (h, v, t);
                    Mode::Ladder(r)
                })
            }
            ROPE => {
                let (at, hand, v, t) = (n.one(), n.three(), n.three(), n.one());
                let (reel, thrown, all) = (n.one(), n.one(), n.one());
                let own = if let Mode::Rope(r) = &self.mode { Some(r.clone()) } else { None };
                let r = own.filter(|r| r.id == s.on).or_else(|| Swing::hold(s.on, at, me, cx));
                r.map(|mut r| {
                    let by = at - r.s;
                    r.at.iter_mut().for_each(|a| *a += by);
                    (r.s, r.hand, r.v, r.t, r.reel) = (at, hand, v, t, reel);
                    r.throw = (all > 0.0).then_some((thrown, all));
                    Mode::Rope(r)
                })
            }
            SWIM | DIVE => {
                let (v, pitch, roll, t, below) = (n.three(), n.one(), n.one(), n.one(), n.one());
                let (floor, front) = if let Mode::Swim(s) = &self.mode { (s.floor, s.front) } else { (f32::MIN, None) };
                let under = s.tag == DIVE;
                Some(Mode::Swim(Swim { under, v, pitch, roll, t, below, floor, front, s: cx.s }))
            }
            SQUEEZE => {
                let (dir, wall, v, t) = (n.three(), n.three(), n.one(), n.one());
                let front = if let Mode::Squeeze(q) = &self.mode { q.front } else { None };
                Some(Mode::Squeeze(Squeeze { dir, n: wall, v, t, front, wide: 0.0 }))
            }
            tag => WAYS.get((tag - WAY) as usize).map(|w| self.way(w.0, w.1, s.on, &mut n, me)),
        };
        let ok = mode.is_some();
        self.mode = mode.unwrap_or(Mode::Foot);
        if self.attached() {
            (self.flight, self.top) = (None, None);
        } else {
            self.bare();
        }
        ok
    }
    /// Der Rest eines Wegs. War es hier derselbe, geht er mit allen Griffen weiter, sonst nur an sein Ende
    fn way(&self, name: &'static str, clip: &'static str, on: u32, n: &mut In, me: &Me) -> Mode {
        let (t, left, end, face) = (n.one(), n.one(), n.three(), n.one());
        if let Mode::Way(w) = &self.mode
            && w.name == name
            && w.stops.last().is_some_and(|s| s.pos.distance(end) < NEAR)
        {
            let mut w = w.clone();
            w.t = t.clamp(0.0, w.len());
            return Mode::Way(w);
        }
        let then = match n.one() as u8 {
            0 => Then::Walk(n.three()),
            1 => Then::Fall(n.three()),
            2 => {
                let to = n.three().normalize_or(Vec3::Z);
                Then::Hang(Lip { p: n.three(), n: to, id: on })
            }
            3 => Then::Ladder(on, n.one()),
            _ => Then::Rope(on, n.one()),
        };
        let mut w = Way::new(name, clip, me, face, then).to(left.clamp(0.03, 5.0), end, 0.0);
        // Führt er über etwas, das sich bewegt, fährt er weiter mit
        (w.floor, w.on) = (f32::MIN, on);
        Mode::Way(Box::new(w))
    }
}
impl World {
    /// Dort weitermachen, wo die Figur beim Server ist. `None`: Dort klettert sie nie
    pub(crate) fn resume(&mut self, id: u32, s: Option<&Seed>) {
        let Some(i) = self.index(id) else { return };
        let foot = Seed::default();
        let s = s.unwrap_or(&foot);
        let Some(c) = &mut self.entities[i].char else { return };
        let Some(mut t) = c.travel.take() else {
            // Hier lässt sie das Skript nicht klettern
            c.marks.far = s.tag;
            return;
        };
        let me = Me::read(&self.entities[i]);
        let was = t.tag();
        let ok = t.resume(s, &me, &Ctx::new(self, &me));
        let c = self.entities[i].char.as_mut().unwrap();
        c.marks.far = if ok { FOOT } else { s.tag };
        if t.tag() != was {
            c.anim.glide();
            c.marks.held = None;
            if !t.attached() {
                c.marks.lean = None;
            }
            let name = c.anim.running().map_or("", |r| r.name);
            let taken = matches!(&t.mode, Mode::Way(w) if w.take.as_ref().is_some_and(|k| k.clip.name == name));
            t.clip = if taken || clips::held(name).is_some() { name.into() } else { String::new() };
        }
        c.travel = Some(t);
    }
}
