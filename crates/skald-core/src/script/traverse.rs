//! Klettern, springen, schwimmen für Figuren: einschalten, steuern, nachfragen. `skald/traverse` macht daraus eine Steuerung.
use super::{
    R,
    access::{V3, attempt, table_or, with},
    entity::{Ent, handle},
    error::bad,
};
use crate::{
    traverse::{Ask, Ctx, Free, Go, Me, Opts, Travel},
    world::{CHAR, World},
};
use glam::Vec3;
use mlua::{Lua, Table, UserDataMethods, Value};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct OptsU {
    /// "marked", "soil" oder "none"
    climb: String,
    auto: bool,
    swim: bool,
    grab: bool,
    jump: f32,
}
impl Default for OptsU {
    fn default() -> Self {
        let o = Opts::default();
        Self { climb: "marked".into(), auto: o.auto, swim: o.swim, grab: o.grab, jump: o.jump }
    }
}
impl OptsU {
    fn read(self) -> R<Opts> {
        let free = match self.climb.as_str() {
            "marked" => Free::Marked,
            "soil" => Free::Soil,
            "none" => Free::None,
            c => return bad(format!("hero:traverse: climb is \"marked\", \"soil\" or \"none\", not \"{c}\"")),
        };
        Ok(Opts { free, auto: self.auto, swim: self.swim, grab: self.grab, jump: self.jump })
    }
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct AskU {
    x: f32,
    y: f32,
    view: Vec3,
    jump: bool,
    drop: bool,
    fast: bool,
    rise: bool,
    sink: bool,
}

/// Ein Stick geht von −1 bis 1. Was keine Zahl ist, kommt nirgends an
fn stick(v: f32) -> f32 {
    if v.is_nan() { 0.0 } else { v.clamp(-1.0, 1.0) }
}

/// Die Fortbewegung einer Figur, die sie eingeschaltet hat
fn travel<T>(lua: &Lua, t: &Ent, f: impl FnOnce(&mut Travel) -> T) -> R<T> {
    attempt(lua, |w| match w.get_mut(t.0).and_then(|e| e.char.as_mut()).and_then(|c| c.travel.as_mut()) {
        Some(t) => Ok(f(t)),
        None => bad("this character has no traversal yet. Call hero:traverse() once first"),
    })
}
/// Den nächsten Zustand von außen setzen, wenn es ihn hier gibt
fn enter(lua: &Lua, t: &Ent, f: impl FnOnce(&Me, &Ctx) -> Option<Go>) -> R<bool> {
    with(lua, |w: &mut World| {
        let Some(me) = w.get(t.0).filter(|e| e.char.is_some()).map(Me::read) else { return false };
        let go = f(&me, &Ctx::new(w, &me));
        let c = w.get_mut(t.0).and_then(|e| e.char.as_mut()).unwrap();
        let (Some(go), Some(t)) = (go, c.travel.as_mut()) else { return false };
        t.take(go);
        c.anim.glide();
        true
    })
}

pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("traverse", |lua, t, o: Option<Value>| {
        let off = matches!(o, Some(Value::Boolean(false)));
        let table = match o {
            Some(Value::Table(o)) => Some(o),
            _ => None,
        };
        let opts = table_or::<OptsU>(lua, table)?.read()?;
        attempt(lua, |w| {
            let Some(e) = w.get_mut(t.0) else { return Ok(()) };
            let Some(c) = e.char.as_mut() else { return bad(format!("'{}' is not a character", e.name)) };
            if !c.anim.rig.human() {
                return bad("hero:traverse needs a character with arms and legs, not an animal or one with `body`");
            }
            match &mut c.travel {
                Some(_) if off => {
                    c.unhand(true);
                    (c.travel, c.stow, c.marks.lean) = (None, 0.0, None);
                }
                Some(t) => t.opts = opts,
                None if off => {}
                None => c.travel = Some(Box::new(Travel::new(opts, c.clips.clone(), c.acts.clone()))),
            }
            Ok(())
        })
    });
    m.add_method("steer", |lua, t, o: Option<Table>| {
        let a: AskU = table_or(lua, o)?;
        let (x, y, view) = (stick(a.x), stick(a.y), if a.view.is_finite() { a.view } else { Vec3::ZERO });
        let ask = Ask { x, y, view, jump: a.jump, drop: a.drop, fast: a.fast, rise: a.rise, sink: a.sink };
        travel(lua, t, |t| (t.ask, t.heard) = (ask, true))
    });
    m.add_method("release", |lua, t, ()| {
        travel(lua, t, |_| ())?;
        with(lua, |w| w.get_mut(t.0).and_then(|e| e.char.as_mut()).map_or((), |c| c.unhand(true)))
    });
    // Haken an ein Seil werfen, dessen Anfang in Reichweite ist
    m.add_method("grapple", |lua, t, rope: Ent| enter(lua, t, |me, cx| Go::grapple(me, rope.0, cx)));
    m.add_method("moving", |lua, t, ()| {
        with(lua, |w| {
            let c = w.get(t.0).and_then(|e| e.char.as_ref());
            c.and_then(|c| Some(c.travel.as_ref()?.doing(c.marks.far))).unwrap_or("off")
        })
    });
    // So oft sprang sie bisher ab oder zum nächsten Halt
    m.add_method("leaps", |lua, t, ()| travel(lua, t, |t| t.leaps));
    // Nachmessen: steckt etwas im Fels, rutscht ein Griff?
    m.add_method("grips", |lua, t, ()| {
        let r = with(lua, |w| {
            let c = w.get_mut(t.0).and_then(|e| e.char.as_mut())?;
            c.marks.asked = true;
            Some(c.marks.report)
        })?
        .unwrap_or_default();
        let o = lua.create_table()?;
        o.set("limb", r.limb)?;
        (o.set("deep", r.deep)?, o.set("part", r.part)?, o.set("slip", r.slip)?, o.set("miss", r.miss)?);
        Ok(o)
    });
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct LedgeOpts {
    low: f32,
    high: f32,
    reach: f32,
}
impl Default for LedgeOpts {
    fn default() -> Self {
        Self { low: 0.3, high: 3.2, reach: 1.2 }
    }
}
/// `world:ledge(from, dir, { low, high, reach })`: die nächste Kante vor einer Stelle am Boden
pub(super) fn ledge(lua: &Lua, (from, dir, o): (V3, V3, Option<Table>)) -> R<Option<Table>> {
    let o: LedgeOpts = table_or(lua, o)?;
    // Unendlich weit tastet niemand
    let (low, high, reach) = (o.low.clamp(0.0, 50.0), o.high.clamp(0.0, 50.0), o.reach.clamp(0.0, 50.0));
    let found = with(lua, |w| {
        let me = w.entities.of(CHAR).find(|e| e.char.as_ref().is_some_and(|c| c.travel.is_some())).map(Me::read)?;
        let cx = Ctx::new(w, &me);
        let d = Vec3::new(dir.0.x, 0.0, dir.0.z).normalize_or(Vec3::NEG_Z);
        let l = *cx.lips(from.0, d, low, high, reach).first()?;
        Some((l, cx.shelf(&me, &l)))
    })?;
    let Some((l, s)) = found else { return Ok(None) };
    let t = lua.create_table()?;
    (t.set("pos", V3(l.p))?, t.set("normal", V3(l.n))?, t.set("depth", s.depth)?);
    (t.set("room", s.room.map(V3))?, t.set("back", s.back.map(V3))?);
    if l.id != 0 {
        t.set("entity", handle(lua, l.id)?)?;
    }
    Ok(Some(t))
}
