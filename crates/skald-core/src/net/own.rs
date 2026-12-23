//! Die eigene Figur: Sie geht sofort los. Kommt vom Server etwas anderes zurück, gilt es, und alle Eingaben, die noch
//! unterwegs sind, werden von dort aus noch einmal gegangen.
use super::{
    letters::{read_args, write_args},
    stage::Stage,
    walk::Settled,
};
use crate::{
    anim::Kept,
    world::{Stance, World},
};
use glam::Vec3;
use skald_net::{
    bits::{Got, Reader, Writer},
    share::{Kind, Press, Value},
};
use std::collections::VecDeque;

/// Stand der eigenen Figur beim Server, ungerundet
#[derive(Clone, Debug)]
pub struct Pin {
    pub pos: Vec3,
    vel: Vec3,
    push: Vec3,
    vy: f32,
    yaw: f32,
    grounded: bool,
    root_scale: f32,
    clip: Option<(String, f32, f32, bool)>,
    base: String,
    pub own: Vec<Value>,
}
fn kinds(stage: &Stage, ent: u32) -> Vec<Kind> {
    let Some(l) = stage.live.get(&ent) else { return vec![] };
    stage.rules.plans[l.sort].fields[stage.rules.sorts[l.sort].own..].iter().map(|f| f.kind.clone()).collect()
}
impl Pin {
    pub fn of(w: &World, ent: u32, stage: &Stage) -> Option<Self> {
        let e = w.get(ent)?;
        let own = stage.live.get(&ent)?.own.clone();
        let c = e.char.as_deref()?;
        let clip = c.anim.running().map(|p| (p.name.to_string(), p.t, p.speed, p.hold));
        Some(Self {
            pos: e.pos,
            vel: c.vel,
            push: c.stance.push,
            vy: c.vy,
            yaw: c.yaw,
            grounded: c.grounded,
            root_scale: c.root_scale,
            clip,
            base: c.anim.base.name.clone(),
            own,
        })
    }
    pub fn write(&self, w: &mut Writer, stage: &Stage, ent: u32) {
        self.pos.to_array().iter().for_each(|v| w.float(*v));
        for v in [self.vel, self.push] {
            w.bit(v != Vec3::ZERO);
            if v != Vec3::ZERO {
                v.to_array().iter().for_each(|v| w.float(*v));
            }
        }
        w.float(self.vy);
        w.float(self.yaw);
        w.float(self.root_scale);
        w.bit(self.grounded);
        w.text(&self.base);
        w.bit(self.clip.is_some());
        if let Some((name, t, speed, hold)) = &self.clip {
            w.text(name);
            w.float(*t);
            w.float(*speed);
            w.bit(*hold);
        }
        write_args(w, &kinds(stage, ent), &self.own);
    }
    pub fn read(r: &mut Reader, stage: &Stage, ent: u32) -> Got<Self> {
        let vec = |r: &mut Reader| Ok(Vec3::new(r.float()?, r.float()?, r.float()?));
        let some = |r: &mut Reader| if r.bit()? { vec(r) } else { Ok(Vec3::ZERO) };
        let (pos, vel, push) = (vec(r)?, some(r)?, some(r)?);
        let (vy, yaw, root_scale) = (r.float()?, r.float()?, r.float()?);
        let (grounded, base) = (r.bit()?, r.text(200)?);
        let clip = if r.bit()? { Some((r.text(200)?, r.float()?, r.float()?, r.bit()?)) } else { None };
        let own = read_args(r, &kinds(stage, ent))?;
        Ok(Self { pos, vel, push, vy, yaw, grounded, root_scale, clip, base, own })
    }
}
/// Eine ausgeführte Eingabe und wie die Figur danach stand
struct Step {
    press: Press,
    pos: Vec3,
    vel: Vec3,
    want: Vec3,
    vy: f32,
    yaw: f32,
    grounded: bool,
    root_scale: f32,
    stance: Stance,
    kept: Kept,
    own: Vec<Value>,
}
impl Step {
    fn of(press: Press, w: &World, ent: u32, stage: &Stage) -> Option<Self> {
        let e = w.get(ent)?;
        let c = e.char.as_deref()?;
        Some(Self {
            press,
            pos: e.pos,
            vel: c.vel,
            want: c.want,
            vy: c.vy,
            yaw: c.yaw,
            grounded: c.grounded,
            root_scale: c.root_scale,
            stance: c.stance.clone(),
            kept: c.anim.keep(),
            own: stage.live.get(&ent)?.own.clone(),
        })
    }
    /// Hätte es der Server genauso gerechnet?
    fn agrees(&self, p: &Pin) -> bool {
        let clip = match (self.kept.running(), &p.clip) {
            (Some((a, t)), Some((b, u, ..))) => a == b && (t - u).abs() < 0.1,
            (None, None) => true,
            _ => false,
        };
        clip && self.own == p.own
            && self.kept.base() == p.base
            && self.pos.distance(p.pos) < 0.02
            && (self.vy - p.vy).abs() < 0.3
            && self.vel.distance(p.vel) < 0.3
            && ((self.yaw - p.yaw + 180.0).rem_euclid(360.0) - 180.0).abs() < 1.0
    }
}
#[derive(Default)]
pub struct Own {
    pub ent: Option<u32>,
    steps: VecDeque<Step>,
    /// Alle Eingaben, die der Server noch nicht bestätigt hat
    pub open: VecDeque<Press>,
    pub last: u32,
    /// Letzte vergebene Nummer
    pub count: u32,
    /// Die zuletzt bestätigte Eingabe: Von ihr aus zählt, was neu gedrückt ist
    pub base: Option<Press>,
    /// Berichtigungen und ihre Summe in Metern
    pub fixes: u32,
    pub off: f32,
    /// So oft nacheinander stand sie beim Server schon am Boden, während sie hier noch hing
    hangs: u32,
}
/// So oft darf das vorkommen, bis sie auch hier loslässt
const HANGS: u32 = 12;
/// Mehr rechnet niemand noch einmal, dann springt die Figur eben
const MOST: usize = 90;

impl Own {
    pub fn reset(&mut self) {
        (self.ent, self.steps) = (None, VecDeque::new());
        self.open.clear();
    }
    /// Der Server hat alles bis zur Eingabe `n` gerechnet und kam bei `p` an. Gibt zurück, was von dort aus
    /// neu zu gehen ist, oder `None`, wenn alles stimmt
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
        let then = self.steps.front().filter(|s| s.press.n == n && !new);
        if then.is_some_and(|s| s.agrees(p)) {
            return None;
        }
        self.ent = Some(ent);
        self.hangs = if then.is_some_and(|s| !s.grounded && p.grounded) { self.hangs + 1 } else { 0 };
        if let Some(s) = then {
            let off = s.pos.distance(p.pos);
            if off > 0.02 {
                (self.fixes, self.off) = (self.fixes + 1, self.off + off);
            }
        }
        let shown = |e: &crate::world::Entity| e.pos + e.char.as_ref().map_or(Vec3::ZERO, |c| c.slip);
        let own = stage.live.get(&ent).map(|l| l.own.clone()).unwrap_or_default();
        let was = Settled { from: w.get(ent).filter(|_| !new).map(shown), own };
        self.put(w, stage, ent, p);
        if self.hangs >= HANGS
            && let Some(t) = w.get_mut(ent).and_then(|e| e.char.as_mut()).and_then(|c| c.travel.as_mut())
        {
            t.release();
        }
        self.steps.clear();
        let from = self.open.len().saturating_sub(MOST);
        Some((self.open.iter().skip(from).copied().collect(), was))
    }
    /// Die Figur so hinstellen, wie der Server sie hatte
    fn put(&self, w: &mut World, stage: &mut Stage, ent: u32, p: &Pin) {
        let clip = p.clip.as_ref().and_then(|c| w.clip(ent, &c.0).ok());
        let base = w.clip(ent, &p.base).ok();
        let Some(e) = w.get_mut(ent) else { return };
        let Some(c) = &mut e.char else { return };
        let then = self.steps.front();
        match then {
            Some(s) => {
                c.stance = s.stance.clone();
                c.stance.shift(p.pos - s.pos);
                c.want = s.want;
                c.root_scale = s.root_scale;
                c.anim.restore(&s.kept);
            }
            None => c.stance = Stance { rope: p.pos, last: p.pos, stood: p.grounded, ..Default::default() },
        }
        c.stance.push = p.push;
        e.pos = p.pos;
        (c.vel, c.vy, c.yaw, c.grounded, c.root_scale) = (p.vel, p.vy, p.yaw, p.grounded, p.root_scale);
        if let Some(b) = base {
            c.anim.set_base(b);
        }
        let same = c.anim.running().map(|r| r.name.to_string()) == p.clip.as_ref().map(|c| c.0.clone());
        match (&p.clip, clip) {
            (Some((_, t, speed, hold)), Some(clip)) if !same => c.anim.play(clip, 0.1, *speed, *t, *hold),
            (Some((_, t, speed, _)), _) => {
                c.anim.seek(*t);
                c.anim.set_speed(*speed);
            }
            (None, _) if !same => c.anim.stop(0.15),
            _ => {}
        }
        if let Some(l) = stage.live.get_mut(&ent) {
            l.own.clone_from(&p.own);
        }
    }
    /// Eine Eingabe wurde gegangen
    pub fn stepped(&mut self, press: Press, w: &World, stage: &Stage, ent: u32) {
        self.steps.extend(Step::of(press, w, ent, stage));
        if self.steps.len() > MOST * 2 {
            self.steps.pop_front();
        }
    }
}
