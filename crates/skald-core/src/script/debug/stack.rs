use super::{
    super::R,
    desk::{self, Halt},
    probe::Probe,
};
use mlua::{
    Value,
    ffi::{self, lua_Debug},
    lua_State,
};
use serde::Serialize;
use std::{
    ffi::{CStr, c_char, c_int},
    mem::zeroed,
};

const WIDE: i32 = 10_000;
const DEEP: i32 = 200;
const SHIM: &str = "skald/debug";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Frame {
    pub id: u32,
    pub name: String,
    pub file: String,
    pub line: u32,
    pub engine: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Course {
    pub id: u32,
    pub name: String,
}
pub(super) type At = (*mut lua_State, i32);

struct Raw {
    name: Option<String>,
    file: String,
    line: i32,
    first: i32,
}

fn text(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
}
fn read((l, level): At) -> Option<Raw> {
    unsafe {
        let mut ar: lua_Debug = zeroed();
        if ffi::lua_getinfo(l, level as c_int, c"sln".as_ptr(), &mut ar) == 0 {
            return None;
        }
        let file = text(ar.short_src).unwrap_or_default();
        Some(Raw { name: text(ar.name), file, line: ar.currentline, first: ar.linedefined })
    }
}
pub(super) fn file(l: *mut lua_State, level: i32) -> String {
    read((l, level)).map(|r| r.file).unwrap_or_default()
}
pub(super) fn place(l: *mut lua_State, skip: i32) -> (String, u32) {
    let first = (skip..skip + DEEP).map_while(|level| read((l, level))).find(|r| r.line > 0);
    first.map_or_else(Default::default, |r| (r.file, r.line as u32))
}
pub(super) fn is_engine(file: &str) -> bool {
    !file.contains('/') || file.starts_with("skald/")
}

pub(super) fn chain(h: &Halt, course: u32) -> Vec<At> {
    let all = match course {
        1 => h.chain.clone(),
        n => h.others.get(n as usize - 2).map(|l| (*l, 0)).into_iter().collect(),
    };
    let levels =
        |(l, skip): At| (skip..skip + DEEP).map(move |k| (l, k)).map_while(|at| read(at).map(|r| (at, r.line > 0)));
    all.into_iter().flat_map(levels).filter(|f| f.1).map(|f| f.0).collect()
}
fn frame(course: u32, k: usize, at: At) -> Option<Frame> {
    let r = read(at).filter(|r| r.file != SHIM)?;
    let name = r.name.unwrap_or_else(|| match r.first {
        ..=1 => "(the file itself)".into(),
        n => format!("function of line {n}"),
    });
    let id = (course as i32 * WIDE) as u32 + k as u32;
    Some(Frame { id, name, engine: is_engine(&r.file), file: r.file, line: r.line.max(0) as u32 })
}
pub fn stack(course: u32) -> Vec<Frame> {
    let Some(h) = desk::with(|d| d.halt.borrow().clone()).filter(|_| course > 0) else { return vec![] };
    chain(&h, course).into_iter().enumerate().filter_map(|(k, at)| frame(course, k, at)).collect()
}
pub fn courses() -> Vec<Course> {
    let Some(h) = desk::with(|d| d.halt.borrow().clone()) else {
        return vec![Course { id: 1, name: "The game".into() }];
    };
    let waits = h.others.iter().enumerate().map(|(k, l)| {
        let levels = (0..DEEP).map_while(|level| read((*l, level)));
        let own = levels.filter(|r| r.line > 0 && !is_engine(&r.file)).next();
        let at = own.map_or("the engine".into(), |r| format!("{}:{}", r.file, r.line));
        Course { id: k as u32 + 2, name: format!("Waits in {at}") }
    });
    [Course { id: 1, name: "Stopped here".into() }].into_iter().chain(waits).collect()
}
pub(super) fn find(id: u32) -> Option<(Halt, At)> {
    let h = desk::with(|d| d.halt.borrow().clone())?;
    let (course, k) = (id / WIDE as u32, id % WIDE as u32);
    let at = if id == 0 { *own(&h).first()? } else { *chain(&h, course.max(1)).get(k as usize)? };
    Some((h, at))
}
fn own(h: &Halt) -> Vec<At> {
    let all = chain(h, 1);
    let mine = all.iter().position(|at| !is_engine(&file(at.0, at.1))).unwrap_or(0);
    all[mine.min(all.len())..].to_vec()
}

pub(super) fn locals(p: &Probe, (l, level): At) -> R<Vec<(String, Value)>> {
    let mut all: Vec<(String, Value)> = vec![];
    unsafe {
        ffi::lua_checkstack(l, 4);
        for n in 1.. {
            let Some(name) = text(ffi::lua_getlocal(l, level, n)) else { break };
            let v = p.take(l)?;
            all.retain(|a| a.0 != name);
            all.push((name, v));
        }
        let mut ar: lua_Debug = zeroed();
        if ffi::lua_getinfo(l, level, c"a".as_ptr(), &mut ar) != 0 && ar.isvararg != 0 {
            for n in 1..=100 {
                if ffi::lua_getargument(l, level, ar.nparams as c_int + n) == 0 {
                    break;
                }
                all.push((format!("...{n}"), p.take(l)?));
            }
        }
    }
    Ok(all)
}
pub(super) fn captured(p: &Probe, (l, level): At) -> R<Vec<(String, Value)>> {
    let mut all = vec![];
    unsafe {
        ffi::lua_checkstack(l, 4);
        let mut ar: lua_Debug = zeroed();
        if ffi::lua_getinfo(l, level, c"f".as_ptr(), &mut ar) == 0 {
            return Ok(all);
        }
        for n in 1.. {
            let Some(name) = text(ffi::lua_getupvalue(l, -1, n)) else { break };
            match p.take(l) {
                Ok(v) => all.push((name, v)),
                Err(e) => {
                    ffi::lua_pop(l, 1);
                    return Err(e);
                }
            }
        }
        ffi::lua_pop(l, 1);
    }
    Ok(all)
}
pub(super) fn put(p: &Probe, (l, level): At, name: &str, v: &Value) -> R<bool> {
    unsafe {
        ffi::lua_checkstack(l, 4);
        let mut last = 0;
        for n in 1.. {
            let Some(have) = text(ffi::lua_getlocal(l, level, n)) else { break };
            ffi::lua_pop(l, 1);
            last = if have == name { n } else { last };
        }
        if last > 0 {
            p.give(l, v.clone())?;
            return Ok(!ffi::lua_setlocal(l, level, last).is_null());
        }
        let mut ar: lua_Debug = zeroed();
        if ffi::lua_getinfo(l, level, c"f".as_ptr(), &mut ar) == 0 {
            return Ok(false);
        }
        let mut at = 0;
        for n in 1.. {
            let Some(have) = text(ffi::lua_getupvalue(l, -1, n)) else { break };
            ffi::lua_pop(l, 1);
            at = if have == name { n } else { at };
        }
        let given = at > 0 && p.give(l, v.clone()).is_ok();
        let done = given && !ffi::lua_setupvalue(l, -2, at).is_null();
        ffi::lua_pop(l, 1);
        Ok(done)
    }
}
