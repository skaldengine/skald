//! `sim` bei einem Mitspieler: Der Server rechnet. Wer hier etwas ändern will, bittet ihn darum.
use super::{R, sim::living};
use crate::{sim::Living, world::World};
use glam::Vec2;
use mlua::Lua;
use skald_sim::share::Wish;

/// Wie [`living`], aber nur, wo entschieden wird. Bei einem Gast geschieht nichts, der Server wüsste nichts davon
pub(super) fn rule<T: Default>(lua: &Lua, f: impl FnOnce(&mut Living, &World) -> R<T>) -> R<T> {
    living(lua, |l, w| if l.follows(w) { Ok(T::default()) } else { f(l, w) })
}
/// `true`: Hier entscheidet der Server, und die Bitte ist unterwegs
pub(super) fn ask(lua: &Lua, wish: impl FnOnce() -> Wish) -> R<bool> {
    living(lua, |l, w| Ok(l.ask(w, wish)))
}
pub(super) fn spots(all: &[Vec2]) -> Vec<[f32; 2]> {
    all.iter().map(|p| p.to_array()).collect()
}
