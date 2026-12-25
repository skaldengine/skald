//! Nach dem Schritt: Ereignisse der Welt an `on(…)` im Skript geben, danach `draw()` aufrufen.
use super::{
    R, Script,
    access::{Shared, V3},
    component,
    entity::handle,
    error::clean,
    fault::Faults,
    stir, store,
};
use crate::world::Event;
use anyhow::Result;
use mlua::{LuaSerdeExt, Table};

impl Script {
    pub fn after(&self, w: &Shared) -> Result<()> {
        let mut wrong = Faults::default();
        {
            let _call = self.watch.call();
            wrong.hear(super::camera::follow(&self.lua));
        }
        wrong.note(self.wire());
        self.react(w, &mut wrong);
        wrong.end()
    }
    /// Was mit einer Zone kam, bekommt seine Bauteile, bevor das Skript von ihr hört
    pub(super) fn wire(&self) -> Result<()> {
        let _call = self.watch.call();
        super::parts::wire(&self.lua, None, None).map_err(clean)
    }
    /// Gleich kommt eine andere Szene: Was sich etwas merken will, legt es jetzt in `store`
    pub fn leaving(&self) -> Result<()> {
        let _call = self.watch.call();
        let mut wrong = Faults::default();
        wrong.hear(self.dispatch.call::<()>("_leaving"));
        wrong.note(self.close());
        wrong.end()
    }
    fn react(&self, w: &Shared, wrong: &mut Faults) {
        let _call = self.watch.call();
        let mut events = std::mem::take(&mut w.borrow_mut().events);
        if let Some(seen) = &mut w.borrow_mut().witness {
            seen.extend_from_slice(&events);
        }
        for e in events.drain(..) {
            wrong.hear(self.describe(e).and_then(|e| self.dispatch.call::<()>(e)));
        }
        {
            // Die leere Liste geht zurück, damit nicht jedes Bild eine neue wächst. Dazu, was eben erst geschah
            let mut w = w.borrow_mut();
            events.append(&mut w.events);
            w.events = events;
        }
        wrong.hear(component::sweep(&self.lua));
        // Ein Server ohne Bild zeichnet nichts
        if !w.borrow().blind {
            if let Some(d) = &self.draw {
                wrong.hear(d.call::<()>(()));
            }
            wrong.hear(self.paint.call::<()>(()));
        }
        wrong.hear(store::turn(&self.lua));
    }
    /// Name des Ereignisses und seine Tabelle
    fn describe(&self, e: Event) -> R<(&'static str, Table)> {
        let t = self.lua.create_table()?;
        let h = |id| handle(&self.lua, id);
        let kind = match e {
            Event::Stir(s) => return stir::describe(&self.lua, s),
            Event::Anim { entity, name, value } => {
                (t.set("who", h(entity)?)?, t.set("name", name)?, t.set("value", value)?);
                "anim"
            }
            Event::Done { entity, clip } => {
                (t.set("who", h(entity)?)?, t.set("clip", clip)?);
                "done"
            }
            Event::Hit { entity, target, key, pos, dir } => {
                (t.set("who", h(entity)?)?, t.set("target", h(target)?)?, t.set("key", key)?);
                (t.set("pos", V3(pos))?, t.set("dir", V3(dir))?);
                "hit"
            }
            Event::Step { entity, pos, force, on } => {
                (t.set("who", h(entity)?)?, t.set("pos", V3(pos))?, t.set("force", force)?);
                if on != 0 {
                    t.set("on", h(on)?)?;
                }
                "step"
            }
            Event::Note { kind, who, by, pos, name, value } => {
                (t.set("pos", V3(pos))?, t.set("name", name)?, t.set("value", value)?);
                for (k, id) in [("who", who), ("by", by)].into_iter().filter(|e| e.1 != 0) {
                    t.set(k, h(id)?)?;
                }
                super::car::describe(kind, &t, by)?;
                kind
            }
            Event::Language { now } => {
                t.set("now", now)?;
                "language"
            }
            Event::Splash { entity, pos, speed, size } => {
                (t.set("who", h(entity)?)?, t.set("pos", V3(pos))?);
                (t.set("speed", speed)?, t.set("size", size)?);
                "splash"
            }
            Event::Tape { name, data } => {
                (t.set("name", name)?, t.set("data", self.lua.to_value(&data)?)?);
                "tape"
            }
            Event::Setting { key } => {
                t.set("key", key)?;
                "setting"
            }
            Event::Traverse { entity, what, value, speed } => {
                (t.set("who", h(entity)?)?, t.set("what", what)?);
                (t.set("value", value)?, t.set("speed", speed)?);
                "traverse"
            }
            Event::Pair { name, a, b, what } => {
                (t.set("a", h(a)?)?, t.set("b", h(b)?)?);
                (t.set("name", name)?, t.set("what", what)?);
                "pair"
            }
            Event::Say { entity, sound, text, secs } => {
                (t.set("who", h(entity)?)?, t.set("sound", sound)?, t.set("text", text)?, t.set("secs", secs)?);
                "say"
            }
            Event::Zone { name, here } => {
                (t.set("name", name)?, t.set("here", here)?);
                "zone"
            }
            Event::Region { name, here, view } => {
                (t.set("name", name)?, t.set("here", here)?, t.set("view", view + 1)?);
                "region"
            }
            Event::Sim { kind, id, pos, name, count } => {
                (t.set("kind", kind)?, t.set("id", id as f64)?, t.set("pos", V3(pos))?);
                (t.set("name", name)?, t.set("count", count)?);
                "sim"
            }
            Event::Refused { what, why } => {
                (t.set("what", what)?, t.set("why", why)?);
                "refused"
            }
            Event::Lightning { pos, distance, ground } => {
                (t.set("pos", V3(pos))?, t.set("distance", distance)?, t.set("ground", ground)?);
                "lightning"
            }
            Event::Thunder { pos, distance, volume } => {
                (t.set("pos", V3(pos))?, t.set("distance", distance)?, t.set("volume", volume)?);
                "thunder"
            }
        };
        Ok((kind, t))
    }
}
