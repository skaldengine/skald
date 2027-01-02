use crate::{
    pose,
    theme::{self, icons, widgets},
};
use egui::{Color32, FontId, Pos2, Stroke, Ui, pos2, vec2};
use glam::Vec3;
use skald_edit::{Info, Kind, ThingKind, Value};

const DOT: f32 = 9.0;

pub struct Words {
    pub title: String,
    pub icon: &'static str,
    pub more: String,
    pub tint: Option<Color32>,
}
pub fn describe(i: &Info, v: Option<&Value>) -> Words {
    let (title, icon) = crate::beside::look(i, v).unwrap_or_else(|| look(i, v));
    Words { more: more(i, v, &title), tint: tint(i, v), title, icon }
}
pub fn pair(ui: &Ui, at: Pos2, end: f32, title: (&str, Color32, bool), more: (&str, Color32), dots: [bool; 2]) -> bool {
    let count = dots.iter().filter(|on| **on).count() as f32;
    let front = if count > 0.0 { count * DOT + 8.0 } else { 0.0 };
    let font = if title.2 { theme::bold(13.0) } else { FontId::proportional(13.0) };
    let name = widgets::cut_as(ui, title.0, font, title.1, end - at.x - front);
    let (size, mut cut) = (name.size(), name.elided);
    ui.painter().galley(at - vec2(0.0, size.y / 2.0), name, title.1);
    let mut x = at.x + size.x + 8.0;
    if dots[0] {
        ui.painter().circle_filled(pos2(x, at.y), 3.0, theme::accent());
        x += DOT;
    }
    if dots[1] {
        ui.painter().circle_stroke(pos2(x, at.y), 3.0, Stroke::new(1.2, theme::agent()));
        x += DOT;
    }
    if more.0.is_empty() {
        return cut;
    }
    if end - x < 24.0 {
        return true;
    }
    let text = widgets::cut(ui, more.0, 11.5, more.1, end - x);
    cut |= text.elided;
    ui.painter().galley(pos2(x, at.y - text.size().y / 2.0), text, more.1);
    cut
}
pub fn text(v: Option<&Value>, k: &str) -> Option<String> {
    v?.get(k)?.as_str().filter(|t| !t.is_empty()).map(String::from)
}
fn at<'v>(v: Option<&'v Value>, path: &str) -> Option<&'v Value> {
    path.split('.').try_fold(v?, |v, k| v.get(k))
}
fn number(v: Option<&Value>, path: &str) -> Option<f32> {
    at(v, path)?.as_f64().map(|n| n as f32)
}
fn more(i: &Info, v: Option<&Value>, title: &str) -> String {
    let Kind::Thing(k) = i.kind else { return crate::beside::more(i, v) };
    let made = text(v, "model").or(text(v, "prefab")).or(text(v, "character")).filter(|m| m != title);
    let power = |path: &str| number(v, path).map(|p| format!("power {}", (p * 10.0).round() / 10.0));
    let what = match k {
        ThingKind::Place => Some(format!("{} {}", i.rows, if i.rows == 1 { "row" } else { "rows" })),
        ThingKind::Scatter => number(v, "count").map(|n| format!("{n} copies")),
        ThingKind::Light => power("power"),
        ThingKind::Zone => text(v, "scene"),
        ThingKind::Decal => text(v, "material"),
        _ => made.or_else(|| power("light.power")).or_else(|| power("fire.power")),
    };
    let place = || {
        let p = at(v, "pos").and_then(pose::vec3)?;
        let n = |x: f32| (x * 10.0).round() / 10.0;
        Some(format!("at {}, {}, {}", n(p.x), n(p.y), n(p.z)))
    };
    let place = i.name.is_empty().then(place).flatten().filter(|_| k != ThingKind::Place);
    [what, place].into_iter().flatten().collect::<Vec<_>>().join("  ")
}
fn tint(i: &Info, v: Option<&Value>) -> Option<Color32> {
    let own = matches!(i.kind, Kind::Thing(ThingKind::Light));
    let path = if own { "color" } else { "light.color" };
    if !own && at(v, "light").is_none() || at(v, "model").is_some() || at(v, "character").is_some() {
        return None;
    }
    let c = at(v, path).and_then(pose::vec3).unwrap_or(Vec3::new(1.0, 0.45, 0.14));
    Some(bright(c))
}
pub fn bright(c: Vec3) -> Color32 {
    let c = (c / c.max_element().max(1e-3)).clamp(Vec3::ZERO, Vec3::ONE).powf(1.0 / 2.2) * 255.0;
    Color32::from_rgb(c.x as u8, c.y as u8, c.z as u8)
}
fn look(i: &Info, v: Option<&Value>) -> (String, &'static str) {
    let has = |k: &str| at(v, k).is_some();
    let label = |other: &str| if i.name.is_empty() { other.into() } else { i.name.clone() };
    match i.kind {
        Kind::Root => {
            (if i.file.matches('/').count() > 1 { i.file.clone() } else { "Scene".into() }, icons::FILM_SLATE)
        }
        Kind::Table => match i.key.as_str() {
            "env" => ("Environment".into(), icons::of_kind("env")),
            "camera" => ("Start camera".into(), icons::of_kind("camera")),
            "fire" => ("Fire".into(), icons::of_kind("fire")),
            "key_light" => ("Light of the figures".into(), icons::of_kind("light")),
            "traffic" => ("Traffic".into(), icons::of_kind("traffic")),
            "presets" => ("Quality in this scene".into(), icons::GAUGE),
            k @ ("compute" | "screen") => {
                let shader = at(v, "shader").and_then(|s| s.as_str()).unwrap_or(k);
                (label(shader), icons::of_kind(k))
            }
            k => (k.into(), icons::of_kind(k)),
        },
        Kind::Thing(ThingKind::Entity) if has("character") => (i.label.clone(), icons::of_kind("character")),
        Kind::Thing(ThingKind::Entity) if !has("model") && has("fire") => (label("fire"), icons::of_kind("fire")),
        Kind::Thing(ThingKind::Entity) if !has("model") && has("light") => (label("light"), icons::of_kind("light")),
        Kind::Thing(ThingKind::Entity) if !has("model") => (label("wall"), icons::CUBE_TRANSPARENT),
        Kind::Thing(k) => (i.label.clone(), icons::of_kind(k.key())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    #[test]
    fn lights_tell_each_other_apart() {
        let i = |name: &str| Info {
            kind: Kind::Thing(ThingKind::Light),
            key: "light".into(),
            name: name.into(),
            label: "light".into(),
            id: skald_edit::ThingId(1),
            file: String::new(),
            line: 1,
            group: String::new(),
            rows: 0,
        };
        let v = json!({ "pos": [1.26, 2, -3], "power": 12.0, "color": [0.5, 1.0, 0.0] });
        let w = describe(&i(""), Some(&v));
        assert_eq!(w.more, "power 12  at 1.3, 2, -3");
        assert_eq!(w.tint, Some(Color32::from_rgb(186, 255, 0)));
        assert_eq!(describe(&i("lamp"), Some(&v)).more, "power 12");
    }
}
