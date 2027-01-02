use super::{
    R, TOPICS,
    access::Shared,
    code, component,
    debug::{self, Probe},
    error::{clean, err},
    fault::Faults,
    net::SharedNet,
    parts,
    require::{self, Read},
    shown, store,
    watch::Watch,
};
use crate::{assets::Assets, scene::SceneDesc, steering::Invented};
use anyhow::{Result, bail};
use mlua::{Function, Lua, LuaSerdeExt, MultiValue};
use std::{cell::RefCell, path::Path, rc::Rc};

pub(super) const PRELUDE: &str = include_str!("../../lua/prelude.luau");

pub struct Script {
    pub lua: Lua,
    pub watch: Watch,
    tick: RefCell<Option<Function>>,
    pub(super) draw: RefCell<Option<Function>>,
    pub(super) dispatch: Function,
    advance: Function,
    pub(super) paint: Function,
    pub(super) bot: Option<Function>,
    pub(super) wheel: RefCell<Option<Box<Invented>>>,
    pub files: Read,
    pub(super) probe: Option<Rc<Probe>>,
    opening: RefCell<Option<Function>>,
    pub(super) asleep: bool,
    from_start: Vec<String>,
}

impl Script {
    pub fn new(a: &Assets, w: &Shared, net: Option<&SharedNet>, file: &str) -> Result<Self> {
        Self::build(a, w, net, file).map_err(clean)
    }
    pub fn silent(a: &Assets, w: &Shared) -> Result<Self> {
        Self::begin(a, w, None, "silent", String::new(), vec![]).map_err(clean)
    }
    fn build(a: &Assets, w: &Shared, net: Option<&SharedNet>, file: &str) -> R<Self> {
        let src = match a.text(file) {
            Err(_) if file.starts_with("skald/") => format!("require(\"{file}\")"),
            Err(_) if SceneDesc::is_zone(a, &w.borrow().scene_name) => String::new(),
            t => t.map_err(err)?,
        };
        Self::begin(a, w, net, file, src, shown::screens(a))
    }
    fn begin(
        a: &Assets,
        w: &Shared,
        net: Option<&SharedNet>,
        file: &str,
        src: String,
        from_start: Vec<String>,
    ) -> R<Self> {
        let lua = Lua::new();
        lua.set_app_data(w.clone());
        lua.set_app_data(shown::Begun::new(&w.borrow(), a));
        if let Some(n) = net {
            lua.set_app_data(n.clone());
        }
        TOPICS.iter().try_for_each(|register| register(&lua))?;
        let files = Read::default();
        require::register(&lua, &a.packs, &a.unsaved, &files)?;
        parts::register(&lua, &a.packs)?;
        component::register(&lua, &a.packs, &files)?;
        lua.globals().set_safeenv(true);
        lua.set_compiler(code::plain());
        #[cfg(not(target_family = "wasm"))]
        if debug::attached() {
            lua.enable_jit(false);
        } else {
            super::hot::begin(&lua);
        }
        let watch = Watch::new(&lua);
        lua.globals().raw_set("_late", watch.late(&lua)?)?;
        let probe = Probe::open(&lua, &watch)?;
        let call = watch.call();
        code::run::<()>(&lua, "skald/prelude.luau", PRELUDE)?;
        store::wake(&lua)?;
        files.borrow_mut().extend(a.packs.path(file));
        drop(call);
        let g = lua.globals();
        let own = |n: &str| guarded(&probe, g.get(n)?);
        let s = Self {
            tick: Default::default(),
            draw: Default::default(),
            dispatch: own("_dispatch")?,
            advance: own("_advance")?,
            paint: own("_paint")?,
            bot: None,
            wheel: Default::default(),
            opening: RefCell::new(Some(guarded(&probe, code::load(&lua, file, &src)?)?)),
            asleep: false,
            from_start,
            watch,
            files,
            probe,
            lua: lua.clone(),
        };
        s.probe.iter().for_each(|p| p.ready());
        if s.probe.is_none() || debug::inside() {
            s.open()?;
        }
        Ok(s)
    }
    fn open(&self) -> R<()> {
        let Some(run) = self.opening.take() else { return Ok(()) };
        {
            let _call = self.watch.call();
            parts::wire(&self.lua, None, None)?;
            run.call::<()>(())?;
        }
        let _call = self.watch.call();
        let g = self.lua.globals();
        let f = |n: &str| g.get::<Option<Function>>(n)?.map(|f| guarded(&self.probe, f)).transpose();
        self.tick.replace(f("tick")?);
        self.draw.replace(f("draw")?);
        parts::wire(&self.lua, None, None)?;
        if let Some(start) = g.get::<Option<Function>>("start")? {
            g.get::<Function>("go")?.call::<()>(start)?;
        }
        shown::show(&self.lua, &self.from_start)
    }
    pub(super) fn is_closed(&self) -> bool {
        self.opening.borrow().is_some()
    }
    pub(super) fn awake(&self) -> Result<()> {
        if self.asleep {
            bail!(
                "The script is stopped, so nothing else can run in it. \
                 Let it go on first: F6 in the editor, otherwise skald debug go"
            );
        }
        Ok(())
    }
    pub(super) fn ready(&self) -> Result<()> {
        self.awake()?;
        self.open().map_err(clean)
    }
    pub(super) fn guarded(&self, f: Function) -> R<Function> {
        guarded(&self.probe, f)
    }
    #[cfg(feature = "debug")]
    pub(super) fn echo(&self) -> Self {
        Self {
            lua: self.lua.clone(),
            watch: self.watch.clone(),
            tick: Default::default(),
            draw: Default::default(),
            dispatch: self.dispatch.clone(),
            advance: self.advance.clone(),
            paint: self.paint.clone(),
            bot: None,
            wheel: Default::default(),
            files: self.files.clone(),
            probe: None,
            opening: Default::default(),
            asleep: true,
            from_start: vec![],
        }
    }
    pub fn tick(&self, w: &Shared) -> Result<()> {
        let _call = self.watch.call();
        let (dt, real) = {
            let w = w.borrow();
            (w.dt, w.input.dt.min(0.05))
        };
        let mut wrong = Faults::default();
        #[cfg(not(target_family = "wasm"))]
        wrong.hear(super::hot::forge(&self.lua));
        wrong.hear(component::sweep(&self.lua));
        wrong.hear(parts::wire(&self.lua, None, None));
        wrong.hear(self.advance.call::<()>((dt, real)));
        if let Some(t) = &*self.tick.borrow() {
            wrong.hear(t.call::<()>(dt));
        }
        wrong.end()
    }
    pub fn eval(&self, code: &str) -> Result<String> {
        self.ready()?;
        self.run(code).map_err(clean)
    }
    pub fn has_given(&self, id: u32) -> bool {
        super::entity::has_given(&self.lua, id)
    }
    pub fn json(&self, code: &str) -> Result<serde_json::Value> {
        self.ready()?;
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
fn guarded(probe: &Option<Rc<Probe>>, f: Function) -> R<Function> {
    probe.as_ref().map_or(Ok(f.clone()), |p| p.guard(f))
}
pub fn compile(p: &Path) -> Result<()> {
    let n = p.file_name().unwrap_or_default().to_string_lossy();
    let dir = p.parent().and_then(|d| d.file_name()).unwrap_or_default().to_string_lossy();
    syntax(&format!("{dir}/{n}"), &crate::files::read_to_string(p)?)
}
pub fn syntax(name: &str, text: &str) -> Result<()> {
    Lua::new().load(text).set_name(format!("={name}")).into_function().map(drop).map_err(clean)
}
