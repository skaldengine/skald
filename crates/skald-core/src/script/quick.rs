use super::{
    R,
    access::Shared,
    character::grounded,
    entity::{Ent, set_yaw, yaw},
    net::Plain,
};
use crate::world::World;
use glam::Vec3;
use mlua::{
    AnyUserData, Lua,
    ffi::{self, lua_State},
};
use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::{c_char, c_int, c_void},
    hash::BuildHasherDefault,
    rc::Rc,
};

type Ids = HashMap<usize, u32, BuildHasherDefault<Plain>>;

struct Quick {
    world: Shared,
    ids: RefCell<Ids>,
}

#[derive(Clone, Copy)]
enum Small {
    Number(f64),
    Truth(bool),
    Vector(Vec3),
}

const POS: c_int = 0;
const YAW: c_int = 1;
const VISIBLE: c_int = 2;
const GLOW: c_int = 3;
const SCALE: c_int = 4;
const VEL: c_int = 5;
const ID: c_int = 6;
const ALIVE: c_int = 7;
const FORWARD: c_int = 8;
const RIGHT: c_int = 9;
const UP: c_int = 10;
const GROUNDED: c_int = 11;

fn number_of(name: &[u8]) -> c_int {
    match name {
        b"pos" => POS,
        b"yaw" => YAW,
        b"visible" => VISIBLE,
        b"glow" => GLOW,
        b"scale" => SCALE,
        b"vel" => VEL,
        b"id" => ID,
        b"alive" => ALIVE,
        b"forward" => FORWARD,
        b"right" => RIGHT,
        b"up" => UP,
        b"grounded" => GROUNDED,
        _ => -1,
    }
}

fn read(w: &World, id: u32, field: c_int) -> Option<Small> {
    use Small::*;
    let e = w.get(id)?;
    Some(match field {
        POS => Vector(e.pos),
        YAW => Number(yaw(e) as f64),
        VISIBLE => Truth(e.visible),
        GLOW => Number(e.glow as f64),
        SCALE => Number(e.scale.x as f64),
        VEL => Vector(match w.vel2(id) {
            Some(v) => v.extend(0.0),
            None => e.char.as_deref()?.vel,
        }),
        ID => Number(id as f64),
        ALIVE => Truth(true),
        FORWARD => Vector(e.rot * Vec3::NEG_Z),
        RIGHT => Vector(e.rot * Vec3::X),
        UP => Vector(e.rot * Vec3::Y),
        GROUNDED => Truth(grounded(Some(e))),
        _ => return None,
    })
}

fn write(w: &mut World, id: u32, field: c_int, v: Small) -> Option<()> {
    use Small::*;
    if let (VEL, Vector(v), Some(_)) = (field, v, w.vel2(id)) {
        w.set_vel2(id, v.truncate());
        return Some(());
    }
    let e = w.get_mut(id)?;
    match (field, v) {
        (POS, Vector(v)) => e.pos = v,
        (YAW, Number(v)) => set_yaw(e, v as f32),
        (VISIBLE, Truth(v)) => e.visible = v,
        (GLOW, Number(v)) => e.glow = v as f32,
        (SCALE, Number(v)) => e.scale = Vec3::splat(v as f32),
        (VEL, Vector(v)) => e.char.as_deref_mut()?.want = v,
        _ => return None,
    }
    Some(())
}

pub(super) fn register(lua: &Lua) -> R<()> {
    let Some(world) = lua.app_data_ref::<Shared>().map(|w| w.clone()) else { return Ok(()) };
    let quick = Rc::new(Quick { world, ids: RefCell::default() });
    let at = Rc::as_ptr(&quick).cast_mut().cast::<c_void>();
    lua.set_app_data(quick);
    let one = lua.create_userdata(Ent(0))?;
    wire(lua, one, at)
}

pub(super) fn remember(lua: &Lua, handle: &AnyUserData, id: u32) {
    if let Some(quick) = lua.app_data_ref::<Rc<Quick>>() {
        quick.ids.borrow_mut().insert(handle.to_pointer() as usize, id);
    }
}

#[allow(unsafe_code, reason = "leaves the stack as high as it was, and nothing alive here needs dropping")]
fn wire(lua: &Lua, one: AnyUserData, at: *mut c_void) -> R<()> {
    unsafe {
        lua.exec_raw(one, move |l| {
            ffi::luaL_checkstack(l, 6, std::ptr::null());
            (*ffi::lua_callbacks(l)).useratom = Some(atom);
            ffi::lua_getmetatable(l, 1);
            for (name, f) in
                [(c"__index", index as ffi::lua_CFunction), (c"__newindex", new_index as ffi::lua_CFunction)]
            {
                ffi::lua_rawgetfield(l, 2, name.as_ptr());
                ffi::lua_pushlightuserdata(l, at);
                ffi::lua_pushcclosured(l, f, name.as_ptr(), 2);
                ffi::lua_rawsetfield(l, 2, name.as_ptr());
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
        let id = *quick.ids.try_borrow().ok()?.get(&(ffi::lua_touserdata(l, 1) as usize))?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc, script::entity};
    use mlua::Function;

    const FIELDS: [&str; 14] = [
        "pos", "yaw", "visible", "glow", "scale", "vel", "id", "alive", "forward", "right", "up", "grounded", "name",
        "nonsense",
    ];
    const VALUES: &str = "return { vector.create(1.5, -2, 0.1), 0.1, -340, true, false, 'x', '7', {}, 0 / 0 }";

    fn both() -> (Lua, Shared, u32) {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let id = w.add("lamp", "");
        let (lua, w) = (Lua::new(), Rc::new(RefCell::new(w)));
        lua.set_app_data::<Shared>(w.clone());
        entity::register(&lua).unwrap();
        lua.globals().set("quick", entity::handle(&lua, id).unwrap()).unwrap();
        lua.globals().set("slow", Ent(id)).unwrap();
        (lua, w, id)
    }
    fn first_lines(lua: &Lua, code: &str) -> Vec<String> {
        let run: Function = lua.load(code).eval().unwrap();
        ["quick", "slow"].map(|n| run.call::<String>(lua.globals().get::<mlua::Value>(n).unwrap()).unwrap()).into()
    }

    #[test]
    fn only_a_handle_is_known_by_its_place() {
        let (lua, _w, id) = both();
        let quick = lua.app_data_ref::<Rc<Quick>>().unwrap().clone();
        let at = |n: &str| lua.globals().get::<AnyUserData>(n).unwrap().to_pointer() as usize;
        assert_eq!(quick.ids.borrow().get(&at("quick")), Some(&id));
        assert_eq!(quick.ids.borrow().get(&at("slow")), None);
    }

    #[test]
    fn the_short_way_reads_and_writes_like_the_long_one() {
        let (lua, w, id) = both();
        let see = |field: &str| {
            let code = format!(
                "return function(e) local ok, v = pcall(function() return e.{field} end)
                return tostring(ok) .. (if ok then typeof(v) .. tostring(v) else (string.split(tostring(v), '\\n'))[1]) end"
            );
            let all = first_lines(&lua, &code);
            assert_eq!(all[0], all[1], "{field}");
        };
        for field in FIELDS {
            see(field);
            for k in 1..=9 {
                let code = format!(
                    "local values = (function() {VALUES} end)()
                    return function(e) local ok, why = pcall(function() e.{field} = values[{k}] end)
                    return tostring(ok) .. (string.split(tostring(why), '\\n'))[1]
                        .. tostring(slow.pos) .. slow.yaw .. tostring(slow.visible) .. slow.glow .. slow.scale end"
                );
                let all = first_lines(&lua, &code);
                assert_eq!(all[0], all[1], "{field} = value {k}");
                FIELDS.iter().for_each(|f| see(f));
            }
        }
        w.borrow_mut().remove(id);
        FIELDS.iter().for_each(|f| see(f));
    }

    #[test]
    fn reading_does_not_count_as_touching_and_writing_does() {
        let (lua, w, _) = both();
        (0..2).for_each(|_| w.borrow_mut().entities.begin());
        lua.load("return quick.pos, quick.yaw, quick.alive, quick.up").exec().unwrap();
        assert_eq!(w.borrow().entities.next_touched(0), None);
        lua.load("quick.glow = 2").exec().unwrap();
        assert_eq!(w.borrow().entities.next_touched(0), Some(0));
    }
}
