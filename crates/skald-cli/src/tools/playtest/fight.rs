use super::{plan::Plan, sight::Sight, style::Style};
use glam::Vec3;
use skald_core::{
    scene::Rng,
    world::{Char, Entity, World},
};
use std::collections::BTreeSet;

const STRIKE: &str = "on";
const OVER: &str = "off";
const TOUCH: f32 = 0.4;
const NEAR: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Nothing,
    Dodge,
    Block,
}
struct Blow {
    who: u32,
    clip: String,
    since: f32,
    answer: Answer,
    lead: f32,
    done: usize,
    greedy: bool,
}
#[derive(Default)]
pub struct Fight {
    blow: Option<Blow>,
    pub foes: BTreeSet<u32>,
    next: f32,
    combo: u32,
    side: f32,
    turn: f32,
    drink: f32,
    ground: (f32, bool),
}
#[derive(Default)]
pub struct Act {
    pub way: Vec3,
    pub sprint: bool,
    pub press: Option<&'static str>,
    pub hold: Option<&'static str>,
}

pub fn hostile(e: &Entity, plan: &Plan, foes: &BTreeSet<u32>) -> bool {
    let named = plan.enemies.iter().any(|n| *n == e.name || e.tags.contains(n));
    e.visible && e.dissolve < 0.5 && e.char.is_some() && (named || foes.contains(&e.id))
}
impl Fight {
    pub fn foe<'a>(&self, w: &'a World, s: &Sight, plan: &Plan) -> Option<&'a Entity> {
        let all = w.entities.iter().filter(|e| Some(e.id) != s.hero && hostile(e, plan, &self.foes));
        let near = all.min_by(|a, b| a.pos.distance(s.pos).total_cmp(&b.pos.distance(s.pos)))?;
        let on = s.fight.unwrap_or(near.pos.distance(s.pos) < NEAR && s.foe.is_none_or(|f| f > 0.0));
        on.then_some(near)
    }
    pub fn play(&mut self, w: &World, s: &Sight, foe: &Entity, plan: &Plan, st: &Style, r: &mut Rng) -> Act {
        let to = Vec3::new(foe.pos.x - s.pos.x, 0.0, foe.pos.z - s.pos.z);
        let (d, to) = (to.length(), to.normalize_or(Vec3::NEG_Z));
        if s.t > self.turn {
            self.turn = s.t + r.range(1.2, 4.0);
            self.side = if r.f() < 0.5 { -1.0 } else { 1.0 };
        }
        let side = Vec3::new(-to.z, 0.0, to.x) * self.side;
        let reach = plan.reach.unwrap_or(2.4);
        let breath = s.stamina.unwrap_or(1.0);
        if let Some(out) = s.danger {
            if s.t - self.ground.0 > 0.6 {
                self.ground.1 = r.f() < 0.5 + 0.5 * st.skill;
            }
            self.ground.0 = s.t;
            if self.ground.1 {
                let way = if out == Vec3::ZERO { side } else { (out.normalize_or(side) + side * 0.3).normalize() };
                let press = Some("dodge").filter(|_| out == Vec3::ZERO);
                return Act { way, sprint: true, press, ..Default::default() };
            }
        }
        let mut busy = false;
        let foes: Vec<&Entity> =
            w.entities.iter().filter(|e| Some(e.id) != s.hero && hostile(e, plan, &self.foes)).collect();
        for e in foes {
            let Some(c) = e.char.as_deref().filter(|_| e.pos.distance(s.pos) < NEAR) else { continue };
            let Some((clip, left)) = windup(c) else { continue };
            busy |= e.id == foe.id;
            if let Some(a) = self.answer(s, e, clip, &left, st, r) {
                let way = if a == "block" { Vec3::ZERO } else { (side + to * 0.2).normalize() };
                return Act {
                    way,
                    press: Some(a).filter(|a| *a != "block"),
                    hold: Some(a).filter(|a| *a == "block"),
                    ..Default::default()
                };
            }
        }
        if s.hp.is_some_and(|h| h < s.max * st.heal) && s.t > self.drink {
            if d > reach * 1.8 && !busy {
                self.drink = s.t + r.range(2.0, 5.0);
                return Act { way: -to, press: Some("heal"), ..Default::default() };
            }
            return Act { way: -to, sprint: breath > 0.3, ..Default::default() };
        }
        if d > reach {
            return Act { way: to, sprint: d > reach * 2.5 && breath > 0.4, ..Default::default() };
        }
        if s.t < self.next {
            let way = if busy { side * 0.6 - to * 0.3 } else { side * 0.2 };
            return Act { way, ..Default::default() };
        }
        let greedy = self.blow.as_ref().is_some_and(|b| b.who == foe.id && b.greedy);
        if busy && !greedy {
            return Act { way: side * 0.5, ..Default::default() };
        }
        if breath < 0.3 * st.skill {
            return Act { way: side * 0.5 - to * 0.5, ..Default::default() };
        }
        self.combo += 1;
        let rest = self.combo.is_multiple_of(2 + (st.skill * 3.0) as u32);
        self.next = s.t + if rest { r.range(0.7, 1.6) } else { r.range(0.22, 0.42) };
        Act { way: to * 0.3, press: Some(if r.f() < 0.15 { "heavy" } else { "attack" }), ..Default::default() }
    }
    fn answer(
        &mut self,
        s: &Sight,
        e: &Entity,
        clip: &str,
        left: &[f32],
        st: &Style,
        r: &mut Rng,
    ) -> Option<&'static str> {
        let same = self.blow.as_ref().is_some_and(|b| b.who == e.id && b.clip == clip && s.t - b.since < 4.0);
        if !same {
            if self.blow.as_ref().is_some_and(|b| b.who != e.id && s.t - b.since < 0.8) {
                return None;
            }
            let u = r.f();
            let answer = match u {
                u if u > st.skill => Answer::Nothing,
                u if u < st.skill * 0.18 => Answer::Block,
                _ => Answer::Dodge,
            };
            let lead = 0.17 + r.range(-1.0, 1.0) * (1.0 - st.skill) * 0.2;
            let greedy = r.f() > st.skill;
            self.blow = Some(Blow { who: e.id, clip: clip.into(), since: s.t, answer, lead, done: 0, greedy });
        }
        let b = self.blow.as_mut()?;
        let aware = s.t - b.since > st.react[0] + r.range(-0.3, 0.3) * st.react[1];
        let hit = left.iter().skip(b.done).find(|x| **x > -0.05)?;
        if !aware || *hit > b.lead || b.answer == Answer::Nothing {
            return None;
        }
        if b.answer == Answer::Block {
            return Some("block");
        }
        b.done += 1;
        Some("dodge")
    }
}
fn windup(c: &Char) -> Option<(&str, Vec<f32>)> {
    let (n, t, _) = c.anim.current()?;
    let speed = c.anim.speed().max(0.05);
    let all = &c.clips.0.get(n)?.events;
    let touch = |from: f32| {
        let end = all.iter().filter(|e| e.name == OVER && e.t > from).map(|e| e.t).min_by(f32::total_cmp);
        from + end.map_or(0.0, |e| (e - from) * TOUCH)
    };
    let left: Vec<f32> = all.iter().filter(|e| e.name == STRIKE).map(|e| (touch(e.t) - t) / speed).collect();
    left.iter().any(|x| *x > -0.05).then_some((n, left))
}
