use super::{R, entity::Ent, error::bad, flat_puppet, world::WorldU};
use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};

pub(super) const THING: &str = "smash crumble mend fall strike rise stand slack loosen kick force torque nature grab \
    throw slide go_to halt senses profile knows known tell forget enter param overlay grip fingers sheathe aim act acts \
    can strain traverse steer release grapple moving leaps grips mount sit sit_aim dismount unseat reins feet \
    attach_like turn_to view spot fly ignite extinguish wiper sail moor mist";
pub(super) const WORLD: &str = "pair joint rope volume vehicle cloth slash blast overlap sweep heat heat_at quench \
    water pool shoot track track_wet rate_car traffic track_at record_cars replay_cars recorded_cars spline ground_kind \
    region plants cut_plant fell_plant dig dug ledge ripple";

fn no<T>(what: std::fmt::Arguments) -> R<T> {
    bad(format!("{what} belongs to 3D scenes, and this program plays 2D scenes only"))
}
fn none<T: UserData, M: UserDataMethods<T>>(m: &mut M, who: &'static str, names: &'static str) {
    for n in names.split(' ') {
        m.add_method(n, move |_, _, _: MultiValue| no::<()>(format_args!("{who}:{n}()")));
    }
}
pub(super) fn thing<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("reach", |lua, t, (n, to, _): (String, Value, Option<Table>)| flat_puppet::reach(lua, t, &n, to));
    none(m, "e", THING);
}
pub(super) fn world<M: UserDataMethods<WorldU>>(m: &mut M) {
    none(m, "world", WORLD);
}
pub(super) fn topics(lua: &Lua) -> R<()> {
    for (name, asks) in [("nav", "ready"), ("sim", "on")] {
        let (t, meta) = (lua.create_table()?, lua.create_table()?);
        t.set(asks, false)?;
        let index = move |_: &Lua, (_, key): (Table, String)| no::<()>(format_args!("{name}.{key}"));
        meta.set("__index", lua.create_function(index)?)?;
        t.set_metatable(Some(meta))?;
        lua.globals().set(name, t)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc, script::access::Shared, world::World};
    use mlua::Function;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn what_a_flat_program_refuses_is_there_in_the_whole_one() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let id = w.add("post", "");
        let lua = Lua::new();
        lua.set_app_data::<Shared>(Rc::new(RefCell::new(w)));
        let has: Function = lua.load("return function(what, name) return what[name] ~= nil end").eval().unwrap();
        for n in THING.split(' ') {
            assert!(has.call::<bool>((Ent(id), n)).unwrap(), "e:{n}");
        }
        for n in WORLD.split(' ') {
            assert!(has.call::<bool>((WorldU, n)).unwrap(), "world:{n}");
        }
    }
    #[test]
    fn a_flat_program_says_what_it_lacks() {
        let lua = Lua::new();
        topics(&lua).unwrap();
        lua.load("assert(not nav.ready and not sim.on)").exec().unwrap();
        let why = lua.load("nav.path()").exec().unwrap_err().to_string();
        assert!(why.contains("nav.path belongs to 3D scenes"), "{why}");
    }
}
