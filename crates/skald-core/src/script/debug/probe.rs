use super::{
    super::{R, SharedNet, access::Shared, watch::Watch},
    desk, hooks,
    pace::Pace,
};
use mlua::{Function, IntoLua, Lua, Table, Thread, Value, ffi, lua_State};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashSet},
    ptr::null_mut,
    rc::Rc,
};

const SHIM: &str = include_str!("shim.luau");

pub(in crate::script) struct Probe {
    pub(super) lua: Lua,
    pub(super) main: *mut lua_State,
    pub(super) watch: Watch,
    pub(super) all: RefCell<BTreeSet<usize>>,
    pub(super) running: RefCell<Vec<*mut lua_State>>,
    aux: Thread,
    shim: Table,
    known: RefCell<HashSet<String>>,
    chunks: RefCell<Vec<(String, Function)>>,
}

impl Probe {
    pub fn open(lua: &Lua, watch: &Watch) -> R<Option<Rc<Self>>> {
        if !desk::attached() {
            return Ok(None);
        }
        let g = lua.globals();
        g.raw_set("_fault", lua.create_function(hooks::fault)?)?;
        g.raw_set("_caught", lua.create_function(hooks::caught)?)?;
        let aux = lua.create_thread(lua.load("").into_function()?)?;
        let shim = lua.load(SHIM).set_name("=skald/debug").eval()?;
        let mut main = null_mut();
        unsafe { lua.exec_raw::<()>((), |st| main = ffi::lua_mainthread(st))? };
        let p = Rc::new(Self {
            lua: lua.clone(),
            main,
            watch: watch.clone(),
            all: Default::default(),
            running: Default::default(),
            aux,
            shim,
            known: Default::default(),
            chunks: Default::default(),
        });
        desk::with(|d| {
            d.probes.borrow_mut().push((main as usize, Rc::downgrade(&p)));
            hooks::hang(main);
            hooks::watch_steps(main, d.pace.get() != Pace::Run);
        });
        Ok(Some(p))
    }
    pub fn ready(&self) {
        let g = self.lua.globals();
        let names = g.pairs::<Value, Value>().flatten();
        self.known.borrow_mut().extend(names.filter_map(|(k, _)| Some(k.as_string()?.to_string_lossy())));
    }
    pub(super) fn is_own(&self, global: &str) -> bool {
        !self.known.borrow().contains(global)
    }
    pub fn guard(&self, f: Function) -> R<Function> {
        self.shim.get::<Function>("guard")?.call(f)
    }
    pub(super) fn entries(&self, t: &Table, most: usize) -> R<(Vec<(Value, Value)>, usize, Value)> {
        let (list, n, meta): (Table, usize, Value) = self.shim.get::<Function>("open")?.call((t, most))?;
        let pair = |p: R<Table>| p.and_then(|p| Ok((p.raw_get(1)?, p.raw_get(2)?)));
        Ok((list.sequence_values::<Table>().map(pair).collect::<R<_>>()?, n, meta))
    }
    pub(super) fn scope(&self, vars: &Table, known: &Table, changed: &Table) -> R<Table> {
        self.shim.get::<Function>("scope")?.call((vars, known, changed, self.lua.globals()))
    }
    fn learn(&self, name: &str, f: &Function) {
        self.chunks.borrow_mut().push((name.into(), f.clone()));
        let Some(sets) = desk::with(|d| d.breaks.borrow().get(name).cloned()) else { return };
        for s in sets.iter() {
            s.at.set(self.put(f, s.what.line, true).unwrap_or_default());
        }
    }
    pub(super) fn mark(&self, file: &str, lines: &[u32], on: bool) {
        for (_, f) in self.chunks.borrow().iter().filter(|c| c.0 == file) {
            lines.iter().for_each(|l| _ = self.put(f, *l, on));
        }
    }
    fn put(&self, f: &Function, line: u32, on: bool) -> Option<u32> {
        let mut at = -1;
        let set = |st| at = unsafe { ffi::lua_breakpoint(st, -1, line as i32, on as i32) };
        unsafe { self.lua.exec_raw::<()>(f.clone(), set).ok()? };
        u32::try_from(at).ok()
    }
    pub(super) fn is_free(&self) -> bool {
        let world = self.lua.app_data_ref::<Shared>().is_none_or(|w| w.try_borrow_mut().is_ok());
        world && self.lua.app_data_ref::<SharedNet>().is_none_or(|n| n.try_borrow_mut().is_ok())
    }
    pub(super) unsafe fn take(&self, l: *mut lua_State) -> R<Value> {
        let aux = self.aux.state();
        unsafe {
            ffi::lua_checkstack(aux, 1);
            ffi::lua_xmove(l, aux, 1);
            self.lua.exec_raw((), |st| ffi::lua_xmove(aux, st, 1))
        }
    }
    pub(super) unsafe fn give(&self, l: *mut lua_State, v: impl IntoLua) -> R<()> {
        let aux = self.aux.state();
        let v = v.into_lua(&self.lua)?;
        unsafe {
            ffi::lua_checkstack(aux, 1);
            self.lua.exec_raw::<()>(v, |st| ffi::lua_xmove(st, aux, 1))?;
            ffi::lua_checkstack(l, 1);
            ffi::lua_xmove(aux, l, 1);
        }
        Ok(())
    }
}
impl Drop for Probe {
    fn drop(&mut self) {
        desk::forget(self.main as usize);
    }
}

pub(in crate::script) fn loaded(lua: &Lua, name: &str, f: &Function) {
    if desk::attached()
        && let Some(p) = of(lua)
    {
        p.learn(name, f);
    }
}
fn of(lua: &Lua) -> Option<Rc<Probe>> {
    let mut main = null_mut();
    unsafe { lua.exec_raw::<()>((), |st| main = ffi::lua_mainthread(st)).ok()? };
    desk::with(|d| d.probe(main))
}
