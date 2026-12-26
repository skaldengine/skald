use super::{
    copy,
    names::last,
    place::{at, turned, yaw_of},
};
use crate::script::{
    Ent, R,
    access::{V3, attempt, with},
    component,
    entity::{handle, handles, info},
    error::{bad, err},
};
use crate::world::World;
use mlua::{
    FromLua, FromLuaMulti, IntoLuaMulti, Lua, MetaMethod, MultiValue, Table, UserDataFields, UserDataMethods, Value,
};

pub(in crate::script) fn alive<T>(lua: &Lua, e: &Ent, what: &str, f: impl FnOnce(&mut World) -> R<T>) -> R<T> {
    attempt(lua, |w| match w.get(e.0).is_some() {
        true => f(w),
        false => bad(format!("'{what}' cannot be used: this object no longer exists")),
    })
}
fn free<A: FromLuaMulti, B: IntoLuaMulti>(
    m: &mut impl UserDataMethods<Ent>,
    name: &str,
    f: impl Fn(&Lua, Ent, A) -> R<B> + 'static,
) {
    m.add_function(name, move |lua, (e, more): (Ent, A)| f(lua, e, more));
}
pub(in crate::script) fn name_of(w: &World, id: u32) -> Option<&str> {
    let name = w.get(id)?.name.as_str();
    Some(if w.tree.parent(id).is_some() { last(name) } else { name })
}
pub(in crate::script) const NESTED: [&str; 2] = ["active", "parent"];
fn nested(lua: &Lua, (e, name, v): (Ent, String, Value)) -> R<()> {
    match name.as_str() {
        "active" => {
            let Value::Boolean(on) = v else { return bad("active has to be true or false") };
            alive(lua, &e, "active", |w| component::switch(w, e.0, on).map_err(|x| said(x, e.0, w)))?;
        }
        "parent" => {
            let Ok(up) = Option::<Ent>::from_lua(v, lua) else { return bad("parent has to be an object or nil") };
            alive(lua, &e, "parent", |w| w.hang_at(e.0, up.map(|up| up.0), None, None).map_err(|x| said(x, e.0, w)))?;
        }
        _ => {
            return bad(format!(
                "an object has no '{name}' that can be set. Keep values of your own in a component: self.{name} = …"
            ));
        }
    }
    component::switched(lua, e.0)
}
fn said(e: anyhow::Error, id: u32, w: &World) -> mlua::Error {
    err(e.context(w.said(id)))
}

pub(in crate::script) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    f.add_field_method_get("name", |lua, e| with(lua, |w| name_of(w, e.0).unwrap_or_default().to_string()));
    f.add_field_method_set("name", |lua, e, name: String| {
        alive(lua, e, "name", |w| w.call_it(e.0, &name).map_err(mlua::Error::runtime))
    });
    f.add_field_method_get("path", |lua, e| with(lua, |w| w.path_of(e.0)));
    f.add_field_method_get("children", |lua, e| {
        let ids = with(lua, |w| w.tree.children(e.0).to_vec())?;
        handles(lua, ids)
    });
    f.add_field_method_get("parent", |lua, e| {
        with(lua, |w| w.tree.parent(e.0))?.map_or(Ok(Value::Nil), |up| handle(lua, up))
    });
    f.add_field_method_get("active", |lua, e| with(lua, |w| w.get(e.0).is_some() && w.tree.link(e.0).active));
    f.add_field_method_get("local_pos", |lua, e| with(lua, |w| V3(w.local_place(e.0).pos)));
    f.add_field_method_set("local_pos", |lua, e, pos: V3| {
        alive(lua, e, "local_pos", |w| {
            w.change_local(e.0, |p| p.pos = pos.0);
            Ok(())
        })
    });
    f.add_field_method_get("local_yaw", |lua, e| {
        with(lua, |w| match w.get(e.0).and_then(|e| e.char.as_ref()).map(|c| c.yaw) {
            Some(yaw) => yaw - w.yaw_above(e.0),
            None => yaw_of(w.local_place(e.0).rot),
        })
    });
    f.add_field_method_set("local_yaw", |lua, e, yaw: f32| {
        alive(lua, e, "local_yaw", |w| {
            let above = w.yaw_above(e.0);
            if let Some(c) = w.get_mut(e.0).and_then(|e| e.char.as_mut()) {
                c.yaw = yaw + above;
            } else {
                w.change_local(e.0, |p| p.rot = turned(p.rot, yaw));
            }
            Ok(())
        })
    });
    f.add_field_method_get("scale", |lua, e| alive(lua, e, "scale", |w| Ok(w.local_place(e.0).scale.x)));
    f.add_field_method_set("scale", |lua, e, much: f32| {
        alive(lua, e, "scale", |w| {
            w.change_local(e.0, |p| p.scale = glam::Vec3::splat(much));
            Ok(())
        })
    });
    info(f, "world_scale", |e| e.map_or(0.0, |e| e.scale.x));
}

pub(in crate::script) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_meta_function(MetaMethod::NewIndex, nested);
    free(m, "remove", |lua, e, ()| component::remove(lua, e.0));
    m.add_method("find", |lua, e, path: String| {
        let found = with(lua, |w| match path.strip_prefix('/') {
            Some(_) => w.find_path(&path),
            None => w.find_below(e.0, &path),
        })?;
        found.map_or(Ok(Value::Nil), |id| handle(lua, id))
    });
    free(m, "hang", |lua, e, (up, pos, turn, bone): (Option<Ent>, Option<V3>, Option<V3>, Option<String>)| {
        alive(lua, &e, "hang", |w| {
            let place = pos.map(|p| at(p.0, turn.map(|t| t.0), Some(w.local_place(e.0).scale.x)));
            w.hang_at(e.0, up.map(|up| up.0), place, bone.as_deref()).map_err(|x| said(x, e.0, w))
        })?;
        component::switched(lua, e.0)
    });
    m.add_method("rotate_local", |lua, e, (yaw, tilt, roll): (f32, Option<f32>, Option<f32>)| {
        let rot = crate::scene::quat_deg([yaw, tilt.unwrap_or(0.0), roll.unwrap_or(0.0)]);
        with(lua, |w| {
            if w.get(e.0).is_some() {
                w.change_local(e.0, |p| p.rot = rot)
            }
        })
    });
    free(m, "copy", |lua, e, changes: Option<Table>| copy::copy(lua, e.0, changes));
    free(m, "get", |lua, e, name: String| component::call::<Value>(lua, "get", (handle(lua, e.0)?, name)));
    free(m, "add", |lua, e, (name, values): (String, Value)| {
        alive(lua, &e, "add", |_| Ok(()))?;
        component::call::<Value>(lua, "add", (handle(lua, e.0)?, name, values))
    });
    free(m, "drop", |lua, e, name: String| component::call::<bool>(lua, "drop", (handle(lua, e.0)?, name)));
    free(m, "send", |lua, e, (what, more): (String, MultiValue)| component::send(lua, vec![e.0], what, more));
    free(m, "send_down", |lua, e, (what, more): (String, MultiValue)| {
        let all = with(lua, |w| w.tree.stretch(e.0))?;
        component::send(lua, all, what, more)
    });
}
