//! Testspieler: ein Skript aus `bots/`, das statt der Tastatur die Eingaben liefert.
use super::{R, Script, error::clean};
use crate::{
    assets::Assets,
    input::{Actions, Bits, Input, SEATS, Seat, Seats},
};
use anyhow::{Context, Result};
use glam::Vec2;
use mlua::{Table, Value};
use std::{sync::Arc, time::Instant};

impl Script {
    pub fn set_bot(&mut self, a: &Assets, name: Option<&str>) -> Result<()> {
        let Some(name) = name else {
            self.bot = None;
            return Ok(());
        };
        let f = format!("bots/{name}.luau");
        let v: Value = self.lua.load(a.text(&f)?).set_name(format!("={f}")).eval().map_err(clean)?;
        self.bot = Some(v.as_function().with_context(|| format!("{f} must return a function"))?.clone());
        Ok(())
    }
    /// Eingabe vom Bot: { x, y, look_x, look_y, attack = true, pointer_x, pointer_y, wheel, pad, … }
    pub fn bot_input(&self, dt: f32, acts: &Actions) -> Result<Option<Input>> {
        self.bot_run(dt, acts).map_err(clean)
    }
    fn bot_run(&self, dt: f32, acts: &Actions) -> R<Option<Input>> {
        let Some(b) = &self.bot else { return Ok(None) };
        self.clock.set(Instant::now());
        let t: Option<Table> = b.call(dt)?;
        let mut i = Input { dt, pad: true, ..Default::default() };
        if let Some(t) = t {
            let all = seat(&t, acts)?;
            (i.mv, i.look, i.down, i.pull) = (all.mv, all.look, all.down, all.pull);
            i.pad = t.get::<Option<bool>>("pad")? != Some(false);
            i.wheel = t.get::<Option<f32>>("wheel")?.unwrap_or(0.0);
            i.seats = seats(&t, acts)?;
            if let (Some(x), Some(y)) = (t.get("pointer_x")?, t.get("pointer_y")?) {
                i.at = Some(Vec2::new(x, y));
            }
        }
        Ok(Some(i))
    }
}
/// Bewegung, Blick und Handlungen aus einer Tabelle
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
    Ok(s)
}
/// Mehrere Spieler: `{ keys = { x = 1 }, pad2 = { jump = true } }`
fn seats(t: &Table, acts: &Actions) -> R<Seats> {
    let mut all = [Seat::default(); SEATS.len()];
    for (s, n) in all.iter_mut().zip(SEATS) {
        if let Value::Table(t) = t.get(n)? {
            *s = seat(&t, acts)?;
        }
    }
    Ok(all.iter().any(|s| s.here).then(|| Arc::new(all)))
}
