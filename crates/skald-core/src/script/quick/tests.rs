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

fn both(hung: bool) -> (Lua, Shared, u32) {
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    let above = w.add("post", "");
    let id = w.add("lamp", "");
    w.change_place(above, |p| (p.pos, p.scale) = (Vec3::new(4.0, 1.0, -2.0), Vec3::splat(2.0)));
    if hung {
        w.hang_at(id, Some(above), None, None).unwrap();
        w.change_place(above, |p| (p.pos.x, p.rot) = (7.0, glam::Quat::from_rotation_y(0.7)));
    }
    let (lua, w) = (Lua::new(), Rc::new(RefCell::new(w)));
    lua.set_app_data::<Shared>(w.clone());
    entity::register(&lua).unwrap();
    lua.globals().set("quick", entity::handle(&lua, id).unwrap()).unwrap();
    lua.globals().set("slow", Ent(id)).unwrap();
    (lua, w, id)
}
fn told(lua: &Lua, way: &str, code: &str) -> String {
    let run: Function = lua.load(code).eval().unwrap();
    run.call(lua.globals().get::<mlua::Value>(way).unwrap()).unwrap()
}

#[test]
fn only_a_handle_is_known_by_its_place() {
    let (lua, _w, id) = both(false);
    let quick = lua.app_data_ref::<Rc<Quick>>().unwrap().clone();
    let at = |n: &str| lua.globals().get::<AnyUserData>(n).unwrap().to_pointer() as usize;
    assert_eq!(quick.ids.borrow().get(&at("quick")), Some(&id));
    assert_eq!(quick.ids.borrow().get(&at("slow")), None);
}

#[test]
fn the_short_way_reads_and_writes_like_the_long_one() {
    for field in FIELDS {
        compare(field, false);
        compare(field, true);
    }
}
fn compare(field: &str, hung: bool) {
    let worlds = [both(hung), both(hung)];
    let ways = |code: &str| [told(&worlds[0].0, "quick", code), told(&worlds[1].0, "slow", code)];
    let see = |field: &str| {
        let code = format!(
            "return function(e) local ok, v = pcall(function() return e.{field} end)
            return tostring(ok) .. (if ok then typeof(v) .. tostring(v) else (string.split(tostring(v), '\\n'))[1]) end"
        );
        let [quick, slow] = ways(&code);
        assert_eq!(quick, slow, "{field}, hung: {hung}");
    };
    see(field);
    for k in 1..=9 {
        let code = format!(
            "local values = (function() {VALUES} end)()
            return function(e) local ok, why = pcall(function() e.{field} = values[{k}] end)
            return tostring(ok) .. (string.split(tostring(why), '\\n'))[1]
                .. tostring(slow.pos) .. slow.yaw .. tostring(slow.visible) .. slow.glow .. slow.scale end"
        );
        let [quick, slow] = ways(&code);
        assert_eq!(quick, slow, "{field} = value {k}, hung: {hung}");
        FIELDS.iter().for_each(|f| see(f));
    }
    for (_, w, id) in &worlds {
        w.borrow_mut().remove(*id);
    }
    FIELDS.iter().for_each(|f| see(f));
}

#[test]
fn reading_does_not_count_as_touching_and_writing_does() {
    let (lua, w, _) = both(false);
    (0..2).for_each(|_| w.borrow_mut().entities.begin());
    lua.load("return quick.pos, quick.yaw, quick.alive, quick.up").exec().unwrap();
    assert_eq!(w.borrow().entities.next_touched(0), None);
    lua.load("quick.glow = 2").exec().unwrap();
    assert_eq!(w.borrow().entities.next_touched(0), Some(1));
}

#[test]
fn the_clock_and_long_names_are_right() {
    let (lua, w, id) = both(false);
    time::register(&lua).unwrap();
    {
        let mut w = w.borrow_mut();
        (w.time, w.dt, w.time_scale) = (7.25, 0.125, 0.5);
    }
    let read = |code: &str| lua.load(format!("return {code}")).eval::<f64>().unwrap();
    assert_eq!([read("time.now"), read("time.dt"), read("time.scale")], [7.25, 0.125, 0.5]);
    lua.load("time.scale = 2").exec().unwrap();
    assert_eq!(w.borrow().time_scale, 2.0);
    assert!(lua.load("return time.pos == nil and time.name == nil").eval::<bool>().unwrap());
    for name in ["", "gate", &"long ".repeat(40)] {
        w.borrow_mut().get_mut(id).unwrap().name = name.into();
        assert_eq!(lua.load("return quick.name").eval::<String>().unwrap(), name);
    }
}

#[test]
fn the_place_of_a_handle_that_is_gone_leads_nowhere() {
    let (lua, w, id) = both(false);
    let quick = lua.app_data_ref::<Rc<Quick>>().unwrap().clone();
    let others: Vec<u32> = (0..3000).map(|_| w.borrow_mut().add("other", "")).collect();
    for round in others.chunks(500) {
        round.iter().for_each(|id| drop(entity::handle(&lua, *id).unwrap()));
        (0..2).for_each(|_| lua.gc_collect().unwrap());
        assert!(quick.ids.borrow().len() <= FEW + 1);
    }
    let read: Function = lua.load("return function(e) return e.id end").eval().unwrap();
    for _ in 0..1000 {
        assert_eq!(read.call::<u32>(Ent(id)).unwrap(), id);
    }
    assert_eq!(lua.load("return quick.id").eval::<u32>().unwrap(), id);
}
