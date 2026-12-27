use super::{
    R,
    access::{table_or, with},
    error::bad,
    world::WorldU,
};
use crate::world::{Goto, Seam};
use glam::Vec3;
use mlua::{Lua, Table, UserDataMethods};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct PrepareOpts {
    preload: BTreeSet<String>,
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct LoadOpts {
    shift: Option<Vec3>,
    carry: Vec<String>,
    data: Option<Value>,
    preload: Option<BTreeSet<String>>,
}
impl LoadOpts {
    fn seam(self) -> R<Option<Seam>> {
        let Some(shift) = self.shift else {
            if self.preload.is_none() || !self.carry.is_empty() || self.data.is_some() {
                return bad(
                    "world:load: without shift only preload is possible. carry and data belong to a seamless change",
                );
            }
            return Ok(None);
        };
        if [shift.x, shift.z].iter().any(|a| (a * 4.0).fract() != 0.0) {
            return bad("world:load: shift must be a multiple of 0.25 m in x and z");
        }
        Ok(Some(Seam { shift, carry: self.carry, data: self.data.unwrap_or_else(|| json!({})) }))
    }
}
pub(super) fn methods<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method("prepare", |lua, _, (scene, o): (String, Option<Table>)| {
        let o: PrepareOpts = table_or(lua, o)?;
        with(lua, |w| w.prepare = Some((scene, o.preload.into_iter().collect())))
    });
    m.add_method("load", |lua, _, a: (String, Option<Table>)| load(lua, a));
}
fn load(lua: &Lua, (scene, o): (String, Option<Table>)) -> R<()> {
    let (seam, preload) = match o {
        None => (None, None),
        Some(o) => {
            let o: LoadOpts = table_or(lua, Some(o))?;
            let preload = o.preload.clone().map(|all| all.into_iter().collect());
            (o.seam()?, preload)
        }
    };
    with(lua, |w| w.goto = Some(Goto { scene, seam, store: None, preload }))
}
