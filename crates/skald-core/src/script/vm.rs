//! Ein laufendes Skript: übersetzen, starten, in jedem Bild aufrufen, Luau-Text ausführen.
use super::{
    R, TOPICS,
    access::Shared,
    code,
    error::{clean, err},
    files::{self, Read},
    net::SharedNet,
    parts,
};
use crate::{assets::Assets, scene::SceneDesc};
use anyhow::Result;
use mlua::{Function, Lua, LuaSerdeExt, MultiValue, VmState};
use std::{
    cell::Cell,
    path::Path,
    rc::Rc,
    time::{Duration, Instant},
};

const PRELUDE: &str = include_str!("../../lua/prelude.luau");

pub struct Script {
    pub lua: Lua,
    /// Beginn des laufenden Aufrufs
    pub(super) clock: Rc<Cell<Instant>>,
    tick: Option<Function>,
    pub(super) draw: Option<Function>,
    pub(super) dispatch: Function,
    advance: Function,
    /// Zeichnet, was mitgelieferte Bausteine mit `on_draw` angemeldet haben
    pub(super) paint: Function,
    pub(super) bot: Option<Function>,
    pub files: Read,
}

impl Script {
    pub fn new(a: &Assets, w: &Shared, net: Option<&SharedNet>, file: &str) -> Result<Self> {
        Self::build(a, w, net, file).map_err(clean)
    }
    /// Ohne das Skript der Szene: für eine Welt, die nur angesehen und bearbeitet wird
    pub fn silent(a: &Assets, w: &Shared) -> Result<Self> {
        Self::begin(a, w, None, "silent", String::new()).map_err(clean)
    }
    fn build(a: &Assets, w: &Shared, net: Option<&SharedNet>, file: &str) -> R<Self> {
        let src = match a.text(file) {
            // Eine Zone braucht kein eigenes Skript, auch wenn man sie einzeln ansieht
            Err(_) if SceneDesc::is_zone(a, &w.borrow().scene_name) => String::new(),
            t => t.map_err(err)?,
        };
        Self::begin(a, w, net, file, src)
    }
    fn begin(a: &Assets, w: &Shared, net: Option<&SharedNet>, file: &str, src: String) -> R<Self> {
        let lua = Lua::new();
        lua.set_app_data(w.clone());
        if let Some(n) = net {
            lua.set_app_data(n.clone());
        }
        TOPICS.iter().try_for_each(|register| register(&lua))?;
        let files = Read::default();
        files::register(&lua, &a.packs, &files)?;
        parts::register(&lua, &a.packs)?;
        let clock = watch(&lua);
        code::chunk(&lua, "skald/prelude.luau", PRELUDE).exec()?;
        files.borrow_mut().push(a.packs.path(file));
        // Schon beim Lesen des Skripts soll parts.of(…) etwas finden
        parts::wire(&lua, None)?;
        code::chunk(&lua, file, &src).exec()?;
        let g = lua.globals();
        let f = |n: &str| g.get::<Option<Function>>(n);
        let s = Self {
            tick: f("tick")?,
            draw: f("draw")?,
            dispatch: g.get("_dispatch")?,
            advance: g.get("_advance")?,
            paint: g.get("_paint")?,
            bot: None,
            clock,
            files,
            lua: lua.clone(),
        };
        parts::wire(&lua, None)?;
        if let Some(st) = f("start")? {
            s.clock.set(Instant::now());
            // start() darf wait() benutzen
            g.get::<Function>("go")?.call::<()>(st)?;
        }
        Ok(s)
    }
    pub fn tick(&self, w: &Shared) -> Result<()> {
        self.clock.set(Instant::now());
        let (dt, real) = {
            let w = w.borrow();
            (w.dt, w.input.dt.min(0.05))
        };
        parts::wire(&self.lua, None).map_err(clean)?;
        self.advance.call::<()>((dt, real)).map_err(clean)?;
        if let Some(t) = &self.tick {
            t.call::<()>(dt).map_err(clean)?;
        }
        Ok(())
    }
    /// Beliebigen Luau-Text ausführen, Ergebnis als Text.
    pub fn eval(&self, code: &str) -> Result<String> {
        self.run(code).map_err(clean)
    }
    /// Luau ausführen, das eine Tabelle aus einfachen Werten liefert
    pub fn json(&self, code: &str) -> Result<serde_json::Value> {
        self.clock.set(Instant::now());
        let v = self.lua.load(code).set_name("=eval").eval::<mlua::Value>();
        v.and_then(|v| self.lua.from_value(v)).map_err(clean)
    }
    fn run(&self, code: &str) -> R<String> {
        self.clock.set(Instant::now());
        let v: MultiValue = self.lua.load(code).set_name("=eval").eval()?;
        let show: Function = self.lua.globals().get("_show")?;
        Ok(v.into_iter().map(|v| show.call::<String>(v)).collect::<R<Vec<_>>>()?.join(" "))
    }
}
/// Endlosschleifen abbrechen. Die Uhr wird vor jedem Aufruf neu gestellt. Es zählt nur Zeit im Skript selbst: Lädt es
/// etwas oder kommt der Prozess auf einem vollen PC nicht dran, rückt die Uhr mit vor.
fn watch(lua: &Lua) -> Rc<Cell<Instant>> {
    let clock = Rc::new(Cell::new(Instant::now()));
    let c = clock.clone();
    let last = Cell::new(Instant::now());
    lua.set_interrupt(move |_| {
        let idle = last.replace(Instant::now()).elapsed().saturating_sub(Duration::from_millis(20));
        // Vor dem Aufruf vergangene Zeit steckt schon nicht in der Uhr
        c.set((c.get() + idle).min(Instant::now()));
        if c.get().elapsed() > Duration::from_secs(3) {
            return Err(mlua::Error::runtime(
                "the script runs for more than 3 s: probably an endless loop without wait()",
            ));
        }
        Ok(VmState::Continue)
    });
    clock
}

/// Nur übersetzen, nicht ausführen: findet Schreibfehler.
pub fn compile(p: &Path) -> Result<()> {
    let n = p.file_name().unwrap_or_default().to_string_lossy();
    let dir = p.parent().and_then(|d| d.file_name()).unwrap_or_default().to_string_lossy();
    Lua::new()
        .load(crate::files::read_to_string(p)?)
        .set_name(format!("={dir}/{n}"))
        .into_function()
        .map(drop)
        .map_err(clean)
}
