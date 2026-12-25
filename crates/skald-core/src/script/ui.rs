//! `ui`: Texte, Flächen und Ringe auf dem Bildschirm. Einheiten sind Pixel bei 1080 Zeilen.
use super::{
    R,
    access::{Ink, V3, attempt, table_or, with},
    camera::view_number,
    ui_kit,
};
use crate::ui::Text;
use glam::Vec3;
use mlua::{BorrowedStr, Lua, Table, UserData, UserDataFields, UserDataMethods};
use serde::Deserialize;

type Color = [f32; 4];

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct TextOpts {
    size: Option<f32>,
    color: Option<Color>,
    align: f32,
    spacing: f32,
    shadow: Option<f32>,
    weight: f32,
}
impl TextOpts {
    fn text(&self) -> Text {
        let d = Text::default();
        Text {
            size: self.size.unwrap_or(d.size),
            color: self.color.unwrap_or(d.color),
            align: self.align,
            spacing: self.spacing,
            shadow: self.shadow.unwrap_or(d.shadow),
            weight: self.weight,
        }
    }
}

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("ui", UiU)
}
pub(super) struct UiU;
impl UserData for UiU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        // Bildbreite bei 1080 Zeilen Höhe
        f.add_field_method_get("width", |lua, _| with(lua, |w| w.ui.width));
        ui_kit::fields(f);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        texts(m);
        shapes(m);
        ui_kit::methods(m);
        super::ui_lines::methods(m);
        super::ui_shader::methods(m);
        // Weltpunkt auf den Bildschirm: x, y, sichtbar, vor der Kamera. Ohne Teilung sind die letzten beiden gleich
        m.add_method("project", |lua, _, (p, n): (V3, Option<usize>)| {
            attempt(lua, |w| {
                let v = view_number(w, n)?;
                if let Some(q) = w.project2(v, p.0) {
                    return Ok(q);
                }
                let c = *w.cam_of(v).unwrap();
                let [x, y, wide, high] = w.pane(v);
                let q = c.view().transform_point3(p.0);
                let fov = w.pane_fov(v, w.desk.fov(c.fov));
                let k = high * 0.5 / (fov.to_radians() * 0.5).tan() / (-q.z).max(0.01);
                let (dx, dy) = (q.x * k, q.y * k);
                let ahead = q.z < -0.1;
                let seen = ahead && (w.panes.more.is_empty() || dx.abs() < wide * 0.5 && dy.abs() < high * 0.5);
                Ok((x + wide * 0.5 + dx, y + high * 0.5 - dy, seen, ahead))
            })
        });
        // Wo auf dem Bildschirm das Bild einer Kamera liegt: x, y, Breite, Höhe
        m.add_method("view", |lua, _, n: Option<usize>| {
            attempt(lua, |w| {
                let v = view_number(w, n)?;
                let [x, y, wide, high] = w.pane(v);
                Ok((x, y, wide, high))
            })
        });
        // Umgekehrt: der Strahl, der durch diese Stelle des Bildes geht. Ohne Nummer zählt das Bild, das dort liegt
        m.add_method("ray", |lua, _, (x, y, n): (f32, f32, Option<usize>)| {
            attempt(lua, |w| {
                let v = if n.is_some() { view_number(w, n)? } else { w.pane_at(x, y) };
                let c = *w.cam_of(v).unwrap();
                let [left, top, wide, high] = w.pane(v);
                let k = high * 0.5 / (w.pane_fov(v, w.desk.fov(c.fov)).to_radians() * 0.5).tan();
                let q = Vec3::new((x - left - wide * 0.5) / k, (top + high * 0.5 - y) / k, -1.0);
                let dir = c.view().inverse().transform_vector3(q);
                Ok((V3(c.pos), V3(dir.normalize_or(-Vec3::Y))))
            })
        });
    }
}
fn texts<M: UserDataMethods<UiU>>(m: &mut M) {
    m.add_method("text", |lua, _, (x, y, s, o): (f32, f32, BorrowedStr, Option<Table>)| {
        let o: TextOpts = table_or(lua, o)?;
        with(lua, |w| w.ui.text(x, y, &s, o.text()))
    });
    m.add_method("measure", |lua, _, (s, size, sp): (BorrowedStr, f32, Option<f32>)| {
        ui_kit::measure(lua, &s, size, sp.unwrap_or(0.0))
    });
    m.add_method("wrap", |lua, _, (s, size, max): (BorrowedStr, f32, f32)| ui_kit::wrap(lua, &s, size, max));
}
fn shapes<M: UserDataMethods<UiU>>(m: &mut M) {
    m.add_method(
        "rect",
        |lua, _, (x, y, wide, high, c, r, soft): (f32, f32, f32, f32, Ink, Option<f32>, Option<f32>)| {
            with(lua, |w| w.ui.rect(x, y, wide, high, c.0, r.unwrap_or(0.0), soft.unwrap_or(0.0)))
        },
    );
    m.add_method("gradient", |lua, _, (x, y, wide, high, a, b, down): (f32, f32, f32, f32, Ink, Ink, Option<bool>)| {
        with(lua, |w| w.ui.gradient(x, y, wide, high, a.0, b.0, down.unwrap_or(true)))
    });
    m.add_method("frame", |lua, _, (x, y, wide, high, th, c, r): (f32, f32, f32, f32, f32, Ink, Option<f32>)| {
        with(lua, |w| w.ui.frame([x, y, wide, high], th, c.0, r.unwrap_or(0.0)))
    });
    // Das Spiel hinter einem Menü verschwimmen lassen, 0 bis 1
    m.add_method("backdrop", |lua, _, k: f32| with(lua, |w| w.desk.backdrop = k.clamp(0.0, 1.0)));
    m.add_method("ring", |lua, _, (x, y, r, th, fill, c): (f32, f32, f32, f32, f32, Ink)| {
        with(lua, |w| w.ui.ring(x, y, r, th, fill, c.0))
    });
}
