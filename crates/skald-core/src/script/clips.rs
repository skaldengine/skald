use super::{
    character::{edit, value},
    entity::{Ent, info},
};
use crate::world::{Char, Entity};
use mlua::UserDataFields;

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    fn char(e: Option<&Entity>) -> Option<&Char> {
        e.and_then(|e| e.char.as_deref())
    }
    info(f, "clip", |e| match e.and_then(|e| e.sprite.as_ref()) {
        Some(s) => Some(s.clip().to_string()),
        None => char(e).and_then(|c| c.anim.current()).map(|x| x.0.to_string()),
    });
    info(f, "clip_time", |e| match e.and_then(|e| e.sprite.as_ref()) {
        Some(s) => s.play.time(&s.drawn.sheet.clips),
        None => char(e).and_then(|c| c.anim.current()).map_or(0.0, |x| x.1),
    });
    f.add_field_method_set("clip_time", |lua, t, v: f32| {
        edit(lua, t, |c| {
            let end = c.anim.current().map_or(0.0, |x| x.2);
            c.anim.seek(v.max(0.0).min(end));
            Ok(())
        })
    });
    info(f, "base_clip", |e| char(e).map(|c| c.anim.base.name.clone()));
    value(f, "clip_speed", |c| c.anim.speed(), |c, v| c.anim.set_speed(v));
    value(f, "mirrored", |c| c.anim.mirrored, |c, v| c.anim.mirror(v));
}
