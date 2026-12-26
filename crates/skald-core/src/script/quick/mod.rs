mod fields;
#[cfg(test)]
mod tests;

use super::{R, access::Shared, entity::Ent, net::Plain};
use fields::{CLOCK, Small, number_of, read, write};
use glam::Vec3;
use mlua::{
    AnyUserData, Lua, Table,
    ffi::{self, lua_State},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ffi::{c_char, c_int, c_void},
    hash::BuildHasherDefault,
    rc::Rc,
};

type Ids = HashMap<usize, u32, BuildHasherDefault<Plain>>;

struct Clock(#[expect(dead_code, reason = "keeps the clock in its place")] AnyUserData);
struct Quick {
    world: Shared,
    all: Table,
    ids: RefCell<Ids>,
    most: Cell<usize>,
}
const FEW: usize = 1024;

pub(super) fn register(lua: &Lua, all: &Table) -> R<()> {
    let Some(world) = lua.app_data_ref::<Shared>().map(|w| w.clone()) else { return Ok(()) };
    let quick = Rc::new(Quick { world, all: all.clone(), ids: RefCell::default(), most: Cell::new(FEW) });
    lua.set_app_data(quick.clone());
    wire(lua, &lua.create_userdata(Ent(0))?, &quick)
}

pub(super) fn clock(lua: &Lua, time: &AnyUserData) -> R<()> {
    let Some(quick) = lua.app_data_ref::<Rc<Quick>>().map(|q| q.clone()) else { return Ok(()) };
    lua.set_app_data(Clock(time.clone()));
    quick.ids.borrow_mut().insert(time.to_pointer() as usize, CLOCK);
    wire(lua, time, &quick)
}

pub(super) fn remember(lua: &Lua, handle: &AnyUserData, id: u32) -> R<()> {
    let Some(quick) = lua.app_data_ref::<Rc<Quick>>().map(|q| q.clone()) else { return Ok(()) };
    if quick.ids.borrow().len() >= quick.most.get() {
        quick.forget_the_gone()?;
    }
    quick.ids.borrow_mut().insert(handle.to_pointer() as usize, id);
    Ok(())
}
impl Quick {
    fn forget_the_gone(&self) -> R<()> {
        let mut left = Ids::default();
        for pair in self.all.pairs::<u32, AnyUserData>() {
            let (id, handle) = pair?;
            left.insert(handle.to_pointer() as usize, id);
        }
        let mut ids = self.ids.borrow_mut();
        left.extend(ids.iter().filter(|(_, id)| **id == CLOCK));
        self.most.set(FEW.max(left.len() * 2));
        *ids = left;
        Ok(())
    }
}

#[allow(unsafe_code, reason = "leaves the stack as high as it was, and nothing alive here needs dropping")]
fn wire(lua: &Lua, one: &AnyUserData, quick: &Rc<Quick>) -> R<()> {
    let at = Rc::as_ptr(quick).cast_mut().cast::<c_void>();
    unsafe {
        lua.exec_raw((one, &quick.all), move |l| {
            ffi::luaL_checkstack(l, 6, std::ptr::null());
            (*ffi::lua_callbacks(l)).useratom = Some(atom);
            ffi::lua_getmetatable(l, 1);
            for (name, f) in
                [(c"__index", index as ffi::lua_CFunction), (c"__newindex", new_index as ffi::lua_CFunction)]
            {
                ffi::lua_rawgetfield(l, 3, name.as_ptr());
                ffi::lua_pushlightuserdata(l, at);
                ffi::lua_pushvalue(l, 2);
                ffi::lua_pushcclosured(l, f, name.as_ptr(), 3);
                ffi::lua_rawsetfield(l, 3, name.as_ptr());
            }
            ffi::lua_settop(l, 0);
        })
    }
}

#[allow(unsafe_code, reason = "Luau hands over the text and its length")]
unsafe extern "C-unwind" fn atom(_: *mut lua_State, text: *const c_char, long: usize) -> i16 {
    number_of(unsafe { std::slice::from_raw_parts(text.cast(), long) }) as i16
}

#[allow(unsafe_code, reason = "the pointer is the one `wire` left there, and it lives as long as the state")]
unsafe fn find<'a>(l: *mut lua_State) -> Option<(&'a Quick, u32, c_int)> {
    unsafe {
        let mut field = -1;
        ffi::lua_tostringatom(l, 2, &mut field);
        if field < 0 {
            return None;
        }
        let quick = &*ffi::lua_tolightuserdata(l, ffi::lua_upvalueindex(2)).cast::<Quick>();
        let place = ffi::lua_touserdata(l, 1);
        let id = *quick.ids.try_borrow().ok()?.get(&(place as usize))?;
        if id != CLOCK {
            ffi::lua_rawgeti(l, ffi::lua_upvalueindex(3), i32::try_from(id).ok()? as _);
            let is_handle = ffi::lua_touserdata(l, -1) == place;
            ffi::lua_pop(l, 1);
            if !is_handle {
                return None;
            }
        }
        Some((quick, id, field))
    }
}

#[allow(unsafe_code, reason = "no borrow is alive while Luau may raise an error")]
unsafe extern "C-unwind" fn index(l: *mut lua_State) -> c_int {
    unsafe {
        let found = find(l).and_then(|(q, id, field)| read(&*q.world.try_borrow().ok()?, id, field));
        match found {
            Some(Small::Number(v)) => ffi::lua_pushnumber(l, v),
            Some(Small::Truth(v)) => ffi::lua_pushboolean(l, v as c_int),
            Some(Small::Vector(v)) => ffi::lua_pushvector(l, v.x, v.y, v.z),
            Some(Small::Text(text, long)) => {
                ffi::lua_pushlstring(l, text.as_ptr().cast(), long);
            }
            None => {
                ffi::lua_pushvalue(l, ffi::lua_upvalueindex(1));
                ffi::lua_insert(l, 1);
                ffi::lua_call(l, 2, 1);
            }
        }
        1
    }
}

#[allow(unsafe_code, reason = "no borrow is alive while Luau may raise an error")]
unsafe extern "C-unwind" fn new_index(l: *mut lua_State) -> c_int {
    unsafe {
        let value = match ffi::lua_type(l, 3) {
            ffi::LUA_TNUMBER => Some(Small::Number(ffi::lua_tonumber(l, 3))),
            ffi::LUA_TBOOLEAN => Some(Small::Truth(ffi::lua_toboolean(l, 3) != 0)),
            ffi::LUA_TVECTOR => {
                let v = ffi::lua_tovector(l, 3);
                Some(Small::Vector(Vec3::new(*v, *v.add(1), *v.add(2))))
            }
            _ => None,
        };
        let done = value.and_then(|v| {
            let (q, id, field) = find(l)?;
            write(&mut *q.world.try_borrow_mut().ok()?, id, field, v)
        });
        if done.is_none() {
            ffi::lua_pushvalue(l, ffi::lua_upvalueindex(1));
            ffi::lua_insert(l, 1);
            ffi::lua_call(l, 3, 0);
        }
        0
    }
}
