use super::{R, sim::living};
use crate::{sim::Living, world::World};
use glam::Vec2;
use mlua::Lua;
use skald_sim::share::Wish;

pub(super) fn rule<T: Default>(lua: &Lua, f: impl FnOnce(&mut Living, &World) -> R<T>) -> R<T> {
    living(lua, |l, w| if l.follows(w) { Ok(T::default()) } else { f(l, w) })
}
pub(super) fn ask(lua: &Lua, wish: impl FnOnce() -> Wish) -> R<bool> {
    living(lua, |l, w| Ok(l.ask(w, wish)))
}
pub(super) fn spots(all: &[Vec2]) -> Vec<[f32; 2]> {
    all.iter().map(|p| p.to_array()).collect()
}
