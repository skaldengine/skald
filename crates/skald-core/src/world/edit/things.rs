use super::{super::World, plan::hash};
use crate::{
    assets::Assets,
    save::key,
    scene::{EntityDesc, FireDesc, LightDesc, MistDesc, SceneDesc},
    weather::SkyDesc,
    world::Entity,
};
use anyhow::Result;
use glam::{Quat, Vec3};
use skald_render::Env;
use std::{
    mem::{replace, swap, take},
    sync::atomic::Ordering::Relaxed,
};

pub(crate) const SKY: &str = "[sky]";
pub(crate) const WET: &str = "[wet]";

#[derive(Default)]
pub struct Former {
    env: Option<Env>,
    sky: Option<Option<SkyDesc>>,
    things: Vec<Look>,
}
impl Former {
    pub fn of_env(env: Env) -> Self {
        Self { env: Some(env), ..Default::default() }
    }
}
struct Look {
    id: u32,
    at: (Vec3, Quat, Vec3),
    coat: ([f32; 4], f32, f32, f32, [f32; 3]),
    light: Option<LightDesc>,
    fire: Option<FireDesc>,
    mist: Option<MistDesc>,
}
impl Look {
    fn new(id: u32, d: &EntityDesc) -> Self {
        Self {
            id,
            at: (d.pos, d.quat(), d.scale.vec()),
            coat: (d.tint, d.glow, d.snow, d.dirt, d.dirt_color),
            light: d.light.clone(),
            fire: d.fire.clone(),
            mist: d.mist,
        }
    }
    fn trade(&mut self, e: &mut Entity) {
        let at = replace(&mut self.at, (e.pos, e.rot, e.scale));
        let coat = replace(&mut self.coat, (e.tint, e.glow, e.snow, e.dirt, e.dirt_color));
        (e.pos, e.rot, e.scale) = at;
        (e.tint, e.glow, e.snow, e.dirt, e.dirt_color) = coat;
        swap(&mut self.light, &mut e.light);
        swap(&mut self.fire, &mut e.fire);
        swap(&mut self.mist, &mut e.mist);
        e.prev = e.xform();
    }
}

impl World {
    pub fn trade_looks(&mut self, f: &mut Former) {
        if let Some(env) = &mut f.env {
            swap(env, &mut self.scene.env);
        }
        if let Some(sky) = &mut f.sky {
            swap(sky, &mut self.scene.sky);
        }
        for l in &mut f.things {
            if let Some(e) = self.get_mut(l.id) {
                l.trade(e);
            }
        }
    }
    pub fn why_anew(&mut self) -> Option<String> {
        self.asked.why.take()
    }
    fn refuse(&mut self, why: impl Into<String>) -> Result<Option<Former>> {
        self.asked.why = Some(why.into());
        Ok(None)
    }
    pub fn renew_things(&mut self, a: &Assets, given: &dyn Fn(u32) -> bool) -> Result<Option<Former>> {
        if self.is_flat() || self.base.is_some() {
            return Ok(None);
        }
        let file = format!("scenes/{}.toml", self.scene_name);
        let mut new = a.scene_with(&self.scene_name, &self.scene.brought)?;
        new.under.0 = None;
        self.lift(&mut new);
        let [was, now] = [&self.scene.text, &new.text].map(|t| SceneDesc::head_in(&file, t));
        let (was, now) = (was?, now?);
        let same = rest(&mut new) == rest(&mut self.scene) && new.entity.len() == self.scene.entity.len();
        if !same || hash(&was.env) != hash(&now.env) {
            return self.refuse("more than the sky or the look and place of objects has changed");
        }
        let sky = hash(&was.sky) != hash(&now.sky);
        if let Some(why) = self.sky_is_bound(&was.sky, &now.sky).filter(|_| sky) {
            return self.refuse(why);
        }
        let mut looks = vec![];
        for (i, d) in new.entity.iter().enumerate() {
            let old = &self.scene.entity[i];
            if hash(&bare(old)) == hash(&bare(d)) {
                continue;
            }
            match self.same_one(i, d, given) {
                Ok(id) => looks.push((i, Look::new(id, d))),
                Err(why) => {
                    let name = if d.name.is_empty() { &d.model } else { &d.name };
                    let why = format!("'{name}' {why}");
                    return self.refuse(why);
                }
            }
            self.check_light(d)?;
            self.check_mist(d)?;
        }
        let mut f = Former::default();
        for (i, mut l) in looks {
            let d = &new.entity[i];
            let up = if d.ground { self.ground(d.pos.x, d.pos.z) } else { 0.0 };
            l.at.0.y += up;
            let Some(e) = self.get_mut(l.id) else { continue };
            l.trade(e);
            let now = self.get(l.id).map(|e| self.thing(e));
            let known = self.memory.base.get_mut(&self.scene_name).and_then(|b| b.get_mut(i));
            if let (Some(known), Some(now)) = (known, now) {
                let other = hash(&spot(&self.scene.entity[i])) != hash(&spot(d));
                known.1 = if other { key(d) } else { take(&mut known.1) };
                known.2 = now;
            }
            f.things.push(l);
        }
        self.tell_origins(&new.entity);
        (self.scene.entity, self.scene.text, self.scene.warnings) = (new.entity, new.text, new.warnings);
        if sky {
            let live = replace(&mut self.scene.sky, now.sky);
            self.watch_part("sky");
            if let (Some(s), Some(live), Some(was)) = (&mut self.scene.sky, &live, &was.sky) {
                s.time += live.time - was.time;
                s.advance(0.0);
            }
            f.sky = Some(live);
        }
        self.cut = true;
        Ok(Some(f))
    }
    fn sky_is_bound(&self, was: &Option<SkyDesc>, new: &Option<SkyDesc>) -> Option<&'static str> {
        let (Some(a), Some(b)) = (was, new) else { return Some("[sky] has come or gone") };
        if self.asked.read.contains(SKY) {
            return Some("a script reads or changes world.sky");
        }
        let live = self.scene.sky.clone().map(|s| SkyDesc { time: a.time, ..s });
        if a.speed != b.speed || live != *was {
            return Some("the day runs at another speed, or the sky has changed while the game ran");
        }
        let w = &self.weather;
        let feels = self.garage.is_some() || self.fires.can_spread() || self.asked.read.contains(WET);
        if self.scene.weather.is_some() && !w.is_dry() && (feels || w.has_snow()) {
            return Some("the sun dries the ground and melts the snow");
        }
        self.asked.sensed.load(Relaxed).then_some("characters have looked around by the light of the scene")
    }
    fn same_one(&self, i: usize, d: &EntityDesc, given: &dyn Fn(u32) -> bool) -> Result<u32, &'static str> {
        const LOST: &str = "is not where the scene has put it";
        let old = &self.scene.entity[i];
        let all = self.memory.base.get(&self.scene_name).ok_or(LOST)?;
        let (id, name, born) = all.get(i).ok_or(LOST)?;
        let e = self.get(*id).filter(|e| e.name == old.name && e.origin == old.origin).ok_or(LOST)?;
        let apart = EntityDesc { pos: old.pos, rot: old.rot, scale: old.scale, ..coated(d, old) };
        if hash(&bare(&apart)) != hash(&bare(old)) {
            return Err("has changed in more than place, color and light");
        }
        if old.character.is_some() || old.car.is_some() || !old.components.is_empty() || !old.parts.is_empty() {
            return Err("moves or has components");
        }
        if given(*id) {
            return Err("is used by a script");
        }
        if self.thing(e) != *born || hash(&e.light) != hash(&old.light) || hash(&e.fire) != hash(&old.fire) {
            return Err("has changed while the game ran");
        }
        if old.save {
            return Err("is kept in saved games");
        }
        let moved = hash(&spot(old)) != hash(&spot(d));
        let shines = hash(&(&old.light, &old.fire)) != hash(&(&d.light, &d.fire));
        if (moved || shines) && (self.fires.can_spread() || self.asked.sensed.load(Relaxed)) {
            return Err("gives light by which characters see, or may burn");
        }
        if !moved {
            return Ok(*id);
        }
        let solid = old.collider.is_some() || old.boat.is_some() || old.plane.is_some() || old.body.is_some();
        if solid || old.ladder.is_some() || old.rope.is_some() || old.climb.is_some() || old.falls != 0.0 {
            return Err("is solid, and what stood on it or beside it has to move too");
        }
        let pushes = |e: &crate::scene::EffectAt| self.effects.find(&e.name).is_none_or(|e| e.push.is_some());
        if e.effect.as_ref().is_some_and(pushes) {
            return Err("has an effect that pushes things");
        }
        if old.hang.is_some() || e.is_child() || !self.tree.children(*id).is_empty() {
            return Err("hangs on another object or carries one");
        }
        if self.asked.around || !self.zones.is_empty() || self.scape.is_some() {
            return Err("has moved, and something in the scene asks what is near");
        }
        let on = |n: &String| *n == e.name || *n == e.model || e.tags.contains(n);
        if self.scene.scatter.iter().any(|s| s.on.iter().any(on)) {
            return Err("has moved, and plants grow on it");
        }
        let yard = &self.scene;
        let tied = !(yard.joint.is_empty() && yard.rope.is_empty() && yard.cloth.is_empty());
        if tied && !old.name.is_empty() {
            return Err("has moved, and a rope, a cloth or a joint may hang on it");
        }
        let (was, now) = (key(old), key(d));
        let stored = || self.store.get("_world")?.get(&self.scene_name)?.get(&now);
        let taken = || all.iter().any(|b| b.1.starts_with(&now)) || stored().is_some();
        if *name != was || was != now && taken() {
            return Err("is saved under a name that another one has too");
        }
        Ok(*id)
    }
    fn tell_origins(&mut self, new: &[EntityDesc]) {
        let ids = self.memory.base.get(&self.scene_name).into_iter().flatten().map(|b| b.0);
        let ids: Vec<u32> = ids.take(new.len()).collect();
        for (i, (id, d)) in ids.into_iter().zip(new).enumerate() {
            let old = self.scene.entity[i].origin.clone();
            if old != d.origin
                && self.get(id).is_some_and(|e| e.origin == old)
                && let Some(e) = self.get_mut(id)
            {
                e.origin.clone_from(&d.origin);
            }
        }
    }
}
fn bare(d: &EntityDesc) -> EntityDesc {
    EntityDesc { origin: None, ..d.clone() }
}
fn spot(d: &EntityDesc) -> ([f32; 3], [f32; 3], [f32; 3]) {
    (d.pos.into(), d.rot, d.scale.vec().into())
}
fn coated(new: &EntityDesc, old: &EntityDesc) -> EntityDesc {
    let (mut light, mut fire) = (old.light.clone(), old.fire.clone());
    if old.light.as_ref().map(|l| &l.texture) != new.light.as_ref().map(|l| &l.texture) {
        light.clone_from(&new.light);
    }
    if old.fire.as_ref().map(|f| &f.volume) != new.fire.as_ref().map(|f| &f.volume) {
        fire.clone_from(&new.fire);
    }
    let (tint, glow, snow, dirt, dirt_color) = (old.tint, old.glow, old.snow, old.dirt, old.dirt_color);
    EntityDesc { light, fire, mist: old.mist, tint, glow, snow, dirt, dirt_color, ..new.clone() }
}
fn rest(s: &mut SceneDesc) -> u64 {
    let (env, sky, entity) = (take(&mut s.env), s.sky.take(), take(&mut s.entity));
    let (text, warnings) = (take(&mut s.text), take(&mut s.warnings));
    let h = hash(s);
    (s.env, s.sky, s.entity, s.text, s.warnings) = (env, sky, entity, text, warnings);
    h
}
