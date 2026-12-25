use super::{
    hooks,
    lines::Lines,
    pace::{Go, Pace},
    probe::Probe,
    values::Kept,
};
use anyhow::Result;
use mlua::lua_State;
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::{Rc, Weak},
};

const MANY: usize = 1000;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Break {
    pub line: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hits: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Placed {
    pub line: u32,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Why {
    Breakpoint,
    Step,
    Pause,
    Error,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stop {
    pub id: u64,
    pub why: Why,
    pub file: String,
    pub line: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
}
pub(super) struct Set {
    pub at: Cell<u32>,
    pub what: Break,
    pub met: Cell<u32>,
}
#[derive(Clone)]
pub(super) struct Halt {
    pub stop: Stop,
    pub probe: Rc<Probe>,
    pub chain: Vec<(*mut lua_State, i32)>,
    pub others: Vec<*mut lua_State>,
}
#[derive(Default)]
pub(super) struct Desk {
    pub on: Cell<bool>,
    pub breaks: RefCell<BTreeMap<String, Rc<Vec<Set>>>>,
    pub uncaught: Cell<bool>,
    pub caught: Cell<bool>,
    pub busy: Cell<bool>,
    pub asked: Cell<bool>,
    pub deep: Cell<bool>,
    pub go: Cell<Go>,
    pub pace: Cell<Pace>,
    pub halt: RefCell<Option<Halt>>,
    pub shelf: RefCell<Vec<Kept>>,
    pub count: Cell<u64>,
    pub last: RefCell<String>,
    pub notes: RefCell<Vec<String>>,
    pub probes: RefCell<Vec<(usize, Weak<Probe>)>>,
}

thread_local! {
    static DESK: Desk = Desk::default();
}
pub(super) fn with<T>(f: impl FnOnce(&Desk) -> T) -> T {
    DESK.with(f)
}
pub(super) fn forget(main: usize) {
    let _ = DESK.try_with(|d| d.probes.borrow_mut().retain(|p| p.0 != main));
}

impl Desk {
    pub fn probe(&self, main: *mut lua_State) -> Option<Rc<Probe>> {
        self.probes.borrow().iter().find(|p| p.0 == main as usize).and_then(|p| p.1.upgrade())
    }
    pub fn all(&self) -> Vec<Rc<Probe>> {
        self.probes.borrow().iter().filter_map(|p| p.1.upgrade()).collect()
    }
    pub fn walk(&self, pace: Pace) {
        self.pace.set(pace);
        self.all().iter().for_each(|p| hooks::watch_steps(p.main, pace != Pace::Run));
    }
    pub fn quietly<T>(&self, f: impl FnOnce() -> T) -> T {
        struct Back<'a>(&'a Cell<bool>, bool);
        impl Drop for Back<'_> {
            fn drop(&mut self) {
                self.0.set(self.1);
            }
        }
        let _back = Back(&self.busy, self.busy.replace(true));
        f()
    }
}

pub fn attached() -> bool {
    with(|d| d.on.get())
}
pub fn attach(on: bool) {
    with(|d| {
        if d.on.replace(on) && on {
            return;
        }
        d.uncaught.set(on);
        d.caught.set(false);
        d.asked.set(false);
        d.notes.borrow_mut().clear();
        if !on {
            let files: Vec<String> = d.breaks.borrow().keys().cloned().collect();
            files.iter().for_each(|f| mark(d, f, vec![]));
            d.walk(Pace::Run);
        }
    });
}
pub fn catch(uncaught: bool, caught: bool) {
    with(|d| {
        d.uncaught.set(uncaught);
        d.caught.set(caught);
    });
}
pub fn pause() {
    with(|d| {
        if d.on.get() && d.halt.borrow().is_none() {
            d.asked.set(true);
            d.walk(Pace::Any);
        }
    });
}
pub fn stopped() -> Option<Stop> {
    with(|d| d.halt.borrow().as_ref().map(|h| h.stop.clone()))
}
pub(in crate::script) fn told(text: &str) {
    with(|d| {
        if d.on.get() {
            let mut all = d.notes.borrow_mut();
            let more = (all.len() + 1).saturating_sub(MANY);
            all.drain(..more);
            all.push(text.into());
        }
    });
}
pub fn notes() -> Vec<String> {
    with(|d| d.notes.take())
}
pub fn breaks() -> Vec<(String, Vec<Break>)> {
    with(|d| {
        let all = d.breaks.borrow();
        let list = |s: &Set| Break { line: s.at.get(), ..s.what.clone() };
        all.iter().map(|(f, s)| (f.clone(), s.iter().map(list).collect())).collect()
    })
}

pub fn place(file: &str, text: &str, all: Vec<Break>) -> Result<Vec<Placed>> {
    let lines = Lines::read(file, text)?;
    let (mut placed, mut sets) = (vec![], vec![]);
    for what in all {
        let no = |why: String| Placed { line: what.line, ok: false, why: Some(why) };
        placed.push(match (lines.nearest(what.line), what.condition.as_deref().map(super::eval::fits)) {
            (None, _) => no("there is no code in or after this line".into()),
            (_, Some(Err(e))) => no(format!("condition: {e:#}")),
            (Some(at), _) => {
                sets.push(Set { at: Cell::new(at), what, met: Cell::new(0) });
                Placed { line: at, ok: true, why: None }
            }
        });
    }
    with(|d| mark(d, file, sets));
    Ok(placed)
}
fn mark(d: &Desk, file: &str, sets: Vec<Set>) {
    let new: Vec<u32> = sets.iter().map(|s| s.at.get()).collect();
    let old = if sets.is_empty() {
        d.breaks.borrow_mut().remove(file)
    } else {
        d.breaks.borrow_mut().insert(file.into(), Rc::new(sets))
    };
    let old: Vec<u32> = old.iter().flat_map(|s| s.iter().map(|s| s.at.get())).collect();
    for p in d.all() {
        p.mark(file, &old, false);
        p.mark(file, &new, true);
    }
}
