//! 2D: Knochen und Teile einer Figur, `[bone.x]` in `sprites/`. Wo es dasselbe Wort für Figuren in 3D gibt, fragen sie
//! hier zuerst nach.
use super::{
    R,
    access::{V3, attempt, with},
    entity::Ent,
    error::{bad, err},
};
use glam::Vec3;
use mlua::{FromLua, Lua, UserDataMethods, Value};

/// Hat es ein Bild statt eines Modells?
pub(super) fn drawn(lua: &Lua, t: &Ent) -> R<bool> {
    with(lua, |w| w.get(t.0).is_some_and(|e| e.sprite.is_some()))
}
/// Was über der Bewegung liegt, ausklingen lassen
pub(super) fn stop(lua: &Lua, t: &Ent) -> R<()> {
    with(lua, |w| {
        let s = w.get_mut(t.0).and_then(|e| e.sprite.as_deref_mut());
        s.and_then(|s| s.rig.as_deref_mut()).into_iter().for_each(|r| r.play_over(None, false));
    })
}
pub(super) fn turn(lua: &Lua, t: &Ent, bone: &str, by: Option<f32>) -> R<()> {
    attempt(lua, |w| w.turn2(t.0, bone, by.unwrap_or(0.0)).map_err(err))
}
pub(super) fn bone(lua: &Lua, t: &Ent, bone: &str) -> R<V3> {
    attempt(lua, |w| w.bone2(t.0, bone).map(|b| V3(b.0.extend(0.0))).map_err(err))
}
/// Ziel ist eine Stelle oder ein Ding, dieses dort, wo es gerade ist
pub(super) fn reach(lua: &Lua, t: &Ent, n: &str, to: Value) -> R<()> {
    let to: Option<Vec3> = match to {
        Value::Nil => None,
        Value::UserData(u) => {
            let id = u.borrow::<Ent>()?.0;
            with(lua, |w| w.get(id).map(|e| e.pos))?
        }
        v => Some(V3::from_lua(v, lua)?.0),
    };
    attempt(lua, |w| w.reach2(t.0, n, to.map(|p| p.truncate())).map_err(err))
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    // Drehung eines Knochens gegen die stehende Figur, in Grad
    m.add_method("bone_angle", |lua, t, n: String| attempt(lua, |w| w.bone2(t.0, &n).map(|b| b.1).map_err(err)));
    // Teile tauschen: e:part("hand", "hand_open"), false = nichts, nil = wieder das eigene
    m.add_method("part", |lua, t, (n, v): (String, Value)| {
        let v = match v {
            Value::Nil => None,
            Value::Boolean(false) => Some(None),
            Value::String(s) => Some(Some(s.to_str()?.to_string())),
            v => return bad(format!("e:part: expected the name of a part, false or nil, got {}", v.type_name())),
        };
        let v = v.as_ref().map(|v| v.as_deref());
        attempt(lua, |w| w.wear2(t.0, &n, v).map_err(err))
    });
}
