use super::{
    R, Script,
    access::with,
    code,
    error::{bad, clean},
};
use crate::{
    assets::Assets,
    input::{
        Actions, Bits, Input, SEATS, Seat, Seats, steer,
        wheel::{Hold, Rig, Tune},
    },
    steering::{BotWheel, Model},
};
use anyhow::{Context, Result};
use glam::Vec2;
use mlua::{Table, Value};
use std::sync::Arc;

impl Script {
    pub fn set_bot(&mut self, a: &Assets, name: Option<&str>) -> Result<()> {
        let Some(name) = name else {
            self.bot = None;
            return Ok(());
        };
        self.awake()?;
        let f = format!("bots/{name}.luau");
        let v: Value = code::run(&self.lua, &f, &a.text(&f)?).map_err(clean)?;
        let run = v.as_function().with_context(|| format!("{f} must return a function"))?.clone();
        self.bot = Some(self.guarded(run).map_err(clean)?);
        Ok(())
    }
    pub fn bot_input(&self, dt: f32, acts: &Actions) -> Result<Option<Input>> {
        self.bot_run(dt, acts).map_err(clean)
    }
    fn bot_run(&self, dt: f32, acts: &Actions) -> R<Option<Input>> {
        let Some(b) = &self.bot else {
            if let Some(mut wheel) = self.wheel.take() {
                with(&self.lua, |w| wheel.leave(&mut w.desk))?;
            }
            return Ok(None);
        };
        let _call = self.watch.call();
        let t: Option<Table> = b.call(dt)?;
        let mut i = Input { dt, pad: true, ..Default::default() };
        let (mut wheel, mut pad, mut stick) = (None, String::new(), Vec2::ZERO);
        if let Some(t) = t {
            let all = seat(&t, acts)?;
            i.sit(&all);
            i.pad = t.get::<Option<bool>>("pad")? != Some(false);
            i.rim = i.pad && i.steer.is_some();
            if let Value::String(name) = t.get("pad")? {
                pad = name.to_string_lossy();
            }
            let f = |k: &str| t.get::<Option<f32>>(k).map(|v| v.unwrap_or(0.0));
            stick = if i.pad { Vec2::new(f("x")?, f("y")?) } else { Vec2::ZERO };
            wheel = named(&t)?;
            i.touch = t.get::<Option<bool>>("touch")? == Some(true);
            i.wheel = t.get::<Option<f32>>("wheel")?.unwrap_or(0.0);
            i.seats = seats(&t, acts)?;
            if let (Some(x), Some(y)) = (t.get("pointer_x")?, t.get("pointer_y")?) {
                i.at = Some(Vec2::new(x, y));
            }
        }
        let mut invented = self.wheel.borrow_mut();
        if wheel.is_some() {
            invented.get_or_insert_default();
        }
        with(&self.lua, |w| {
            let d = &mut w.desk;
            (d.pad, d.sticks) = (pad, [stick, Vec2::ZERO]);
            match &mut *invented {
                Some(v) => v.frame(wheel.as_ref(), &mut i, d),
                None if d.wheel.is_empty() => d.no_force(),
                None => {}
            }
        })?;
        Ok(Some(i))
    }
}
fn seat(t: &Table, acts: &Actions) -> R<Seat> {
    let f = |k: &str| t.get::<Option<f32>>(k).map(|v| v.unwrap_or(0.0));
    let (mv, look) = (Vec2::new(f("x")?, f("y")?), Vec2::new(f("look_x")?, f("look_y")?));
    let mut s = Seat { here: true, mv, look, ..Default::default() };
    for (k, a) in acts.list.iter().enumerate() {
        let on = match t.get::<Value>(&a.name[..])? {
            Value::Nil | Value::Boolean(false) => continue,
            Value::Number(n) => n as f32,
            Value::Integer(n) => n as f32,
            _ => 1.0,
        };
        s.down |= ((on > 0.5) as Bits) << k;
        if let Some(p) = acts.pull(&a.name) {
            s.pull[p] = on.clamp(0.0, 1.0);
        }
    }
    if let Value::Table(h) = t.get("steering")?
        && named(t)?.is_none()
    {
        s.join(&steer::seat(&Rig::holding(&hold(&h)?), steer::binds(acts)));
    }
    Ok(s)
}
fn named(t: &Table) -> R<Option<BotWheel>> {
    let Value::Table(t) = t.get("steering")? else { return Ok(None) };
    let Some(name) = t.get::<Option<String>>("name")?.filter(|n| !n.is_empty()) else { return Ok(None) };
    let range = t.get::<Option<f32>>("range")?.unwrap_or(Tune::default().range);
    if !(180.0..=2520.0).contains(&range) {
        return bad(format!("steering.range of a bot is {range}. Allowed are 180 to 2520 degrees"));
    }
    let on = |k: &str| t.get::<Option<bool>>(k);
    let model = Model { name, range, force: on("force")? != Some(false), reversed: on("reversed")? == Some(true) };
    let free = t.get::<Option<f32>>("turn")?.is_none();
    Ok(Some(BotWheel { model, free, hold: hold(&t)? }))
}
fn hold(t: &Table) -> R<Hold> {
    let f = |k: &str| t.get::<Option<f32>>(k).map(|v| v.unwrap_or(0.0));
    let pedals = [f("throttle")?, f("brake")?, f("clutch")?, f("handbrake")?];
    let buttons: Vec<u32> = t.get::<Option<_>>("buttons")?.unwrap_or_default();
    let buttons = buttons.into_iter().filter(|k| (1..=128).contains(k)).fold(0, |all, k| all | 1 << (k - 1));
    Ok(Hold { degrees: f("turn")?, pedals, buttons, hat: t.get("hat")? })
}
fn seats(t: &Table, acts: &Actions) -> R<Seats> {
    let mut all = [Seat::default(); SEATS.len()];
    for (s, n) in all.iter_mut().zip(SEATS) {
        if let Value::Table(t) = t.get(n)? {
            if named(&t)?.is_some() {
                return bad(format!("A steering wheel with a name stands beside '{n}', not in it: steering = {{ … }}"));
            }
            *s = seat(&t, acts)?;
        }
    }
    Ok(all.iter().any(|s| s.here).then(|| Arc::new(all)))
}
