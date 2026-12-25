//! Wann in einem Bild was an der Reihe ist: Meldungen, dann die Figuren der Spieler, dann das Skript wie immer.
use super::{
    super::{
        R, Script,
        access::Shared,
        entity::handle,
        error::{bad, clean},
        fault::Faults,
    },
    Hooks, SharedNet,
    heap::Heap,
    lasting, lobby,
    player::{data, forget, who},
    seat, someone,
    value::give,
};
use crate::net::Deed;
use anyhow::{Context, Result};
use mlua::{Function, IntoLua, MultiValue, Value};

/// So viele Meldungen in einem Bild sind keine Absicht mehr
const FLOOD: usize = 20_000;

impl Script {
    /// Vor dem Skript
    pub fn net_begin(&self, n: &SharedNet, w: &Shared) -> Result<()> {
        let _call = self.watch.call();
        let mut wrong = Faults::default();
        n.borrow_mut().before(&mut w.borrow_mut());
        self.deliver(n, &mut wrong);
        wrong.hear(self.wishes(n, w));
        self.walk(n, w, &mut wrong);
        self.deliver(n, &mut wrong);
        wrong.end()
    }
    /// Nach dem Skript: Was es geändert und geschickt hat, erfährt es noch im selben Bild
    pub fn net_end(&self, n: &SharedNet) -> Result<()> {
        let _call = self.watch.call();
        let mut wrong = Faults::default();
        self.deliver(n, &mut wrong);
        wrong.end()
    }
    fn walk(&self, n: &SharedNet, w: &Shared, wrong: &mut Faults) {
        let f = self.lua.app_data_ref::<Hooks>().map(|h| h.walk.clone());
        loop {
            let Some(j) = n.borrow_mut().job(&mut w.borrow_mut()) else { return };
            if let Some(f) = &f {
                let p = seat(&n.borrow(), j.player);
                let call = || f.call::<()>((handle(&self.lua, j.ent)?, someone(&self.lua, p)?, j.dt));
                wrong.hear(call());
            }
            n.borrow_mut().moved(j, &mut w.borrow_mut());
        }
    }
    /// Ein Schritt im Modell `rollback`: Nur wohin sagt das Skript hier, gegangen wird mit allen anderen
    pub fn net_turn(&self, n: &SharedNet, w: &Shared, t: u32) -> Result<()> {
        let _call = self.watch.call();
        let mut wrong = Faults::default();
        n.borrow_mut().turn(&mut w.borrow_mut(), t);
        self.deliver(n, &mut wrong);
        let dt = w.borrow().dt;
        let all = if dt > 0.0 { n.borrow().walkers(&w.borrow()) } else { vec![] };
        let f = self.lua.app_data_ref::<Hooks>().map(|h| h.walk.clone());
        for (k, ent) in all {
            let Some(f) = &f else { break };
            let p = seat(&n.borrow(), k);
            let call = || f.call::<()>((handle(&self.lua, ent)?, someone(&self.lua, p)?, dt));
            wrong.hear(call());
        }
        self.deliver(n, &mut wrong);
        wrong.end()
    }
    /// Alles, was dieses Skript sich gemerkt hat
    pub fn net_heap(&self) -> Result<Heap> {
        let roots = self.lua.create_table().and_then(|t| {
            t.push(self.lua.globals())?;
            t.push(super::super::require::loaded(&self.lua))?;
            t.push(data(&self.lua)?)?;
            Ok(t)
        });
        let h = roots.and_then(|t| Heap::take(&self.lua, &t)).map_err(clean)?;
        h.context("with model = \"rollback\" nothing may wait: use net.after(seconds, f) instead of wait() and tween()")
    }
    pub fn net_go_back(&self, h: &Heap) -> Result<()> {
        h.put(&self.lua).map_err(clean)
    }
    fn deliver(&self, n: &SharedNet, wrong: &mut Faults) {
        let f = self.lua.app_data_ref::<Hooks>().map(|h| h.hear.clone());
        let mut count = 0;
        loop {
            let (all, games) = {
                let mut n = n.borrow_mut();
                (std::mem::take(&mut n.deeds), std::mem::take(&mut n.lobby.news))
            };
            let Some(f) = &f else { return };
            if games {
                let t = lobby::games(&self.lua, &n.borrow());
                wrong.hear(t.and_then(|t| f.call::<()>(("games", t))));
            }
            if all.is_empty() {
                return;
            }
            count += all.len();
            if count > FLOOD {
                wrong.hear(bad::<()>("net.on: the functions cause each other without an end"));
                return;
            }
            for d in all {
                wrong.hear(self.deed(n, f, d));
            }
        }
    }
    fn deed(&self, n: &SharedNet, f: &Function, d: Deed) -> R<()> {
        let lua = &self.lua;
        let sit = |k: usize| {
            let p = seat(&n.borrow(), k);
            someone(lua, p)
        };
        let watches = |k: usize| n.borrow().is_watcher(k);
        match d {
            // Wer zusieht, will keine Figur und fehlt niemandem
            Deed::Join(k) if watches(k) => f.call(("watch", sit(k)?)),
            Deed::Join(k) => {
                f.call::<()>(("join", sit(k)?))?;
                f.call(("player", sit(k)?, true))
            }
            Deed::Lost(k) | Deed::Back(k) | Deed::Player(k, ..) if watches(k) => Ok(()),
            Deed::Lost(k) => f.call(("lost", sit(k)?)),
            Deed::Back(k) => f.call(("back", sit(k)?)),
            Deed::Leave(k, why, serial) => {
                let p = who(lua, k, serial)?;
                // Das Skript räumt seine Figur vielleicht gleich weg, und in `leave` ändert es noch, was von ihm bleibt
                let figure = n.borrow().known(k, serial).and_then(|p| p.figure);
                let spot = lasting::spot(lua, n, figure);
                let told = if watches(k) {
                    f.call::<()>(("unwatch", p, why))
                } else {
                    f.call::<()>(("leave", &p, why)).and_then(|_| f.call::<()>(("player", p, false)))
                };
                lasting::remember(lua, n, serial, spot);
                told?;
                forget(lua, serial)
            }
            Deed::Player(k, here, serial) => {
                f.call::<()>(("player", who(lua, k, serial)?, here))?;
                if here { Ok(()) } else { forget(lua, serial) }
            }
            Deed::Takeover => f.call("takeover"),
            Deed::Answer(t) => f.call(("answer", t)),
            Deed::Room(code, why) => f.call(("room", code, why)),
            Deed::Closed(why) => f.call(("closed", why)),
            Deed::Denied(n, why) => f.call(("denied", n + 1, why)),
            Deed::State { field, new, old } => {
                let all = {
                    let n = n.borrow();
                    let name = n.rules.state().fields[field + 1].name.clone();
                    ("state", name, give(lua, &n, &new)?, give(lua, &n, &old)?)
                };
                f.call(all)
            }
            Deed::Field { ent, field, new, old } => {
                let all = {
                    let n = n.borrow();
                    let name = n.stage.field_name(ent, field).to_string();
                    ("field", handle(lua, ent)?, name, give(lua, &n, &new)?, give(lua, &n, &old)?)
                };
                f.call(all)
            }
            Deed::Say { message, from, to, args } => {
                let from = from.map_or(Ok(Value::Nil), sit)?;
                let mut all = MultiValue::new();
                {
                    let n = n.borrow();
                    all.push_back(n.rules.messages[message].name.as_str().into_lua(lua)?);
                    all.push_back(from);
                    for v in &args {
                        all.push_back(give(lua, &n, v)?);
                    }
                }
                n.borrow_mut().mates.hearer = to;
                let done = f.call(all);
                n.borrow_mut().mates.hearer = None;
                done
            }
        }
    }
}
