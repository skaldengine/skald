//! Was die Figur trägt und wo man sie trifft: `[weapon]` und `hurt` aus `characters/<name>.toml`, an der Figur zu ziehen.
use super::{
    doll,
    grips::{Grip, handle},
    pull::Act,
    read::Clip,
};
use crate::{
    asset::AssetKind,
    editor::Cx,
    inspector::{form, hints::Hint::*, schema::Row, schema::row, text, value::tidy},
    lens::Lens,
    theme::{self, icons, widgets},
};
use egui::{Color32, ComboBox, DragValue, RichText, Ui};
use glam::{Quat, Vec3};
use serde_json::{Value, json};
use skald_core::world::Puppet;
use skald_edit::ThingId;

const WEAPON: Color32 = theme::BAD;
const BODY: Color32 = theme::GOOD;

/// Wo in der Datei etwas steht: das Ding und der Weg davor
struct Place {
    root: ThingId,
    weapon: Option<(ThingId, &'static str)>,
}
fn place(cx: &mut Cx) -> Option<(String, Place)> {
    let file = format!("characters/{}.toml", cx.ed.clips.who);
    let p = &mut cx.ed.docs.p;
    p.open(&file).ok()?;
    let root = p.root(&file)?;
    let inline = p.get(root, "weapon").map(|_| (root, "weapon."));
    let weapon = p.table(&file, "weapon").map(|t| (t, "")).or(inline);
    Some((file, Place { root, weapon }))
}
pub fn show(ui: &mut Ui, cx: &mut Cx, l: &Lens, p: &Puppet, c: &Clip, t: f32) {
    let Some(f) = doll::at(cx, p, &c.name, t) else { return };
    let Some((_, at)) = place(cx) else { return };
    let g = ui.painter_at(l.rect);
    let size = p.desc.scale;
    for (i, s) in p.hurt(&f).into_iter().enumerate() {
        let Some((a, b, r)) = s else { continue };
        let on = cx.ed.clips.spot == Some(i);
        doll::tube(&g, l, (a, b, r), if on { theme::BRIGHT } else { BODY.gamma_multiply(0.7) });
        let (key, side) = (format!("hurt.{i}.2"), l.across());
        let now = cx.ed.docs.p.get(at.root, &key).unwrap_or_default();
        let grip = Grip {
            key: key.into(),
            name: "How thick this part is",
            at: a.lerp(b, 0.5) + side * r,
            act: Act::Along(0, side),
            ink: if on { theme::BRIGHT } else { BODY },
        };
        let did = handle(ui, cx, &g, (l, size), &grip, &now);
        if let Some(v) = did.value.filter(|v| v.as_f64().is_some_and(|r| r > 0.0)) {
            cx.ed.step(ui.ctx(), "Change where it can be hit", |p| p.set(at.root, &grip.key, v));
        }
        if did.click || did.held {
            cx.ed.clips.spot = Some(i);
        }
    }
    let (Some(w), Some((id, before)), Some(edge)) = (&p.desc.weapon, at.weapon, p.blade(&f)) else { return };
    doll::tube(&g, l, edge, WEAPON);
    let hand = p.hand(&f);
    let (turn, along) = (Quat::from_mat4(&f.weapon[1]), hand.x_axis.truncate().normalize_or(Vec3::X));
    let palm = hand.w_axis.truncate();
    let mut all = vec![
        grip("offset", "Move the weapon in the hand", hand.transform_point3(w.offset), Act::Move(turn), theme::BRIGHT),
        grip("rot", "Turn the weapon in the hand", edge.0.lerp(edge.1, 0.5), Act::Turn(turn), theme::BRIGHT),
        grip("blade", "Where the edge begins", edge.0, Act::Along(0, along), WEAPON),
        grip("blade", "Where the edge ends", edge.1, Act::Along(1, along), WEAPON),
    ];
    if p.rig().human() {
        let at = palm - along * w.second * p.unit();
        all.push(grip("second", "Where the left hand grips", at, Act::Along(0, -along), theme::LINK));
    }
    let shown = [json!([0, 0, 0]), json!([0, 0, 0]), Value::Null, Value::Null, json!(0.115)];
    for (g2, none) in all.into_iter().zip(shown) {
        let path = format!("{before}{}", g2.key);
        let now = cx.ed.docs.p.get(id, &path).unwrap_or(none);
        // Die Schneide misst in der Größe der Waffe, die zweite Hand in der des Körpers
        let u = match &*g2.key {
            "blade" => size * w.scale,
            "second" => p.unit(),
            _ => size,
        };
        if let Some(v) = handle(ui, cx, &g, (l, u), &g2, &now).value {
            cx.ed.step(ui.ctx(), "Change the weapon", |p| p.set(id, &path, v));
        }
    }
}
fn grip(key: &'static str, name: &'static str, at: Vec3, act: Act, ink: Color32) -> Grip {
    Grip { key: key.into(), name, at, act, ink }
}
/// Rechts daneben als Zahlen
pub fn fields(ui: &mut Ui, cx: &mut Cx, p: Option<&Puppet>) {
    let who = cx.ed.clips.who.clone();
    let Some((file, at)) = place(cx) else {
        ui.label(RichText::new(format!("characters/{who}.toml cannot be read")).color(theme::BAD));
        return;
    };
    ui.label(theme::strong(format!("What {who} holds")));
    match at.weapon {
        Some((id, before)) => {
            for r in weapon() {
                let (from, at) = (row(before.trim_end_matches('.'), r), [id.into()]);
                form::row(ui, cx, &at, &from);
            }
        }
        None => {
            if ui.button(format!("{}  Give it a weapon", icons::SWORD)).clicked() {
                let v = json!({ "model": "", "blade": [0.1, 0.9, 0.05] });
                cx.ed.edit("Give it a weapon", |p| p.add_table(&file, "weapon", false, v).map(|_| ()));
            }
        }
    }
    ui.add_space(10.0);
    let all = cx.ed.docs.p.get(at.root, "hurt").and_then(|v| v.as_array().cloned()).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label(theme::strong("Where it can be hit"));
        if widgets::mini(ui, icons::PLUS, "Another part").clicked() {
            let names = p.map(|p| p.rig().names.clone()).unwrap_or_default();
            let pick = |n: &str, i: usize| {
                names.iter().find(|x| *x == n).or(names.get(i)).cloned().unwrap_or_else(|| n.into())
            };
            let v = json!([pick("hips", 0), pick("chest", 1), 0.2]);
            let done = cx.ed.edit("Another part to hit", |p| match all.is_empty() {
                true => p.set(at.root, "hurt", json!([v])),
                false => p.insert_item(at.root, "hurt", all.len(), v),
            });
            if done.is_some() {
                cx.ed.clips.spot = Some(all.len());
            }
        }
    });
    let t = "Capsules between two bones: how thick, and a name for the script. Without a name the second bone decides";
    ui.label(theme::small(t).color(theme::FAINT));
    for (i, s) in all.iter().enumerate() {
        ui.push_id(("spot", i), |ui| spot(ui, cx, p, at.root, i, s));
    }
}
fn spot(ui: &mut Ui, cx: &mut Cx, p: Option<&Puppet>, root: ThingId, i: usize, s: &Value) {
    let on = cx.ed.clips.spot == Some(i);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let dot = RichText::new(if on { icons::RADIO_BUTTON } else { icons::CIRCLE }).size(12.0);
        if ui.selectable_label(on, dot).on_hover_text("Show it").clicked() {
            cx.ed.clips.spot = Some(i).filter(|_| !on);
        }
        for k in 0..2 {
            let now = s[k].as_str().unwrap_or_default();
            let names = p.map_or(&[] as &[String], |p| p.rig().names.as_slice());
            let c = ComboBox::from_id_salt(k).width(74.0).selected_text(now).icon(widgets::caret);
            let new = c.show_ui(ui, |ui| names.iter().find(|n| ui.selectable_label(*n == now, *n).clicked()));
            crate::named::Named::named(&new.response, egui::Role::ComboBox, "Part of the body");
            if let Some(n) = new.inner.flatten() {
                cx.ed.edit("Change where it can be hit", |p| p.set(root, &format!("hurt.{i}.{k}"), json!(n)));
            }
        }
        let old = s[2].as_f64().unwrap_or(0.0);
        let mut r = old;
        let d = DragValue::new(&mut r).range(0.005..=20.0).speed(0.002).suffix(" m").max_decimals(3);
        if ui.add(d).changed() && r != old {
            cx.ed.step(ui.ctx(), "Change where it can be hit", |p| p.set(root, &format!("hurt.{i}.2"), tidy(r)));
        }
        if widgets::mini(ui, icons::TRASH, "Remove").clicked() {
            cx.ed.edit("Remove a part to hit", |p| p.unset(root, &format!("hurt.{i}")));
            cx.ed.clips.spot = None;
        }
    });
    if on && let Some(t) = text::line(ui, s[3].as_str().unwrap_or_default(), true) {
        let mut v = s.clone();
        if let Some(a) = v.as_array_mut() {
            a.truncate(3);
            a.extend(Some(json!(t.trim())).filter(|_| !t.trim().is_empty()));
        }
        cx.ed.step(ui.ctx(), "Name a part to hit", |p| p.set(root, &format!("hurt.{i}"), v));
    }
}
fn weapon() -> Vec<Row> {
    let m = Step(0.005, " m");
    vec![
        ("model", "Model", "", Asset(AssetKind::Model), json!(""), "Without one it begins unarmed"),
        (
            "offset",
            "Moved in the hand",
            "",
            m,
            json!([0, 0, 0]),
            "Along the weapon, across it, and towards the knuckles",
        ),
        ("rot", "Turned in the hand", "", Step(0.5, "°"), json!([0, 0, 0]), "Turn, bend, tilt"),
        ("scale", "Size", "", Step(0.01, "×"), json!(1), ""),
        ("second", "Left hand grips behind", "", m, json!(0.115), "Where a pose sets two = 1. Along the weapon"),
        (
            "fist",
            "Fingers close",
            "",
            Range(0.0, 1.0, ""),
            json!(0.5),
            "Without it they lie around the grip of the model",
        ),
        (
            "blade",
            "Edge: from, to, thick",
            "",
            Step(0.005, " m"),
            json!([0, 1, 0.05]),
            "The part that hits, along the weapon",
        ),
    ]
}
