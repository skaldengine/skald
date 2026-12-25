//! Griffe an der Figur: Hände, Füße, Hüfte und Klinge ziehen, Rücken und Kopf drehen. Jeder Zug schreibt in die Haltung
//! zur Zeit des Zeigers, und gibt es dort noch keine, entsteht sie.
use super::{
    Pick, doll,
    pull::{self, Act, Pull},
    read::Clip,
};
use crate::named::Named;
use crate::{editor::Cx, lens::Lens, theme};
use egui::{Align2, Color32, CursorIcon, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, vec2};
use glam::{Quat, Vec3};
use serde_json::Value;
use skald_core::{
    anim::Plan,
    world::{Figure, Puppet},
};
use std::borrow::Cow;

/// Eine Stelle zum Anfassen
pub struct Grip {
    /// Schlüssel im Text
    pub key: Cow<'static, str>,
    pub name: &'static str,
    pub at: Vec3,
    pub act: Act,
    pub ink: Color32,
}
const RIGHT: Color32 = theme::ACCENT;
const LEFT: Color32 = theme::LINK;
const MIDDLE: Color32 = theme::GOOD;

/// Welche Teile des Körpers diese Animation bestimmt: Beine, Rumpf, linker und rechter Arm, Kopf
fn covers(c: &Clip) -> [bool; 5] {
    let mask = c.v["mask"].as_str().unwrap_or(if c.v["upper"] == true { "upper" } else { "full" });
    let on = |all: &[&str]| all.contains(&mask);
    let trunk = on(&["full", "upper"]);
    [
        on(&["full", "lower"]),
        trunk,
        trunk || on(&["arms", "arm_l"]),
        trunk || on(&["arms", "arm_r"]),
        trunk || on(&["head"]),
    ]
}
/// Alle Griffe eines Menschen
fn human(p: &Puppet, f: &Figure, c: &Clip, t: f32) -> Vec<Grip> {
    let (u, [legs, trunk, left, right, head]) = (p.unit(), covers(c));
    let bone = |n: &str| p.rig().bone(n).map(|b| f.bones[b]);
    let mut out = vec![];
    let mut add = |on: bool, key: &'static str, name, at: Option<Vec3>, act, ink| {
        if let Some(at) = at.filter(|_| on) {
            out.push(Grip { key: key.into(), name, at, act, ink });
        }
    };
    let place = |n: &str| bone(n).map(|b| b.1);
    let turn = |n: &str| Act::Turn(bone(n).map_or(Quat::IDENTITY, |b| b.0));
    let between = |a: &str, b: &str| Some(place(a)?.lerp(place(b)?, 0.5));
    // Zuerst, was unten liegt: Wo sich Griffe überdecken, gewinnt der letzte
    let low = place("hips").map(|h| h - Vec3::Y * 0.13 * u);
    add(legs, "hips_rot", "Turn the hips", low, Act::Turn(Quat::IDENTITY), MIDDLE);
    add(trunk, "spine", "Turn the belly", between("spine", "chest"), turn("hips"), MIDDLE);
    add(trunk, "chest", "Turn the chest", between("chest", "neck"), turn("spine"), MIDDLE);
    let brow = bone("head").map(|(q, at)| at + q * Vec3::Y * 0.09 * u);
    add(head, "head", "Turn the head", brow, turn("chest"), MIDDLE);
    let two = c.value(t, "two").as_f64().unwrap_or(0.0) > 0.99;
    for (k, on) in [(0, left), (1, right)] {
        let ink = [LEFT, RIGHT][k];
        let (elbow, hand) =
            ([("elbow_l", "fore_l"), ("elbow_r", "fore_r")][k], [("hand_l", "blade_l"), ("hand_r", "blade")][k]);
        add(on, elbow.0, "Raise the elbow: up and down", place(elbow.1), Act::Bend(None, Vec2::UP), ink);
        // Was die Hand hält, zeigt vom Handteller weg
        let palm = f.weapon[k].w_axis.truncate();
        let edge = p.blade(f).filter(|_| k == 1).map_or(0.25 * u, |b| palm.distance(b.1));
        let tip = palm + f.weapon[k].x_axis.truncate() * edge;
        let free = k == 1 || !two;
        add(on && free, hand.1, "Point it", Some(tip), Act::Aim(palm), theme::BRIGHT);
        add(on && free, hand.0, "Move the hand", place(["hand_l", "hand_r"][k]), Act::Move(Quat::IDENTITY), ink);
    }
    for (k, side) in [(0, -1.0), (1, 1.0)] {
        let ink = [LEFT, RIGHT][k];
        let (foot, toe) = (["foot_l", "foot_r"][k], ["toe_l", "toe_r"][k]);
        add(
            legs,
            "knees",
            ["Left knee outwards", "Right knee outwards"][k],
            place(["shin_l", "shin_r"][k]),
            Act::Side(k, Vec3::X * side),
            ink,
        );
        add(legs, foot, "Turn the foot", place(toe), Act::Bend(Some(3), Vec2::X), ink);
        add(legs, foot, "Move the foot", place(foot), Act::Move(Quat::IDENTITY), ink);
    }
    add(legs, "hips", "Move the hips", place("hips"), Act::Move(Quat::IDENTITY), MIDDLE);
    out
}
/// Griffe eines Tiers. Hier sind alle Werte Unterschiede zu Gang und Boden
fn beast(plan: &Plan, f: &Figure, u: f32) -> Vec<Grip> {
    let mut out = vec![];
    let mut add = |key: &'static str, name, bone: Option<&usize>, high: f32, act, ink| {
        if let Some(b) = bone {
            out.push(Grip { key: key.into(), name, at: f.bones[*b].1 + Vec3::Y * high * u, act, ink });
        }
    };
    let free = || Act::Turn(Quat::IDENTITY);
    let (tail, fore, mid) = (plan.spine.first(), plan.spine.last(), plan.spine.get(plan.spine.len() / 2));
    add("turn", "Turn the whole body", mid, 0.45, free(), theme::BRIGHT);
    add("shift", "Move the whole body", mid, 0.25, Act::Move(Quat::IDENTITY), theme::BRIGHT);
    add("hips_rot", "Turn the hindquarters", tail, 0.3, free(), LEFT);
    add("chest_rot", "Turn the forequarters", fore, 0.3, free(), RIGHT);
    add("hips", "Move the hindquarters", tail, 0.0, Act::Move(Quat::IDENTITY), LEFT);
    add("chest", "Move the forequarters", fore, 0.0, Act::Move(Quat::IDENTITY), RIGHT);
    add("neck", "Turn the neck", plan.neck.first(), 0.12, free(), MIDDLE);
    add("head", "Turn the head", plan.head.as_ref(), 0.1, free(), MIDDLE);
    const FEET: [[&str; 2]; 2] = [["foot_fl", "foot_fr"], ["foot_hl", "foot_hr"]];
    let mut done: Vec<&str> = vec![];
    // Bei mehr als vier Beinen folgen die übrigen einem davon
    for l in &plan.legs {
        let key = FEET[(l.row > 0) as usize][l.right as usize];
        if !done.contains(&key) {
            done.push(key);
            add(
                key,
                "Move the foot",
                Some(&l.foot),
                0.0,
                Act::Move(Quat::IDENTITY),
                if l.right { RIGHT } else { LEFT },
            );
        }
    }
    out
}
pub fn show(ui: &mut Ui, cx: &mut Cx, l: &Lens, p: &Puppet, c: &Clip, t: f32) {
    if c.motion().is_some() || p.rig().free.is_some() {
        return;
    }
    let Some(f) = doll::at(cx, p, &c.name, t) else { return };
    let all = match &p.rig().beast {
        Some(b) => beast(b, &f, p.unit()),
        None => human(p, &f, c, t),
    };
    let g = ui.painter_at(l.rect);
    for grip in &all {
        let did = handle(ui, cx, &g, (l, p.unit()), grip, &c.value(t, &grip.key));
        if let Some(v) = did.value {
            put(ui, cx, c, t, &grip.key, v);
        }
        if did.click {
            cx.ed.clips.pick = c.at(t).map(|nr| Pick { list: "key", nr });
        }
    }
}
/// Was mit einem Griff geschah
#[derive(Default)]
pub struct Did {
    pub value: Option<Value>,
    pub click: bool,
    pub held: bool,
}
/// Einen Griff zeigen. `now` ist sein Wert, `u`: Meter in der Welt je Meter im Text
pub fn handle(ui: &mut Ui, cx: &mut Cx, g: &Painter, (l, u): (&Lens, f32), grip: &Grip, now: &Value) -> Did {
    let Some(at) = l.at(grip.at).filter(|q| l.rect.contains(*q)) else { return Did::default() };
    let id = ui.scope_id().with((grip.name, &grip.key));
    let r = ui.interact(Rect::from_center_size(at, Vec2::splat(15.0)), id, Sense::click_and_drag());
    r.named(egui::Role::GraphicsSymbol, &format!("{} {}", grip.name, grip.key));
    let (lit, held) = (r.hovered() || r.dragged(), r.dragged());
    draw(g, l, grip, at, lit);
    if r.drag_started() {
        cx.ed.clips.pull = Some(Pull::new(grip, now));
    }
    let mut did = Did { value: None, click: r.clicked(), held };
    if held && let Some(pull) = &mut cx.ed.clips.pull {
        let by = r.drag_delta();
        pull.moved(by, ui.input(|i| i.modifiers.shift));
        let v = pull.value(l, u);
        let text = format!("{}  {}", grip.key, pull::text(&v));
        doll::label(g, at + vec2(12.0, 0.0), Align2::LEFT_CENTER, &text, theme::BRIGHT);
        did.value = Some(v).filter(|_| by != Vec2::ZERO);
        return did;
    }
    let more = match grip.act {
        Act::Move(_) => "Drag it in the picture, with Shift towards you and away",
        Act::Turn(_) => "Drag to turn, with Shift around the line of sight",
        Act::Aim(_) => "Drag the end, with Shift towards you and away",
        Act::Bend(..) | Act::Side(..) | Act::Along(..) => "Drag",
    };
    r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(format!("{}. {more}", grip.name));
    did
}
fn draw(g: &Painter, l: &Lens, grip: &Grip, at: Pos2, lit: bool) {
    let edge = Stroke::new(if lit { 2.4 } else { 1.6 }, grip.ink);
    let r = |dark: f32, light: f32| if lit { light } else { dark };
    match grip.act {
        Act::Move(_) => {
            g.circle(at, r(5.0, 6.5), grip.ink.gamma_multiply(r(0.55, 0.9)), (1.0, theme::GAP));
        }
        Act::Turn(_) => {
            g.circle_stroke(at, r(7.5, 9.0), edge);
        }
        Act::Aim(palm) => {
            doll::stroke(g, l, palm, grip.at, (1.0, grip.ink.gamma_multiply(0.5)));
            let square = Rect::from_center_size(at, Vec2::splat(r(8.0, 10.0)));
            g.rect_stroke(square, 1.0, edge, StrokeKind::Middle);
        }
        Act::Along(..) => {
            let square = Rect::from_center_size(at, Vec2::splat(r(7.0, 9.0)));
            g.rect_filled(square, 1.0, grip.ink);
        }
        Act::Bend(..) | Act::Side(..) => {
            g.circle_stroke(at, r(3.2, 4.5), edge);
        }
    }
}
/// Einen Wert der Haltung zur Zeit `t` setzen. Steht dort keine, entsteht eine, die sonst nichts ändert
pub fn put(ui: &Ui, cx: &mut Cx, c: &Clip, t: f32, key: &str, v: Value) {
    let nr = match c.at(t) {
        Some(nr) => {
            cx.ed.step(ui.ctx(), "Change a pose", |p| p.set(c.thing, &format!("key.{nr}.{key}"), v));
            nr
        }
        None => {
            let (nr, mut new) = c.between(t);
            new[key] = v;
            cx.ed.step(ui.ctx(), "Change a pose", |p| p.insert_item(c.thing, "key", nr, new));
            nr
        }
    };
    cx.ed.clips.pick = Some(Pick { list: "key", nr });
}
