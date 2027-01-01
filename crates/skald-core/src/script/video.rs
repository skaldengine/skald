use super::{
    access::{attempt, table_or, with},
    error::{bad, err},
    ui::UiU,
};
use crate::world::{AudioCmd, Film, How};
use mlua::{BorrowedStr, Table, UserData, UserDataFields, UserDataMethods};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct More {
    color: [f32; 4],
    radius: f32,
    vol: f32,
    bus: String,
    paused: bool,
    fill: bool,
}
impl Default for More {
    fn default() -> Self {
        Self { color: [1.0; 4], radius: 0.0, vol: 1.0, bus: "master".into(), paused: false, fill: false }
    }
}
type Rect = [f32; 4];
type Given = (BorrowedStr, f32, f32, f32, f32, Option<Table>);

pub(super) struct VideoU(String);

fn fit(size: [u32; 2], [x, y, wide, high]: Rect, fill: bool) -> (Rect, Rect) {
    let [w, h] = size.map(|s| s as f32);
    let (kw, kh) = (wide / w, high / h);
    if fill {
        let k = kw.max(kh).max(1e-6);
        let (u, v) = ((1.0 - wide / (w * k)) * 0.5, (1.0 - high / (h * k)) * 0.5);
        return ([x, y, wide, high], [u, v, 1.0 - u, 1.0 - v]);
    }
    let k = kw.min(kh);
    ([x + (wide - w * k) * 0.5, y + (high - h * k) * 0.5, w * k, h * k], [0.0, 0.0, 1.0, 1.0])
}

pub(super) fn methods<M: UserDataMethods<UiU>>(m: &mut M) {
    m.add_method("video", |lua, _, (name, x, y, wide, high, o): Given| {
        let o: More = table_or(lua, o)?;
        attempt(lua, |w| {
            if !o.vol.is_finite() {
                return bad("ui:video: vol is not a number");
            }
            w.book.desk.bus(&o.bus).map_err(|e| err(e.context("ui:video")))?;
            let f = w.films.draw(&name, How { paused: o.paused, vol: o.vol, bus: o.bus });
            if let Some(s) = f.sheet.clone() {
                let (at, uv) = fit(s.size, [x, y, wide, high], o.fill);
                w.ui.image(&s, at, uv, o.color, o.radius, [0.0; 4]);
            }
            Ok(VideoU(name.to_string()))
        })
    });
}
fn read<T>(lua: &mlua::Lua, v: &VideoU, none: T, f: impl FnOnce(&Film) -> T) -> mlua::Result<T> {
    with(lua, |w| w.films.get(&v.0).map_or(none, f))
}
impl UserData for VideoU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("name", |_, v| Ok(v.0.clone()));
        f.add_field_method_get("playing", |lua, v| read(lua, v, false, Film::is_playing));
        f.add_field_method_get("paused", |lua, v| read(lua, v, false, |f| f.paused));
        f.add_field_method_get("ended", |lua, v| read(lua, v, true, |f| f.ended));
        f.add_field_method_get("time", |lua, v| read(lua, v, 0.0, |f| f.at));
        f.add_field_method_get("length", |lua, v| read(lua, v, 0.0, |f| f.secs));
        f.add_field_method_get("failed", |lua, v| read(lua, v, None, |f| f.failed.clone()));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("stop", |lua, v, fade: Option<f32>| {
            let fade = fade.unwrap_or(0.1);
            if !fade.is_finite() {
                return bad("video:stop: the time is not a number");
            }
            with(lua, |w| {
                w.films.stop(&v.0);
                w.audio.push(AudioCmd::FilmStop { name: v.0.clone(), fade });
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_film_keeps_its_shape() {
        let whole = [0.0, 0.0, 1.0, 1.0];
        assert_eq!(fit([1920, 1080], [0.0, 0.0, 1920.0, 1080.0], false), ([0.0, 0.0, 1920.0, 1080.0], whole));
        assert_eq!(fit([200, 100], [10.0, 0.0, 400.0, 400.0], false), ([10.0, 100.0, 400.0, 200.0], whole));
        let (at, uv) = fit([200, 100], [10.0, 0.0, 400.0, 400.0], true);
        assert_eq!((at, uv), ([10.0, 0.0, 400.0, 400.0], [0.25, 0.0, 0.75, 1.0]));
    }
}
