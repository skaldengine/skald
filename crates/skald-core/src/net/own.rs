mod feet;
mod legs;
mod wheels;

use super::{
    letters::{read_args, write_args},
    stage::Stage,
    walk::Settled,
};
use crate::world::{Entity, World};
use skald_net::{
    bits::{Bad, Got, Reader, Writer},
    share::{Kind, Press, Value},
};
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub struct Pin {
    body: Body,
    own: Vec<Value>,
}
#[derive(Clone, Debug)]
enum Body {
    Legs(legs::Pin),
    Wheels(Box<wheels::Pin>),
    Feet(feet::Pin),
}
fn is_flat(w: &World, ent: u32) -> bool {
    w.get(ent).is_some_and(|e| e.body2.is_some())
}
fn kinds(stage: &Stage, ent: u32) -> Vec<Kind> {
    let Some(l) = stage.live.get(&ent) else { return vec![] };
    stage.rules.plans[l.sort].fields[stage.rules.sorts[l.sort].own..].iter().map(|f| f.kind.clone()).collect()
}
impl Pin {
    pub fn of(w: &World, ent: u32, stage: &Stage) -> Option<Self> {
        let own = stage.live.get(&ent)?.own.clone();
        let body = match w.car(ent) {
            Some(_) => Body::Wheels(Box::new(wheels::Pin::of(w, ent)?)),
            None if is_flat(w, ent) => Body::Feet(feet::Pin::of(w, ent, stage, true)?),
            None => Body::Legs(legs::Pin::of(w, ent, stage)?),
        };
        Some(Self { body, own })
    }
    pub fn write(&self, w: &mut Writer, stage: &Stage, ent: u32) {
        let kind = match self.body {
            Body::Legs(_) => 0,
            Body::Wheels(_) => 1,
            Body::Feet(_) => 2,
        };
        w.put(kind, 2);
        match &self.body {
            Body::Legs(p) => p.write(w),
            Body::Wheels(p) => p.write(w),
            Body::Feet(p) => p.write(w),
        }
        write_args(w, &kinds(stage, ent), &self.own);
    }
    pub fn read(r: &mut Reader, stage: &Stage, ent: u32) -> Got<Self> {
        let body = match r.get(2)? {
            0 => Body::Legs(legs::Pin::read(r)?),
            1 => Body::Wheels(Box::new(wheels::Pin::read(r)?)),
            2 => Body::Feet(feet::Pin::read(r)?),
            _ => return Err(Bad("a figure of an unknown kind")),
        };
        let own = read_args(r, &kinds(stage, ent))?;
        Ok(Self { body, own })
    }
    pub fn needs_script(&self) -> bool {
        !matches!(self.body, Body::Legs(_))
    }
}
enum Then {
    Legs(Box<legs::Then>),
    Wheels(Box<wheels::Then>),
    Feet(feet::Pin),
}
struct Step {
    press: Press,
    then: Then,
    own: Vec<Value>,
}
impl Step {
    fn of(press: Press, w: &World, ent: u32, stage: &Stage) -> Option<Self> {
        let then = match w.car(ent) {
            Some(_) => Then::Wheels(Box::new(wheels::Then::of(w, ent)?)),
            None if is_flat(w, ent) => Then::Feet(feet::Pin::of(w, ent, stage, false)?),
            None => Then::Legs(Box::new(legs::Then::of(w, ent)?)),
        };
        Some(Self { press, then, own: stage.live.get(&ent)?.own.clone() })
    }
    fn agrees(&self, p: &Pin) -> bool {
        self.own == p.own
            && match (&self.then, &p.body) {
                (Then::Legs(a), Body::Legs(b)) => a.agrees(b),
                (Then::Wheels(a), Body::Wheels(b)) => a.agrees(b),
                (Then::Feet(a), Body::Feet(b)) => a.agrees(b),
                _ => false,
            }
    }
    fn off(&self, p: &Pin) -> f32 {
        match (&self.then, &p.body) {
            (Then::Legs(a), Body::Legs(b)) => a.off(b),
            (Then::Wheels(a), Body::Wheels(b)) => a.off(b),
            (Then::Feet(a), Body::Feet(b)) => a.off(b),
            _ => 0.0,
        }
    }
    fn hangs(&self, p: &Pin) -> bool {
        matches!((&self.then, &p.body), (Then::Legs(a), Body::Legs(b)) if a.hangs(b))
    }
}
#[derive(Default)]
pub struct Own {
    pub ent: Option<u32>,
    pub pin: Option<(u32, Option<Vec<u8>>)>,
    steps: VecDeque<Step>,
    pub open: VecDeque<Press>,
    pub last: u32,
    pub count: u32,
    pub base: Option<Press>,
    pub fixes: u32,
    pub off: f32,
    hangs: u32,
}
const HANGS: u32 = 12;
const MOST: usize = 90;

impl Own {
    pub fn reset(&mut self) {
        (self.ent, self.steps, self.pin) = (None, VecDeque::new(), None);
        self.open.clear();
    }
    pub fn turn_to(&mut self, w: &mut World, figure: Option<u32>) {
        if let Some(old) = self.ent.take_if(|e| Some(*e) != figure) {
            w.car_back(old, true);
            w.lead2(old, true);
            self.steps.clear();
        }
    }
    pub fn settle(
        &mut self,
        w: &mut World,
        stage: &mut Stage,
        ent: u32,
        n: u32,
        p: &Pin,
    ) -> Option<(Vec<Press>, Settled)> {
        let new = self.ent != Some(ent);
        while self.open.front().is_some_and(|o| o.n <= n) {
            self.base = self.open.pop_front();
        }
        while self.steps.front().is_some_and(|s| s.press.n < n) {
            self.steps.pop_front();
        }
        if let Body::Wheels(p) = &p.body {
            wheels::learn(w, ent, p);
        }
        let then = self.steps.front().filter(|s| s.press.n == n && !new);
        if then.is_some_and(|s| s.agrees(p)) {
            return None;
        }
        self.ent = Some(ent);
        self.hangs = if then.is_some_and(|s| s.hangs(p)) { self.hangs + 1 } else { 0 };
        let off = then.map_or(0.0, |s| s.off(p));
        if off > 0.02 {
            (self.fixes, self.off) = (self.fixes + 1, self.off + off);
        }
        let slip = |e: &Entity| e.char.as_ref().map_or(e.slip2().extend(0.0), |c| c.slip);
        let shown = |e: &Entity| (e.pos + slip(e), e.rot);
        let own = stage.live.get(&ent).map(|l| l.own.clone()).unwrap_or_default();
        let old = w.get(ent).filter(|_| !new);
        let sprite = old.filter(|e| e.body2.is_some()).and_then(|e| e.sprite.clone());
        let was = Settled { from: old.map(shown), own, sprite };
        let then = then.map(|s| &s.then);
        match &p.body {
            Body::Legs(p) => {
                let own = then.and_then(|t| if let Then::Legs(t) = t { Some(&**t) } else { None });
                legs::put(w, ent, p, own, stage);
            }
            Body::Wheels(p) => {
                wheels::put(w, ent, p, then.and_then(|t| if let Then::Wheels(t) = t { Some(&**t) } else { None }));
            }
            Body::Feet(p) => feet::put(w, ent, p, stage),
        }
        if let Some(l) = stage.live.get_mut(&ent) {
            l.own.clone_from(&p.own);
        }
        if self.hangs >= HANGS
            && let Some(c) = w.get_mut(ent).and_then(|e| e.char.as_mut())
        {
            c.unhand(true);
        }
        self.steps.clear();
        let from = self.open.len().saturating_sub(MOST);
        Some((self.open.iter().skip(from).copied().collect(), was))
    }
    pub fn stepped(&mut self, press: Press, w: &World, stage: &Stage, ent: u32) {
        self.steps.extend(Step::of(press, w, ent, stage));
        if self.steps.len() > MOST * 2 {
            self.steps.pop_front();
        }
    }
}
