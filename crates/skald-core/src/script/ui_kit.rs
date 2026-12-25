//! `ui` mit Stilen: gesetzter Text, Bilder, Zeichen, Kästen, Striche, Rahmen und Tafeln in der Welt.
//! Anders als bei `ui:text` ist `y` hier überall die Oberkante.
use super::{
    R,
    access::{Ink, V3, attempt, table_or, with},
    camera::view_number,
    error::bad,
    ui::UiU,
};
use crate::{
    text::{Color, Flow, Panel, Stands, Style, without_markup},
    ui::Ui,
    world::World,
};
use glam::{Quat, Vec2, Vec3};
use mlua::{BorrowedStr, Lua, LuaSerdeExt, Table, UserDataFields, UserDataMethods};
use serde::Deserialize;

const WHITE: Color = [1.0; 4];

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Label {
    style: String,
    font: Option<String>,
    size: Option<f32>,
    color: Option<Color>,
    spacing: Option<f32>,
    line: Option<f32>,
    shadow: Option<f32>,
    bold: Option<f32>,
    align: f32,
    valign: f32,
    max: Option<f32>,
    even: bool,
    mirror: Option<bool>,
    alpha: Option<f32>,
    shown: Option<f32>,
    /// Erste Zeile, ab 1, und wie viele
    first: Option<u16>,
    rows: Option<u16>,
}
impl Label {
    fn style(&self, ui: &Ui) -> R<(Style, Flow)> {
        let mut s = ui.kit.style(&self.style).map_err(|e| mlua::Error::runtime(e.to_string()))?;
        let put = |to: &mut f32, v: Option<f32>| *to = v.unwrap_or(*to);
        put(&mut s.size, self.size);
        put(&mut s.spacing, self.spacing);
        put(&mut s.line, self.line);
        put(&mut s.shadow, self.shadow);
        put(&mut s.bold, self.bold);
        s.color = self.color.unwrap_or(s.color);
        s.font = self.font.clone().unwrap_or(s.font);
        let max = self.max.unwrap_or(f32::INFINITY);
        // Deckkraft gehört nicht zum gemerkten Text, sonst entstünde beim Einblenden in jedem Bild ein neuer
        Ok((s, Flow { max, align: self.align, even: self.even, mirror: self.mirror.unwrap_or(false) }))
    }
}
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Look {
    color: Color,
    radius: f32,
    /// Rand in Punkten des Bildes: eine Zahl oder links, oben, rechts, unten
    slice: Option<Edge>,
    uv: [f32; 4],
}
impl Default for Look {
    fn default() -> Self {
        Self { color: WHITE, radius: 0.0, slice: None, uv: [0.0, 0.0, 1.0, 1.0] }
    }
}
#[derive(Deserialize, Clone, Copy)]
#[serde(untagged)]
enum Edge {
    All(f32),
    Each([f32; 4]),
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Frame {
    fill: Color,
    radius: f32,
    edge: f32,
    line: Color,
    soft: f32,
}
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Push {
    x: f32,
    y: f32,
    pivot: [f32; 2],
    scale: f32,
    turn: f32,
    alpha: f32,
}
impl Default for Push {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, pivot: [0.0; 2], scale: 1.0, turn: 0.0, alpha: 1.0 }
    }
}
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Board {
    /// Drehung um die Hochachse in Grad, ohne Angabe schaut die Tafel zur Kamera
    yaw: Option<f32>,
    /// Neigung nach hinten in Grad
    pitch: f32,
    /// Drehung eines Dings, zu der `yaw` und `pitch` dazukommen: So fährt eine Tafel mit und legt sich mit in die Kurve
    turn: Option<[f32; 4]>,
    /// Höhe von 100 Bildpunkten in Metern
    size: f32,
    /// Immer gleich groß auf dem Schirm, `size` zählt dann nicht
    fixed: bool,
    hide: f32,
    /// Nur für dieses Bild eines geteilten Bildschirms, ab 1
    view: Option<usize>,
}
impl Default for Board {
    fn default() -> Self {
        Self { yaw: None, pitch: 0.0, turn: None, size: 0.25, fixed: false, hide: 0.15, view: None }
    }
}

pub(super) fn fields<F: UserDataFields<UiU>>(f: &mut F) {
    f.add_field_method_get("rtl", |lua, _| with(lua, |w| w.ui.kit.is_rtl()));
    f.add_field_method_get("language", |lua, _| with(lua, |w| w.ui.kit.language()));
}
pub(super) fn methods<M: UserDataMethods<UiU>>(m: &mut M) {
    text(m);
    shapes(m);
    frames(m);
}
fn text<M: UserDataMethods<UiU>>(m: &mut M) {
    // Zeichnen, gibt Breite und Höhe zurück
    m.add_method("label", |lua, _, (x, y, t, o): (f32, f32, BorrowedStr, Option<Table>)| {
        let o: Label = table_or(lua, o)?;
        attempt(lua, |w| {
            let (s, flow) = o.style(&w.ui)?;
            let l = w.ui.kit.clone().layout(&t, &s, flow);
            let shown = o.shown.unwrap_or(f32::MAX);
            let from = o.first.unwrap_or(1).max(1) - 1;
            let rows = from..from.saturating_add(o.rows.unwrap_or(u16::MAX));
            w.ui.rich_rows(x, y - l.h * o.valign, &l, o.alpha.unwrap_or(1.0), shown, rows);
            Ok((l.w, l.h))
        })
    });
    // Nur messen: Breite, Höhe, Zeilen, Zeichen
    m.add_method("size", |lua, _, (t, o): (BorrowedStr, Option<Table>)| {
        let o: Label = table_or(lua, o)?;
        attempt(lua, |w| {
            let (s, flow) = o.style(&w.ui)?;
            let l = w.ui.kit.layout(&t, &s, flow);
            Ok((l.w, l.h, l.lines.len(), l.count))
        })
    });
    // Zeichen je Zeile
    m.add_method("rows", |lua, _, (t, o): (BorrowedStr, Option<Table>)| {
        let o: Label = table_or(lua, o)?;
        attempt(lua, |w| {
            let (s, flow) = o.style(&w.ui)?;
            let l = w.ui.kit.layout(&t, &s, flow);
            let mut n = vec![0u32; l.lines.len()];
            l.glyphs.iter().for_each(|g| n[g.row as usize] += 1);
            Ok(n)
        })
    });
    m.add_method("plain", |_, _, t: String| Ok(without_markup(&t)));
    m.add_method("key", |lua, _, n: String| attempt(lua, |w| Ok(w.ui.kit.key_label(&n))));
    m.add_method("style", |lua, _, n: String| {
        let s = attempt(lua, |w| w.ui.kit.style(&n).map_err(|e| mlua::Error::runtime(e.to_string())))?;
        let t = lua.create_table()?;
        t.set("font", s.font)?;
        t.set("size", s.size)?;
        t.set("line", s.line)?;
        t.set("spacing", s.spacing)?;
        t.set("color", lua.to_value(&s.color)?)?;
        Ok(t)
    });
    // Farben und Kästen aus ui.toml, für die Bausteine von `skald/ui`
    m.add_method("theme", |lua, _, ()| {
        let (color, boxes) = with(lua, |w| (w.ui.kit.desc.color.clone(), w.ui.kit.desc.boxes.clone()))?;
        // Ohne Kennzeichen für Listen, sonst ließen sie sich nicht abwandeln
        let plain = mlua::serde::SerializeOptions::new().set_array_metatable(false);
        let t = lua.create_table()?;
        (t.set("color", lua.to_value_with(&color, plain)?)?, t.set("box", lua.to_value_with(&boxes, plain)?)?);
        Ok(t)
    });
    m.add_method("has_icon", |lua, _, n: String| with(lua, |w| w.ui.kit.desc.icon.contains_key(&n)));
    m.add_method("has_style", |lua, _, n: String| with(lua, |w| w.ui.kit.style(&n).is_ok()));
}
fn shapes<M: UserDataMethods<UiU>>(m: &mut M) {
    m.add_method("image", |lua, _, (n, x, y, wide, high, o): (BorrowedStr, f32, f32, f32, f32, Option<Table>)| {
        let o: Look = table_or(lua, o)?;
        attempt(lua, |w| {
            let s = picture(w, &n)?;
            let slice = match o.slice {
                Some(Edge::All(v)) => [v; 4],
                Some(Edge::Each(v)) => v,
                None => [0.0; 4],
            };
            w.ui.image(&s, [x, y, wide, high], o.uv, o.color, o.radius, slice);
            Ok(())
        })
    });
    m.add_method("picture", |lua, _, n: String| attempt(lua, |w| picture(w, &n).map(|s| (s.size[0], s.size[1]))));
    m.add_method("icon", |lua, _, (n, x, y, size, c, sh): (BorrowedStr, f32, f32, f32, Option<Ink>, Option<f32>)| {
        attempt(lua, |w| {
            if w.ui.icon(&n, x, y, size, c.map_or(WHITE, |c| c.0), sh.unwrap_or(0.0)) {
                return Ok(());
            }
            let have: Vec<_> = w.ui.kit.desc.icon.keys().map(String::as_str).collect();
            bad(format!("ui.toml has no icon '{n}'. Available: {}", have.join(", ")))
        })
    });
    type Line = (f32, f32, f32, f32, f32, Ink, Option<Ink>, Option<f32>);
    m.add_method("line", |lua, _, (x, y, tx, ty, thick, a, b, soft): Line| {
        with(lua, |w| w.ui.stroke([x, y], [tx, ty], thick, a.0, b.unwrap_or(a).0, soft.unwrap_or(0.0)))
    });
    m.add_method("box", |lua, _, (x, y, wide, high, o): (f32, f32, f32, f32, Option<Table>)| {
        let o: Frame = table_or(lua, o)?;
        with(lua, |w| {
            let k = w.ui.k;
            w.ui.framed([x, y, wide, high], o.fill, o.radius, o.edge, o.line).soft = o.soft * k;
        })
    });
}
/// Bild aus ui/, mit "save:platz" das eines Spielstands, mit "chart:name" eine Karte aus [`crate::chart`]
pub(super) fn picture(w: &World, n: &str) -> R<std::sync::Arc<skald_render::Sheet>> {
    let have = || w.ui.kit.pictures.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
    if let Some(name) = n.strip_prefix("chart:") {
        return w.charts.get(name).cloned().map_or_else(|| bad(format!("nothing has drawn the map '{name}' yet")), Ok);
    }
    if let Some(slot) = n.strip_prefix("save:") {
        return w.saves.picture(slot).map_or_else(|| bad(format!("the save '{slot}' has no picture")), Ok);
    }
    match w.ui.kit.pictures.get(n) {
        Some(s) => Ok(s.clone()),
        None => bad(format!("the folder ui/ has no picture '{n}'. Available: {}", have())),
    }
}
fn frames<M: UserDataMethods<UiU>>(m: &mut M) {
    m.add_method("push", |lua, _, o: Option<Table>| {
        let o: Push = table_or(lua, o)?;
        with(lua, |w| w.ui.push(Vec2::new(o.x, o.y), o.pivot.into(), Vec2::splat(o.scale), o.turn, o.alpha))
    });
    m.add_method("clip", |lua, _, (x, y, wide, high): (f32, f32, f32, f32)| with(lua, |w| w.ui.clip(x, y, wide, high)));
    m.add_method("panel", |lua, _, (at, o): (V3, Option<Table>)| {
        let o: Board = table_or(lua, o)?;
        attempt(lua, |w| {
            let only = o.view.map(|n| view_number(w, Some(n))).transpose()?;
            w.ui.panel(Panel { pos: at.0, stands: o.stands(), hide: o.hide, only });
            Ok(())
        })
    });
    m.add_method("pop", |lua, _, ()| {
        attempt(lua, |w| {
            if w.ui.depth() == 0 {
                return bad("ui:pop() without ui:push, ui:clip or ui:panel");
            }
            w.ui.pop();
            Ok(())
        })
    });
}
impl Board {
    fn stands(&self) -> Stands {
        let step = self.size * 0.01;
        let own = self.turn.map(|q| Quat::from_array(q).normalize()).filter(|q| q.is_finite());
        let Some(y) = self.yaw.or(own.map(|_| 0.0)).map(f32::to_radians) else {
            return Stands::Facing((!self.fixed).then_some(step));
        };
        let p = self.pitch.to_radians();
        // Vorn ist −z: wer davorsteht, sieht rechts dort, wo für die Tafel links ist
        let front = Vec3::new(-y.sin(), 0.0, -y.cos());
        let q = own.unwrap_or(Quat::IDENTITY);
        let down = front * p.sin() - Vec3::Y * p.cos();
        Stands::Fixed { right: q * Vec3::Y.cross(front) * step, down: q * down * step }
    }
}
/// `ui:wrap` und `ui:measure`, mit den Schriften des Spiels, wenn es welche hat
pub(super) fn wrap(lua: &Lua, t: &str, size: f32, max: f32) -> R<Vec<String>> {
    with(lua, |w| if w.ui.kit.has_fonts() { w.ui.kit.wrap(t, size, max) } else { w.ui.font.wrap(t, size, max) })
}
pub(super) fn measure(lua: &Lua, t: &str, size: f32, spacing: f32) -> R<f32> {
    with(lua, |w| {
        let s = crate::ui::Text { size, spacing, ..Default::default() };
        if w.ui.kit.has_fonts() { w.ui.kit.simple(t, s).w } else { w.ui.font.width(t, size, spacing) }
    })
}
