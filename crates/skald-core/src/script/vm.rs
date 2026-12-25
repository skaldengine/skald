//! Ein laufendes Skript: übersetzen, starten, in jedem Bild aufrufen, Luau-Text ausführen.
use super::{
    R, TOPICS,
    access::Shared,
    code, component,
    error::{clean, err},
    fault::Faults,
    net::SharedNet,
    parts,
    require::{self, Read},
    store,
    watch::Watch,
};
use crate::{assets::Assets, scene::SceneDesc};
use anyhow::Result;
use mlua::{Function, Lua, LuaSerdeExt, MultiValue};
use std::path::Path;

pub(super) const PRELUDE: &str = include_str!("../../lua/prelude.luau");

pub struct Script {
    pub lua: Lua,
    /// Bricht Endlosschleifen ab und weiß, wo die Zeit bleibt
    pub watch: Watch,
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
            Err(_) if file.starts_with("skald/") => format!("require(\"{file}\")"),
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
        require::register(&lua, &a.packs, &a.unsaved, &files)?;
        parts::register(&lua, &a.packs)?;
        component::register(&lua, &a.packs, &files)?;
        // Rechnet mit den Funktionen von `math` und `vector` ohne Umweg, siehe `code`. SKALD_JIT=0 zum Vergleichen
        lua.globals().set_safeenv(true);
        lua.set_compiler(code::plain());
        lua.enable_jit(std::env::var_os("SKALD_JIT").is_none_or(|v| v != "0"));
        let watch = Watch::new(&lua);
        lua.globals().raw_set("_late", watch.late(&lua)?)?;
        let call = watch.call();
        code::chunk(&lua, "skald/prelude.luau", PRELUDE).exec()?;
        store::wake(&lua)?;
        files.borrow_mut().extend(a.packs.path(file));
        // Schon beim Lesen des Skripts soll parts.of(…) etwas finden
        parts::wire(&lua, None, None)?;
        code::chunk(&lua, file, &src).exec()?;
        drop(call);
        let g = lua.globals();
        let f = |n: &str| g.get::<Option<Function>>(n);
        let s = Self {
            tick: f("tick")?,
            draw: f("draw")?,
            dispatch: g.get("_dispatch")?,
            advance: g.get("_advance")?,
            paint: g.get("_paint")?,
            bot: None,
            watch,
            files,
            lua: lua.clone(),
        };
        let call = s.watch.call();
        parts::wire(&lua, None, None)?;
        if let Some(st) = f("start")? {
            // start() darf wait() benutzen
            g.get::<Function>("go")?.call::<()>(st)?;
        }
        drop(call);
        Ok(s)
    }
    pub fn tick(&self, w: &Shared) -> Result<()> {
        let _call = self.watch.call();
        let (dt, real) = {
            let w = w.borrow();
            (w.dt, w.input.dt.min(0.05))
        };
        let mut wrong = Faults::default();
        wrong.hear(component::sweep(&self.lua));
        wrong.hear(parts::wire(&self.lua, None, None));
        wrong.hear(self.advance.call::<()>((dt, real)));
        if let Some(t) = &self.tick {
            wrong.hear(t.call::<()>(dt));
        }
        wrong.end()
    }
    /// Beliebigen Luau-Text ausführen, Ergebnis als Text.
    pub fn eval(&self, code: &str) -> Result<String> {
        self.run(code).map_err(clean)
    }
    /// Luau ausführen, das eine Tabelle aus einfachen Werten liefert
    pub fn json(&self, code: &str) -> Result<serde_json::Value> {
        let _call = self.watch.call();
        let v = self.lua.load(code).set_name("=eval").eval::<mlua::Value>();
        v.and_then(|v| self.lua.from_value(v)).map_err(clean)
    }
    fn run(&self, code: &str) -> R<String> {
        let _call = self.watch.call();
        let v: MultiValue = self.lua.load(code).set_name("=eval").eval()?;
        store::settle(&self.lua)?;
        let show: Function = self.lua.globals().get("_show")?;
        Ok(v.into_iter().map(|v| show.call::<String>(v)).collect::<R<Vec<_>>>()?.join(" "))
    }
}
/// Nur übersetzen, nicht ausführen: findet Schreibfehler.
pub fn compile(p: &Path) -> Result<()> {
    let n = p.file_name().unwrap_or_default().to_string_lossy();
    let dir = p.parent().and_then(|d| d.file_name()).unwrap_or_default().to_string_lossy();
    syntax(&format!("{dir}/{n}"), &crate::files::read_to_string(p)?)
}
/// Dasselbe für einen Text, der noch nicht gespeichert ist. `name` steht in der Meldung vor der Zeile
pub fn syntax(name: &str, text: &str) -> Result<()> {
    Lua::new().load(text).set_name(format!("={name}")).into_function().map(drop).map_err(clean)
}
