//! Zugriff der Skripte auf die Welt, dazu Vektoren und Tabellen mit Optionen.
use super::{R, error::bad};
use crate::world::World;
use glam::Vec3;
use mlua::{FromLua, IntoLua, Lua, LuaSerdeExt, Table, Value, Vector};
use serde::Deserialize;
use std::{cell::RefCell, rc::Rc};

pub(super) type Shared = Rc<RefCell<World>>;

/// Etwas aus der Welt lesen oder in ihr ändern
pub(super) fn with<T>(lua: &Lua, f: impl FnOnce(&mut World) -> T) -> R<T> {
    let shared = lua.app_data_ref::<Shared>().map(|w| w.clone());
    let Some(shared) = shared else { return bad("there is no world") };
    let mut w = shared.borrow_mut();
    Ok(f(&mut w))
}
/// Wie `with`, wenn dabei etwas schiefgehen kann
pub(super) fn attempt<T>(lua: &Lua, f: impl FnOnce(&mut World) -> R<T>) -> R<T> {
    with(lua, f)?
}
/// Optionen aus einer Tabelle, ohne Tabelle die Vorgaben
pub(super) fn table_or<T: for<'a> Deserialize<'a> + Default>(lua: &Lua, t: Option<Table>) -> R<T> {
    t.map_or_else(|| Ok(T::default()), |t| lua.from_value(Value::Table(t)))
}

#[derive(Clone, Copy)]
pub struct V3(pub Vec3);
impl FromLua for V3 {
    fn from_lua(v: Value, lua: &Lua) -> R<Self> {
        Vector::from_lua(v, lua).map(|v| V3(Vec3::new(v.x(), v.y(), v.z())))
    }
}
impl IntoLua for V3 {
    fn into_lua(self, lua: &Lua) -> R<Value> {
        Vector::new(self.0.x, self.0.y, self.0.z).into_lua(lua)
    }
}
