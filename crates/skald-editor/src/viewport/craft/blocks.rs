//! Körper aufziehen: Grundfläche ziehen, loslassen, Höhe mit der Maus, klicken. So steht ein Raum in einer Minute.
use super::{Mouse, forms, measure::length, under};
use crate::{
    editor::Cx,
    pose, theme,
    viewport::{Proj, drop::label, gizmo::step, shapes::Wire},
};
use anyhow::Result;
use egui::{Key, Modifiers, Painter, Stroke, Ui, vec2};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use skald_edit::{ThingId, ThingKind, json};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Set {
    pub form: String,
    /// Höhe des letzten Körpers, die nächste beginnt damit
    pub height: f32,
    pub solid: bool,
}
impl Default for Set {
    fn default() -> Self {
        Self { form: forms::FORMS[0].model.into(), height: 2.5, solid: true }
    }
}
#[derive(Default)]
pub struct Draft {
    /// Zwei Ecken der Grundfläche
    base: Option<[Vec3; 2]>,
    /// Die Grundfläche steht, jetzt kommt die Höhe
    up: Option<f32>,
}
impl Draft {
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, m: &Mouse) -> bool {
        let snap = |v: f32| if cx.ed.prefs.snap != m.mods.command { step(v, cx.ed.prefs.snap_move) } else { v };
        cx.ed.look.hint = Some(
            match (self.base, self.up) {
                (None, _) => "Drag the floor plan   Ctrl switches the grid   Q goes back to selecting",
                (_, None) => "Shift makes it square   Escape cancels",
                _ => "Move for the height, then click   Escape cancels",
            }
            .into(),
        );
        if self.base.is_some() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            *self = Self::default();
            return false;
        }
        match (self.base, self.up) {
            (None, _) => {
                let Some(h) = m.at.and_then(|at| under(cx, p, at)) else { return false };
                let at = Vec3::new(snap(h.pos.x), tidy(h.pos.y), snap(h.pos.z));
                let w = Wire { g, p, stroke: Stroke::new(1.5, theme::ACCENT) };
                [Vec3::X, Vec3::Z].iter().for_each(|a| w.line(at - *a * 0.3, at + *a * 0.3));
                if m.press {
                    self.base = Some([at; 2]);
                }
            }
            (Some([a, b]), None) => {
                let hit = ui.ctx().pointer_latest_pos().and_then(|at| flat(p.ray(at), a.y));
                let mut b = hit.map_or(b, |h| Vec3::new(snap(h.x), a.y, snap(h.z)));
                if m.mods.shift {
                    let d = b - a;
                    let s = d.x.abs().max(d.z.abs());
                    b = a + Vec3::new(s.copysign(d.x), 0.0, s.copysign(d.z));
                }
                self.base = Some([a, b]);
                if !m.down {
                    // Nur geklickt: ein Meter im Quadrat
                    let small = (b - a).abs().x.max((b - a).abs().z) < 0.05;
                    if small {
                        self.base = Some([a - Vec3::new(0.5, 0.0, 0.5), a + Vec3::new(0.5, 0.0, 0.5)]);
                    } else if (b - a).abs().x.min((b - a).abs().z) < 0.05 {
                        // Eine Linie wird zur Wand
                        let thin = if (b - a).x.abs() < 0.05 { Vec3::X } else { Vec3::Z } * 0.1;
                        self.base = Some([a - thin, b + thin]);
                    }
                    self.up = Some(cx.ed.look.craft.block.height);
                }
                self.draw(g, p, 0.0);
            }
            (Some([_, b]), Some(old)) => {
                let h = m.at.map_or(old, |at| snap(rise(p.ray(at), b)));
                self.up = Some(h);
                self.draw(g, p, h);
                if m.press && h.abs() > 0.005 {
                    cx.ed.look.craft.block.height = h.abs();
                    self.build(cx, h);
                    *self = Self::default();
                }
            }
        }
        ui.ctx().request_repaint();
        self.base.is_some()
    }
    fn draw(&self, g: &Painter, p: &Proj, h: f32) {
        let Some([a, b]) = self.base else { return };
        let half = Vec3::new((b.x - a.x).abs(), h.abs(), (b.z - a.z).abs()) * 0.5;
        let mid = Vec3::new((a.x + b.x) * 0.5, a.y + h * 0.5, (a.z + b.z) * 0.5);
        for (w, c) in [(4.0, theme::shade(120)), (1.8, theme::ACCENT)] {
            let x = Mat4::from_scale_rotation_translation(half, Quat::IDENTITY, mid);
            Wire { g, p, stroke: Stroke::new(w, c) }.cube(x);
        }
        if let Some(s) = p.at(mid) {
            let mut t = format!("{} × {}", length(half.x * 2.0), length(half.z * 2.0));
            if h != 0.0 {
                t += &format!("   high {}", length(h.abs()));
            }
            label(g, s + vec2(14.0, 14.0), &t);
        }
    }
    fn build(&self, cx: &mut Cx, h: f32) {
        let Some(base) = self.base else { return };
        let set = cx.ed.look.craft.block.clone();
        let f = forms::find(&set.form);
        let (at, turn, scale) = place(base, h, f.rises);
        let new = make(cx, f, &set, at, turn, scale);
        match new {
            Ok(id) => cx.ed.select.only(id),
            Err(e) => cx.ed.toasts.add(crate::toast::Tone::Bad, format!("{e:#}")),
        }
    }
}
fn make(cx: &mut Cx, f: &forms::Form, set: &Set, at: Vec3, turn: f32, scale: Vec3) -> Result<ThingId> {
    let game = cx.ed.docs.p.game().to_path_buf();
    forms::supply(&game, f)?;
    // Erst das Material, sonst fehlt es dem Modell einen Augenblick lang
    let p = &mut cx.ed.docs.p;
    p.open_or_create("materials.toml")?;
    let (file, after) = cx.ed.docs.target(cx.ed.select.primary());
    let p = &mut cx.ed.docs.p;
    p.transact(&format!("Build a {}", f.title.to_lowercase()), |p| {
        if p.table("materials.toml", forms::MATERIAL).is_none() {
            let v = json!({ "a": { "set": forms::MATERIAL, "size": 1.0 } });
            p.add_table("materials.toml", forms::MATERIAL, false, v)?;
        }
        let mut v = json!({
            "model": f.model,
            "pos": pose::round(at, 1000.0),
            "scale": pose::round(scale, 1000.0),
        });
        if turn != 0.0 {
            v["rot"] = json!([turn, 0, 0]);
        }
        if set.solid {
            v["collider"] = json!({ "shape": "mesh" });
        }
        p.add(&file, ThingKind::Entity, v, after)
    })
}
/// Aus Grundfläche und Höhe: Ort, Drehung um y in Grad, Größe. Was ansteigt, tut das in Zugrichtung
fn place([a, b]: [Vec3; 2], h: f32, rises: bool) -> (Vec3, f32, Vec3) {
    let at = Vec3::new((a.x + b.x) * 0.5, a.y + h.min(0.0), (a.z + b.z) * 0.5);
    let d = b - a;
    let size = Vec3::new(d.x.abs(), h.abs(), d.z.abs());
    if !rises {
        return (at, 0.0, size);
    }
    // Ohne Drehung geht es nach −z hinauf
    if d.x.abs() > d.z.abs() {
        (at, if d.x > 0.0 { -90.0 } else { 90.0 }, Vec3::new(size.z, size.y, size.x))
    } else {
        (at, if d.z > 0.0 { 180.0 } else { 0.0 }, size)
    }
}
fn tidy(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}
/// Strahl und waagrechte Ebene
fn flat((o, d): (Vec3, Vec3), y: f32) -> Option<Vec3> {
    let k = (y - o.y) / d.y;
    (k.is_finite() && k > 0.0 && k < 2000.0).then(|| o + d * k)
}
/// Höhe über `b`, an der der Strahl der Senkrechten durch `b` am nächsten kommt
fn rise((o, d): (Vec3, Vec3), b: Vec3) -> f32 {
    let w = o - b;
    let (k, dw, yw) = (d.y, d.dot(w), w.y);
    let n = 1.0 - k * k;
    if n < 1e-4 { 0.0 } else { (yw - k * dw) / n }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_height_follows_the_mouse() {
        let o = Vec3::new(0.0, 2.0, 10.0);
        let to = Vec3::new(1.0, 3.0, -2.0);
        let y = rise((o, (to - o).normalize()), Vec3::new(1.0, 0.5, -2.0));
        assert!((y - 2.5).abs() < 1e-3, "{y}");
    }
    #[test]
    fn ramps_rise_the_way_they_were_drawn() {
        let up = |t: f32| Quat::from_rotation_y(t.to_radians()) * Vec3::NEG_Z;
        for to in [Vec3::X * 4.0, Vec3::X * -4.0, Vec3::Z * 4.0, Vec3::Z * -4.0] {
            let (_, turn, size) = place([Vec3::ZERO, to + Vec3::new(0.5, 0.0, 0.5)], 1.0, true);
            assert!(up(turn).dot(to) > 3.9, "{to} {turn}");
            assert!(size.z > size.x, "{size}");
        }
        assert_eq!(place([Vec3::ZERO, Vec3::ONE], -2.0, false).0.y, -2.0);
    }
}
