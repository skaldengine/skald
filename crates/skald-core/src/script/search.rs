use super::{R, access::with};
use mlua::Lua;
use std::{
    cell::{Cell, RefCell},
    time::Instant,
};

const EACH: u32 = 16;
const DEEP: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Search {
    pub at: &'static str,
    pub call: &'static str,
    pub calls: u32,
    pub things: u32,
    pub ms: f32,
}
thread_local! {
    static CALLS: Cell<Option<u32>> = const { Cell::new(None) };
    static NOTES: RefCell<Vec<Search>> = const { RefCell::new(vec![]) };
}

pub fn listen(on: bool) {
    if CALLS.get().is_some() != on {
        CALLS.set(on.then_some(0));
        NOTES.with_borrow_mut(Vec::clear);
    }
}
pub fn searched(out: &mut Vec<Search>) {
    if CALLS.get().is_some() {
        CALLS.set(Some(0));
        NOTES.with_borrow_mut(|n| out.append(n));
    }
}
pub(super) fn noted<T>(lua: &Lua, call: &'static str, f: impl FnOnce() -> R<T>) -> R<T> {
    let Some(n) = CALLS.get() else { return f() };
    let n = n + 1;
    CALLS.set(Some(n));
    let calls = match n {
        ..=EACH => 1,
        _ if n.is_multiple_of(EACH) => EACH,
        _ => return f(),
    };
    let begin = Instant::now();
    let out = f()?;
    let ms = begin.elapsed().as_secs_f32() * 1000.0 * calls as f32;
    let things = with(lua, |w| w.entities.len())? as u32 * calls;
    let new = Search { at: caller(lua), call, calls, things, ms };
    NOTES.with_borrow_mut(|all| match all.iter_mut().find(|s| s.at == new.at && s.call == call) {
        Some(s) => (s.calls, s.things, s.ms) = (s.calls + calls, s.things.saturating_add(things), s.ms + ms),
        None => all.push(new),
    });
    Ok(out)
}
fn caller(lua: &Lua) -> &'static str {
    let mut nearest = "a script";
    for level in 0..DEEP {
        let place = lua.inspect_stack(level, |d| {
            let line = d.current_line()?;
            let file = d.source().short_src?;
            (!file.starts_with('[')).then(|| skald_work::name(&format!("{file}:{line}")))
        });
        match place {
            None => break,
            Some(None) => {}
            Some(Some(at)) if at.starts_with("skald/") => {
                if nearest == "a script" {
                    nearest = at;
                }
            }
            Some(Some(at)) => return at,
        }
    }
    nearest
}
