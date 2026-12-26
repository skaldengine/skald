use super::{R, watch::Watch};
use mlua::{Function, Lua};
use std::rc::Rc;

pub(super) enum Probe {}

impl Probe {
    pub fn open(_: &Lua, _: &Watch) -> R<Option<Rc<Self>>> {
        Ok(None)
    }
    pub fn ready(&self) {
        match *self {}
    }
    pub fn guard(&self, _: Function) -> R<Function> {
        match *self {}
    }
}
pub(super) fn attached() -> bool {
    false
}
pub(super) fn inside() -> bool {
    false
}
pub(super) fn loaded(_: &Lua, _: &str, _: &Function) {}
pub(super) fn told(_: &str) {}
