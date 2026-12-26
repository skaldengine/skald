use super::{R, error::bad};
use crate::world::World;
use glam::Vec3;
use mlua::{FromLua, IntoLua, Lua, LuaSerdeExt, Table, Value, Vector};
use serde::Deserialize;
use std::{cell::RefCell, rc::Rc};

pub(super) type Shared = Rc<RefCell<World>>;

pub(super) fn with<T>(lua: &Lua, f: impl FnOnce(&mut World) -> T) -> R<T> {
    let shared = lua.app_data_ref::<Shared>().map(|w| w.clone());
    let Some(shared) = shared else { return bad("there is no world") };
    let mut w = shared.borrow_mut();
    Ok(f(&mut w))
}
pub(super) fn attempt<T>(lua: &Lua, f: impl FnOnce(&mut World) -> R<T>) -> R<T> {
    with(lua, f)?
}
pub(super) fn table_or<T: for<'a> Deserialize<'a> + Default>(lua: &Lua, t: Option<Table>) -> R<T> {
    t.map_or_else(|| Ok(T::default()), |t| lua.from_value(Value::Table(t)))
}

pub(super) fn amount(v: &Value) -> Option<f64> {
    match v {
        Value::Integer(v) => Some(*v as f64),
        Value::Number(v) => Some(*v),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub struct V3(pub Vec3);
impl FromLua for V3 {
    fn from_lua(v: Value, lua: &Lua) -> R<Self> {
        Vector::from_lua(v, lua).map(|v| V3(Vec3::new(v.x(), v.y(), v.z())))
    }
}
#[derive(Clone, Copy)]
pub(super) struct Ink(pub [f32; 4]);
impl FromLua for Ink {
    fn from_lua(v: Value, lua: &Lua) -> R<Self> {
        if let Value::Table(t) = &v
            && t.raw_len() == 4
            && let (Ok(r), Ok(g), Ok(b), Ok(a)) = (t.raw_get(1), t.raw_get(2), t.raw_get(3), t.raw_get(4))
        {
            return Ok(Self([r, g, b, a]));
        }
        FromLua::from_lua(v, lua).map(Self)
    }
}
impl IntoLua for V3 {
    fn into_lua(self, lua: &Lua) -> R<Value> {
        Vector::new(self.0.x, self.0.y, self.0.z).into_lua(lua)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc, script::entity::Ent};

    #[test]
    fn reading_a_field_does_not_count_as_touching() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let id = w.add("lamp", "");
        (0..2).for_each(|_| w.entities.begin());
        let (lua, w) = (Lua::new(), Rc::new(RefCell::new(w)));
        lua.set_app_data::<Shared>(w.clone());
        lua.globals().set("e", Ent(id)).unwrap();
        lua.load("return e.pos, e.yaw, e.visible, e.glow, e.name, e.angle, e.unseen, e.heading").exec().unwrap();
        assert_eq!(w.borrow().entities.next_touched(0), None);
        lua.load("e.glow = 2").exec().unwrap();
        assert_eq!(w.borrow().entities.next_touched(0), Some(0));
    }

    #[test]
    fn a_whole_number_is_a_number_too() {
        let lua = Lua::new();
        let read = |t: &str| amount(&lua.load(format!("return {t}")).eval().unwrap());
        assert_eq!(["8", "0.5", "2 / 2", "'8'", "nil"].map(read), [Some(8.0), Some(0.5), Some(1.0), None, None]);
    }

    #[test]
    fn a_color_reads_like_a_list_of_four_numbers() {
        let lua = Lua::new();
        for t in ["{ 1, 0.5, 0, 1 }", "{ 1, 2, 3 }", "{ 1, 2, 3, 4, 5 }", "{ 1, '2', 3, 4 }", "{ 1, 2, 'x', 4 }", "7"] {
            let v: Value = lua.load(format!("return {t}")).eval().unwrap();
            let (new, old) = (Ink::from_lua(v.clone(), &lua), <[f32; 4]>::from_lua(v, &lua));
            assert_eq!(new.map(|i| i.0).map_err(|e| e.to_string()), old.map_err(|e| e.to_string()), "{t}");
        }
    }
}
