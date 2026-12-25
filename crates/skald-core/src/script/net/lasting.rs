//! Eine Welt, die bleibt: was Skripte davon sehen (`net.world`, `p.kept`, `net.command`), und der Augenblick am Ende
//! eines Schrittes, in dem gesichert wird. Bis dahin steht `p.kept` als Tabelle bei Luau, danach auch bei der Engine.
use super::{
    super::{
        Game, R, Script,
        access::{Shared, V3, with},
        error::{bad, clean, err},
        game::{SEED, build, run},
        store::saveable,
    },
    NetU, SharedNet,
    lift::{lift, lift_alone},
    net,
    player::PlayerU,
};
use crate::{
    assets::Assets,
    net::{Halt, HostOpts, Lasting, Net, Spot},
    save::Remember,
    world::World,
};
use anyhow::{Context, Result};
use mlua::{Lua, LuaSerdeExt, Table, UserDataFields, UserDataMethods, Value, serde::SerializeOptions};
use serde_json::Map;
use std::path::Path;

/// `p.kept` aller, die da sind, nach ihrer Nummer
#[derive(Clone)]
struct Purses(Table);

fn purses(lua: &Lua) -> R<Table> {
    if let Some(p) = lua.app_data_ref::<Purses>() {
        return Ok(p.0.clone());
    }
    let t = lua.create_table()?;
    lua.set_app_data(Purses(t.clone()));
    Ok(t)
}
fn may(n: &Net) -> R<()> {
    if n.rules.roll() {
        return bad("p.kept does not exist with model = \"rollback\"");
    }
    match n.leads() {
        true => Ok(()),
        false => bad("p.kept: only the server knows it. Send what a player may see, or put it into [thing.…]"),
    }
}
pub(super) fn kept(lua: &Lua, p: &PlayerU) -> R<Table> {
    let all = purses(lua)?;
    if let Some(t) = all.raw_get::<Option<Table>>(p.serial)? {
        return Ok(t);
    }
    let v = net(lua, |n| {
        may(n)?;
        Ok(n.known(p.seat, p.serial).map(|p| p.kept.clone()).unwrap_or_default())
    })?;
    // Listen ohne Kennzeichen, damit table.clone mit ihnen geht
    let plain = SerializeOptions::new().set_array_metatable(false).serialize_none_to_null(false);
    let t = match lua.to_value_with(&v, plain.serialize_unit_to_null(false))? {
        Value::Table(t) => t,
        _ => lua.create_table()?,
    };
    all.raw_set(p.serial, &t)?;
    Ok(t)
}
pub(super) fn set_kept(lua: &Lua, p: &PlayerU, t: Table) -> R<()> {
    net(lua, |n| may(n))?;
    purses(lua)?.raw_set(p.serial, t)
}
pub(super) fn last(lua: &Lua, p: &PlayerU) -> R<Option<Table>> {
    let Some(s) = net(lua, |n| Ok(n.known(p.seat, p.serial).and_then(|p| p.last.clone())))? else { return Ok(None) };
    let t = lua.create_table()?;
    t.set("scene", s.scene)?;
    t.set("pos", V3(s.pos.into()))?;
    t.set("yaw", s.yaw)?;
    Ok(Some(t))
}
/// Wo seine Figur steht, wenn es für ihn etwas zu merken gibt
pub(super) fn spot(lua: &Lua, n: &SharedNet, figure: Option<u32>) -> Option<Spot> {
    let figure = figure.filter(|_| n.borrow().lasting.is_some())?;
    let at = |w: &mut World| {
        let e = w.get(figure)?;
        let yaw = e.char.as_ref().map_or(0.0, |c| c.yaw);
        Some(Spot { scene: w.scene_name.clone(), pos: e.pos.to_array(), yaw })
    };
    with(lua, at).ok().flatten()
}
/// Die Engine merkt sich von einem Mitspieler, was jetzt gilt
pub(super) fn remember(lua: &Lua, n: &SharedNet, serial: u32, spot: Option<Spot>) {
    let read = || -> R<Option<serde_json::Value>> {
        let t = purses(lua)?.raw_get::<Option<Table>>(serial)?;
        let Some(t) = t.map(Value::Table) else { return Ok(None) };
        saveable(&t, "p.kept")?;
        lua.from_value(t).map(Some)
    };
    // Es gilt weiter, was zuletzt gut war: Wegen eines falschen Wertes soll nicht die ganze Welt ungesichert bleiben
    let kept = read().unwrap_or_else(|e| {
        log::error!("p.kept cannot be saved, only numbers, texts, booleans and tables of them can be: {}", clean(e));
        None
    });
    n.borrow_mut().remember_player(serial, kept, spot);
}
pub(super) fn forget(lua: &Lua, serial: u32) -> R<()> {
    purses(lua)?.raw_set(serial, Value::Nil)
}
/// Aus dem laufenden Spiel wird ein Server. `world`: Er führt diese Welt weiter
pub(super) fn host(lua: &Lua, o: HostOpts, world: Option<&str>) -> R<()> {
    if let Some(name) = world {
        // Solange etwas anzuheben ist, gehört sie noch niemandem: Geht es schief, bleibt auf der Platte alles, wie es war
        let mut l = net(lua, |n| n.open_world(name).map(|_| n.lasting.take()).map_err(err))?;
        l.iter_mut().try_for_each(|l| lift(lua, l))?;
        net(lua, |n| {
            n.lasting = l;
            Ok(())
        })?;
    }
    net(lua, |n| {
        if let Err(e) = n.host(o) {
            // Sonst hielte dieses Programm eine Welt offen, in der niemand ist
            n.lasting.take_if(|_| world.is_some());
            return Err(err(e));
        }
        with(lua, |w| n.begin_world(w))
    })
}
pub(super) fn fields<F: UserDataFields<NetU>>(f: &mut F) {
    f.add_field_method_get("world", |lua, _| {
        net(lua, |n| {
            let Some(l) = n.lasting.as_deref().filter(|_| n.leads()) else { return Ok(None) };
            let t = lua.create_table()?;
            t.set("name", &l.name[..])?;
            t.set("new", l.version.is_none())?;
            t.set("version", l.version)?;
            t.set("age", l.age)?;
            t.set("away", l.away)?;
            t.set("locked", l.shut)?;
            t.set("people", l.people.len())?;
            Ok(Some(t))
        })
    });
}
pub(super) fn methods<M: UserDataMethods<NetU>>(m: &mut M) {
    m.add_method("command", |lua, _, t: String| {
        net(lua, |n| if n.replaying { Ok(()) } else { n.command(&t).or_else(bad) })
    });
}
impl Script {
    /// Was Skripte über Mitspieler behalten wollen, bevor dieses Luau verschwindet oder die Welt gesichert wird
    pub fn net_remember(&self, n: &SharedNet) {
        let all = n.borrow().residents();
        for (serial, figure) in all {
            let s = spot(&self.lua, n, figure);
            remember(&self.lua, n, serial, s);
        }
    }
    /// Am Ende eines Schrittes: Ist es Zeit, wird die Welt gesichert. `last`: auf jeden Fall
    pub fn net_keep(&self, n: &SharedNet, w: &Shared, last: bool) -> Result<()> {
        if !n.borrow_mut().is_due(last) {
            return Ok(());
        }
        // Bausteine legen in `store` ab, was sie sonst erst beim Speichern hineinschreiben
        let told = self.lua.create_table().and_then(|t| {
            let _call = self.watch.call();
            t.set("slot", "world")?;
            self.dispatch.call::<()>(("saving", t))
        });
        self.net_remember(n);
        n.borrow_mut().keep_world(&mut w.borrow_mut());
        told.map_err(clean)
    }
}
impl Game {
    /// Eine Welt, die bleibt, aus ihrem Ordner. Gibt es sie noch nicht, beginnt sie, und zwar in `scene`
    pub fn lasting(a: &Assets, scene: Option<&str>, dir: &Path) -> Result<Self> {
        let mut l = Lasting::open(dir, (a.info.save.version, a.info.version.clone()))?;
        lift_alone(a, &mut l)?;
        let new = || (scene.unwrap_or(&a.info.start).to_string(), Map::new());
        let (scene, store) = l.begin.take().unwrap_or_else(new);
        let mut w = build(a, &scene, SEED)?;
        w.store = store.clone();
        w.memory.remember = Remember::All;
        let running = run(a, w, None, Some(l))?;
        let g = Self::running(a, running, scene, store, SEED);
        g.net.as_ref().context("a world that stays needs a net.toml in the game: skald docs networking")?;
        Ok(g)
    }
    /// Andere dürfen beitreten. `world`: Die Welt bleibt, unter diesem Namen bei den Spielständen
    pub fn host(&self, o: HostOpts, world: Option<&str>) -> Result<()> {
        host(&self.script.lua, o, world).map_err(clean)
    }
    /// Zum letzten Mal sichern und auflegen. Zurück kommt es erst, wenn alles auf der Platte ist
    pub fn close_world(&mut self, halt: Halt) -> Result<()> {
        let (told, saved) = self.end_world(halt);
        if let (Err(e), true) = (&told, saved.is_err()) {
            log::error!("{e:#}");
        }
        saved.and(told)
    }
    fn end_world(&mut self, halt: Halt) -> (Result<()>, Result<()>) {
        let Some(n) = self.net.clone().filter(|n| n.borrow().lasting.is_some()) else { return (Ok(()), Ok(())) };
        let told = self.script.net_keep(&n, &self.world, true);
        let saved = n.borrow_mut().close_world(halt);
        (told, saved)
    }
    /// Nach einem Fehler im Skript kam der Schritt nicht bis zum Sichern. Fällig ist es trotzdem
    pub fn keep_after_error(&mut self) -> Result<()> {
        let n = self.net.clone();
        n.map_or(Ok(()), |n| self.script.net_keep(&n, &self.world, false))
    }
    /// Am Ende eines Schrittes, wenn das Spiel mit anderen läuft
    pub(in crate::script) fn keep_world(&mut self, n: &SharedNet) -> Result<()> {
        if n.borrow().lasting.is_none() {
            return Ok(());
        }
        self.script.net_keep(n, &self.world, false)?;
        // Ein Server ohne Bild fragt selbst danach
        let halt = {
            let mut n = n.borrow_mut();
            if n.can_halt { None } else { n.halt.take() }
        };
        let Some(h) = halt else { return Ok(()) };
        let (told, saved) = self.end_world(h);
        if let Err(e) = saved {
            log::error!("{e:#}");
        }
        told
    }
}
