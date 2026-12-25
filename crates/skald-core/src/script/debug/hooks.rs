use super::{
    super::R,
    desk::{self, Desk, Halt, Set, Stop, Why},
    eval, fiber,
    pace::{Pace, Spot},
    probe::Probe,
    stack,
};
use mlua::{
    Lua, Thread, Value,
    ffi::{self, lua_Debug},
    lua_State,
};
use std::{ffi::c_int, ptr::null_mut, rc::Rc};

const HANDLER: i32 = 2;

pub(super) fn hang(main: *mut lua_State) {
    unsafe {
        let c = ffi::lua_callbacks(main);
        (*c).userthread = Some(born);
        (*c).preresume = Some(resumed);
        (*c).postresume = Some(left);
        (*c).debugbreak = Some(at_break);
        ffi::lua_singlestep(main, 1);
    }
}
pub(super) fn watch_steps(main: *mut lua_State, on: bool) {
    unsafe { (*ffi::lua_callbacks(main)).debugstep = if on { Some(at_step) } else { None } };
}
fn of(d: &Desk, l: *mut lua_State) -> Option<Rc<Probe>> {
    d.probe(unsafe { ffi::lua_mainthread(l) })
}

unsafe extern "C-unwind" fn born(parent: *mut lua_State, l: *mut lua_State) {
    desk::with(|d| {
        let Some(p) = of(d, l) else { return };
        if parent.is_null() {
            p.all.borrow_mut().remove(&(l as usize));
        } else {
            p.all.borrow_mut().insert(l as usize);
        }
    });
}
unsafe extern "C-unwind" fn resumed(l: *mut lua_State) {
    desk::with(|d| of(d, l).iter().for_each(|p| p.running.borrow_mut().push(l)));
}
unsafe extern "C-unwind" fn left(l: *mut lua_State) {
    desk::with(|d| {
        let Some(p) = of(d, l) else { return };
        p.running.borrow_mut().pop();
        let (old, waits) = (d.pace.get(), unsafe { ffi::lua_status(l) } == ffi::LUA_YIELD);
        if !d.busy.get() && old != Pace::Run {
            d.pace.set(old.left(l as usize, waits));
        }
    });
}
unsafe extern "C-unwind" fn at_break(l: *mut lua_State, ar: *mut lua_Debug) {
    moment(l, unsafe { (*ar).currentline }, true);
}
unsafe extern "C-unwind" fn at_step(l: *mut lua_State, ar: *mut lua_Debug) {
    moment(l, unsafe { (*ar).currentline }, false);
}

fn moment(l: *mut lua_State, line: c_int, marked: bool) {
    let stepped = desk::with(|d| {
        let spot = Spot { thread: l as usize, depth: unsafe { ffi::lua_stackdepth(l) }, line };
        (!d.busy.get() && fiber::inside()).then(|| d.pace.get().stops(spot))
    });
    let Some(stepped) = stepped.filter(|s| *s || marked) else { return };
    let file = stack::file(l, 0);
    let Some(p) = desk::with(|d| of(d, l)) else { return };
    if marked && let Some(text) = hit(&p, l, &file, line as u32) {
        return halt(&p, l, 0, Why::Breakpoint, text);
    }
    if stepped && desk::with(|d| d.deep.get() || !stack::is_engine(&file)) {
        let asked = desk::with(|d| d.asked.replace(false));
        halt(&p, l, 0, if asked { Why::Pause } else { Why::Step }, String::new());
    }
}
fn hit(p: &Rc<Probe>, l: *mut lua_State, file: &str, line: u32) -> Option<String> {
    let sets = desk::with(|d| d.breaks.borrow().get(file).cloned())?;
    let holds = |s: &&Set| s.at.get() == line;
    let mut stops = None;
    for s in sets.iter().filter(holds) {
        if let Some(c) = &s.what.condition {
            match eval::yes(p, (l, 0), c) {
                Ok(false) => continue,
                Ok(true) => {}
                Err(e) => {
                    stops = Some(format!("The condition of this breakpoint failed: {e:#}"));
                    continue;
                }
            }
        }
        s.met.set(s.met.get() + 1);
        if s.what.hits.is_some_and(|n| s.met.get() < n) {
            continue;
        }
        match &s.what.log {
            Some(t) => {
                let t = eval::fill(p, (l, 0), t);
                log::info!("[script] {t}");
                desk::with(|d| d.notes.borrow_mut().push(t));
            }
            None => stops = stops.or(Some(String::new())),
        }
    }
    stops
}

pub(super) fn fault(lua: &Lua, (e, co): (Value, Option<Thread>)) -> R<()> {
    if desk::with(|d| d.uncaught.get() || d.caught.get()) {
        wrong(lua, e, co);
    }
    Ok(())
}
pub(super) fn caught(lua: &Lua, e: Value) -> R<()> {
    if desk::with(|d| d.caught.get()) {
        wrong(lua, e, None);
    }
    Ok(())
}
fn wrong(lua: &Lua, e: Value, co: Option<Thread>) {
    if !fiber::inside() || desk::with(|d| d.busy.get()) {
        return;
    }
    let mut here = null_mut();
    if unsafe { lua.exec_raw::<()>((), |st| here = st) }.is_err() {
        return;
    }
    let text = match &e {
        Value::Error(e) => e.to_string(),
        v => v.to_string().unwrap_or_else(|_| v.type_name().into()),
    };
    let known = desk::with(|d| {
        let mut last = d.last.borrow_mut();
        !last.is_empty() && text.contains(last.as_str()) || {
            *last = text.clone();
            false
        }
    });
    let Some(p) = desk::with(|d| of(d, here)).filter(|_| !known) else { return };
    let text = text.lines().next().unwrap_or_default().trim_start_matches("runtime error: ").to_string();
    match &co {
        Some(co) => halt(&p, co.state(), 0, Why::Error, text),
        None => halt(&p, here, HANDLER, Why::Error, text),
    }
}

fn halt(p: &Rc<Probe>, l: *mut lua_State, skip: i32, why: Why, text: String) {
    if !p.is_free() {
        return;
    }
    let mut chain = vec![(l, skip)];
    let up = p.running.borrow().iter().rev().copied().chain([p.main]).collect::<Vec<_>>();
    chain.extend(up.into_iter().filter(|s| *s != l).map(|s| (s, 0)));
    let waits = |s: &*mut lua_State| {
        let paused = unsafe { ffi::lua_status(*s) == ffi::LUA_YIELD && ffi::lua_stackdepth(*s) > 0 };
        paused && !chain.iter().any(|c| c.0 == *s)
    };
    let others = p.all.borrow().iter().map(|s| *s as *mut lua_State).filter(waits).collect();
    let (file, line) = stack::place(l, skip);
    desk::with(|d| {
        d.count.set(d.count.get() + 1);
        d.asked.set(false);
        d.deep.set(stack::is_engine(&file));
        d.walk(Pace::Run);
        let stop = Stop { id: d.count.get(), why, file, line, text };
        *d.halt.borrow_mut() = Some(Halt { stop, probe: p.clone(), chain, others });
    });
    fiber::rest();
    p.watch.fresh();
    let depth = unsafe { ffi::lua_stackdepth(l) };
    let at = (why != Why::Error).then_some(Spot { thread: l as usize, depth, line: line as i32 });
    desk::with(|d| {
        d.shelf.take();
        d.halt.take();
        if !d.busy.get() {
            d.walk(Pace::after(d.go.get(), at));
        }
    });
}
