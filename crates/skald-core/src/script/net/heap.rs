//! Alles, was ein Skript sich gemerkt hat, festhalten und zurückholen: Tabellen und die Variablen in Funktionen. So darf
//! ein Spiel zurückspulen, ohne dass sein Skript davon weiß. Laufende Abläufe mit `wait()` lassen sich nicht kopieren.
use super::super::R;
use mlua::{
    Lua, Table,
    ffi::{self, lua_State},
};
use std::{
    collections::HashSet,
    ffi::c_int,
    hash::{BuildHasherDefault, Hasher},
};

/// Adressen sind schon gut genug verteilt
#[derive(Default)]
struct Plain(u64);
impl Hasher for Plain {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {}
    fn write_usize(&mut self, v: usize) {
        self.0 = (v as u64 >> 4).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}
type Seen = HashSet<usize, BuildHasherDefault<Plain>>;

/// Ein Fund in der Liste: Tabelle, oder Funktion mit so vielen Variablen ab dieser Stelle in `ups`
#[derive(Clone, Copy)]
enum Item {
    Table,
    Fixed,
    Function { start: c_int, count: c_int },
}
pub struct Heap {
    items: Vec<Item>,
    /// Die Tabellen und Funktionen selbst
    list: Table,
    /// Inhalt der Tabellen an derselben Stelle, dahinter nichts
    copies: Table,
    /// Werte der Variablen, `nil` als leere Tabelle `none`
    ups: Table,
    none: Table,
}
/// Stellen der Tabellen auf dem Stapel
const LIST: c_int = 1;
const COPIES: c_int = 2;
const UPS: c_int = 3;
const NONE: c_int = 4;

/// Was oben liegt, wegnehmen und vormerken, wenn darin etwas stecken kann. `true`: Es ist ein wartender Ablauf
unsafe fn meet(l: *mut lua_State, seen: &mut Seen, count: &mut c_int) -> bool {
    unsafe {
        let kind = ffi::lua_type(l, -1);
        let asleep = kind == ffi::LUA_TTHREAD && ffi::lua_costatus(l, ffi::lua_tothread(l, -1)) == ffi::LUA_COSUS;
        let holds = kind == ffi::LUA_TTABLE || kind == ffi::LUA_TFUNCTION && ffi::lua_iscfunction(l, -1) == 0;
        if holds && seen.insert(ffi::lua_topointer(l, -1) as usize) {
            *count += 1;
            ffi::lua_rawseti(l, LIST, *count as _);
        } else {
            ffi::lua_pop(l, 1);
        }
        asleep
    }
}
impl Heap {
    /// `roots`: Tabelle mit allem, von wo aus das Skript etwas erreicht. `None`: Ein Ablauf wartet noch
    #[allow(
        unsafe_code,
        reason = "every branch leaves the stack as high as it found it, and nothing alive here needs dropping"
    )]
    pub fn take(lua: &Lua, roots: &Table) -> R<Option<Self>> {
        let (list, copies, ups) = (lua.create_table()?, lua.create_table()?, lua.create_table()?);
        let none = lua.create_table()?;
        let (mut items, mut seen, mut asleep) = (Vec::with_capacity(4096), Seen::default(), false);
        let all = (&mut items, &mut seen, &mut asleep);
        unsafe {
            lua.exec_raw::<()>((&list, &copies, &ups, &none, roots), move |l| {
                let (items, seen, asleep) = all;
                let (mut count, mut next, mut up) = (0, 0, 0);
                ffi::lua_checkstack(l, 12);
                meet(l, seen, &mut count);
                while next < count {
                    next += 1;
                    ffi::lua_rawgeti(l, LIST, next as _);
                    let at = ffi::lua_gettop(l);
                    if ffi::lua_type(l, at) == ffi::LUA_TFUNCTION {
                        let start = up;
                        while !ffi::lua_getupvalue(l, at, up - start + 1).is_null() {
                            up += 1;
                            if ffi::lua_type(l, -1) == ffi::LUA_TNIL {
                                ffi::lua_pushvalue(l, NONE);
                            } else {
                                ffi::lua_pushvalue(l, -1);
                            }
                            ffi::lua_rawseti(l, UPS, up as _);
                            *asleep |= meet(l, seen, &mut count);
                        }
                        items.push(Item::Function { start, count: up - start });
                    } else {
                        let fixed = ffi::lua_getreadonly(l, at) != 0;
                        if !fixed {
                            ffi::lua_clonetable(l, at);
                            ffi::lua_rawseti(l, COPIES, next as _);
                        }
                        items.push(if fixed { Item::Fixed } else { Item::Table });
                        if ffi::lua_getmetatable(l, at) != 0 {
                            meet(l, seen, &mut count);
                        }
                        let mut k = 0;
                        loop {
                            k = ffi::lua_rawiter(l, at, k);
                            if k < 0 {
                                break;
                            }
                            *asleep |= meet(l, seen, &mut count);
                            *asleep |= meet(l, seen, &mut count);
                        }
                    }
                    ffi::lua_settop(l, at - 1);
                }
                ffi::lua_settop(l, 0);
            })?;
        }
        Ok((!asleep).then_some(Self { items, list, copies, ups, none }))
    }
    /// Alles wieder so, wie es war. Geht mehrmals
    #[allow(
        unsafe_code,
        reason = "every branch leaves the stack as high as it found it, and nothing alive here needs dropping"
    )]
    pub fn put(&self, lua: &Lua) -> R<()> {
        let items = &self.items;
        unsafe {
            lua.exec_raw::<()>((&self.list, &self.copies, &self.ups, &self.none), move |l| {
                ffi::lua_checkstack(l, 12);
                for (k, item) in items.iter().enumerate() {
                    if matches!(item, Item::Fixed) {
                        continue;
                    }
                    ffi::lua_rawgeti(l, LIST, (k + 1) as _);
                    let at = NONE + 1;
                    match *item {
                        Item::Function { start, count } => {
                            for n in 1..=count {
                                ffi::lua_rawgeti(l, UPS, (start + n) as _);
                                if ffi::lua_rawequal(l, -1, NONE) != 0 {
                                    ffi::lua_pop(l, 1);
                                    ffi::lua_pushnil(l);
                                }
                                ffi::lua_setupvalue(l, at, n);
                            }
                        }
                        _ => {
                            ffi::lua_rawgeti(l, COPIES, (k + 1) as _);
                            restore(l, at, at + 1);
                        }
                    }
                    ffi::lua_settop(l, NONE);
                }
                ffi::lua_settop(l, 0);
            })
        }
    }
    /// Tabellen und Funktionen darin
    pub fn len(&self) -> usize {
        self.items.len()
    }
}
/// Nur ändern, was anders ist: So bleibt die Reihenfolge der Schlüssel, und es geht schneller
unsafe fn restore(l: *mut lua_State, at: c_int, copy: c_int) {
    unsafe {
        ffi::lua_setreadonly(l, at, 0);
        let mut k = 0;
        loop {
            k = ffi::lua_rawiter(l, at, k);
            if k < 0 {
                break;
            }
            ffi::lua_pushvalue(l, -2);
            if ffi::lua_rawget(l, copy) == ffi::LUA_TNIL {
                ffi::lua_pushvalue(l, -3);
                ffi::lua_pushnil(l);
                ffi::lua_rawset(l, at);
            }
            ffi::lua_settop(l, copy);
        }
        k = 0;
        loop {
            k = ffi::lua_rawiter(l, copy, k);
            if k < 0 {
                break;
            }
            ffi::lua_pushvalue(l, -2);
            ffi::lua_rawget(l, at);
            if ffi::lua_rawequal(l, -1, -2) == 0 {
                ffi::lua_pop(l, 1);
                ffi::lua_rawset(l, at);
            }
            ffi::lua_settop(l, copy);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_script_goes_back_and_does_not_notice() {
        let lua = Lua::new();
        let code = r#"
            local hidden, list, class = 1, { 3, 2, 1 }, {}
            class.__index = class
            deep = { a = { b = { n = 5 } }, me = setmetatable({ hp = 9 }, class) }
            deep.a.up = deep
            fixed = table.freeze({ inner = { v = 1 } })
            function change()
                hidden = (hidden or 0) + 1
                table.remove(list, 1)
                deep.a.b.n = nil
                deep.a.b = { n = 7 }
                deep.new, deep.me.hp, class.shared = {}, -1, true
                fixed.inner.v = 2
            end
            function forget() hidden = nil end
            function show()
                local a = deep.a
                local me, new, inner = deep.me.hp, type(deep.new), fixed.inner.v
                return `{hidden} {#list} {list[1]} {a.b.n} {new} {me} {class.shared} {inner} {a.up == deep}`
            end
        "#;
        lua.load(code).exec().unwrap();
        let g = lua.globals();
        let call = |n: &str| g.get::<mlua::Function>(n).unwrap().call::<()>(()).unwrap();
        let show = || g.get::<mlua::Function>("show").unwrap().call::<String>(()).unwrap();
        let first = show();
        let h = Heap::take(&lua, &g).unwrap().unwrap();
        for _ in 0..3 {
            call("change");
            call("change");
            assert_eq!(show(), "3 1 1 7 table -1 true 2 true");
            call("forget");
            h.put(&lua).unwrap();
            assert_eq!(show(), first);
        }
        call("forget");
        let empty = Heap::take(&lua, &g).unwrap().unwrap();
        call("change");
        empty.put(&lua).unwrap();
        assert!(show().starts_with("nil 3 3 5 nil 9 nil 1"), "{}", show());
        lua.load("sleeper = { co = coroutine.create(function() coroutine.yield() end) }").exec().unwrap();
        assert!(Heap::take(&lua, &g).unwrap().is_none());
        lua.load("coroutine.resume(sleeper.co) coroutine.resume(sleeper.co)").exec().unwrap();
        assert!(Heap::take(&lua, &g).unwrap().is_some());
    }
}
