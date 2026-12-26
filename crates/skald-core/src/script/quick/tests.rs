use super::*;
use crate::{
    assets::Assets,
    scene::SceneDesc,
    script::{entity, time},
    world::World,
};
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

#[test]
fn the_clock_and_long_names_are_right() {
    let (lua, w, id) = both();
    time::register(&lua).unwrap();
    {
        let mut w = w.borrow_mut();
        (w.time, w.dt, w.time_scale) = (7.25, 0.125, 0.5);
    }
    let read = |code: &str| lua.load(format!("return {code}")).eval::<f64>().unwrap();
    assert_eq!([read("time.now"), read("time.dt"), read("time.scale")], [7.25, 0.125, 0.5]);
    lua.load("time.scale = 2").exec().unwrap();
    assert_eq!(w.borrow().time_scale, 2.0);
    let wrong = lua.load("return time.pos").exec().unwrap_err().to_string();
    assert!(wrong.contains("unknown field 'pos'"), "{wrong}");
    for name in ["", "gate", &"long ".repeat(40)] {
        w.borrow_mut().get_mut(id).unwrap().name = name.into();
        assert_eq!(lua.load("return quick.name").eval::<String>().unwrap(), name);
    }
}
