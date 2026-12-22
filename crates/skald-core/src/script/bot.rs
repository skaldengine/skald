//! Testspieler: ein Skript aus `bots/`, das statt der Tastatur die Eingaben liefert.
use super::{R, Script, error::clean};
use crate::{
    assets::Assets,
    input::{ACTIONS, Input},
};
use anyhow::{Context, Result};
use mlua::{Table, Value};
use std::time::Instant;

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
    /// Eingabe vom Bot: { x, y, look_x, look_y, attack = true, … }
    pub fn bot_input(&self, dt: f32) -> Result<Option<Input>> {
        self.bot_run(dt).map_err(clean)
    }
    fn bot_run(&self, dt: f32) -> R<Option<Input>> {
        let Some(b) = &self.bot else { return Ok(None) };
        self.clock.set(Instant::now());
        let t: Option<Table> = b.call(dt)?;
        let mut i = Input { dt, pad: true, ..Default::default() };
        if let Some(t) = t {
            let f = |k: &str| t.get::<Option<f32>>(k).map(|v| v.unwrap_or(0.0));
            (i.mv.x, i.mv.y, i.look.x, i.look.y) = (f("x")?, f("y")?, f("look_x")?, f("look_y")?);
            for a in ACTIONS {
                if t.get::<Option<bool>>(a)? == Some(true) {
                    i.set(a);
                }
            }
        }
        Ok(Some(i))
    }
}
