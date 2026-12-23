//! Messen: Punkte anklicken, Strecken, Höhenunterschied und Winkel stehen daneben. Ecken in der Nähe ziehen an.
use super::{Mouse, under};
use crate::{
    editor::Cx,
    theme,
    viewport::{Proj, drop::label, shapes::Wire, surface},
};
use egui::{Key, Modifiers, Painter, Stroke, Ui, vec2};
use glam::Vec3;

/// So nah in Punkten muss die Maus an einer Ecke sein
const PULL: f32 = 11.0;

#[derive(Default)]
pub struct Measure {
    pts: Vec<Vec3>,
}
impl Measure {
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, m: &Mouse) -> bool {
        cx.ed.look.hint = Some("Click points   Ctrl ignores corners   Backspace takes one back   Escape clears".into());
        let next = m.at.and_then(|at| {
            let corner = if m.mods.command { None } else { surface::vertex(cx, p, at, |_| true, PULL) };
            corner.map(|c| (c, true)).or_else(|| Some((under(cx, p, at)?.pos, false)))
        });
        if let Some((at, corner)) = next {
            if let Some(s) = p.at(at) {
                let c = if corner { theme::GOOD } else { theme::ACCENT };
                g.circle_stroke(s, if corner { 6.0 } else { 4.0 }, Stroke::new(1.6, c));
            }
            if m.clicked {
                self.pts.push(at);
            }
            if m.mods.shift
                && let Some(last) = self.pts.last()
            {
                // Umschalt zeigt vom letzten Punkt nur die Strecke auf dem Boden und die Höhe
                let foot = Vec3::new(at.x, last.y, at.z);
                line(g, p, *last, foot);
                line(g, p, foot, at);
            }
        }
        let all: Vec<Vec3> = self.pts.iter().copied().chain(next.map(|n| n.0)).collect();
        for w in all.windows(2) {
            line(g, p, w[0], w[1]);
        }
        for w in all.windows(3) {
            let a = angle(w[0], w[1], w[2]);
            if let Some(s) = p.at(w[1]) {
                // Außen an der Ecke, die Längen stehen an den Schenkeln
                let out = [w[0], w[2]].into_iter().filter_map(|q| Some((p.at(q)? - s).normalized()));
                let d = -out.fold(egui::Vec2::ZERO, |a, b| a + b).normalized();
                let d = if d.length() < 0.5 { vec2(0.0, 1.0) } else { d };
                label(g, s + d * 34.0 - vec2(26.0, 12.0), &format!("{a:.1}°"));
            }
        }
        for s in self.pts.iter().filter_map(|w| p.at(*w)) {
            g.circle(s, 3.5, theme::ACCENT, Stroke::new(1.0, theme::BRIGHT));
        }
        if self.pts.len() > 1 {
            let sum: f32 = self.pts.windows(2).map(|w| w[0].distance(w[1])).sum();
            cx.ed.look.hint =
                Some(format!("{} points, {} in total   Escape clears", self.pts.len(), length(sum * p.unit)));
        }
        if !self.pts.is_empty() {
            ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::Backspace) {
                    self.pts.pop();
                }
                if i.consume_key(Modifiers::NONE, Key::Escape) {
                    self.pts.clear();
                }
            });
        }
        !self.pts.is_empty()
    }
}
fn line(g: &Painter, p: &Proj, a: Vec3, b: Vec3) {
    Wire { g, p, stroke: Stroke::new(3.5, theme::shade(140)) }.line(a, b);
    Wire { g, p, stroke: Stroke::new(1.6, theme::ACCENT) }.line(a, b);
    let Some(s) = p.at((a + b) * 0.5) else { return };
    // Auch in einem vergrößerten Prefab zählen Meter der Welt
    let d = (b - a) * p.unit;
    let flat = d.x.hypot(d.z);
    let more = if d.y.abs() > 0.005 && flat > 0.005 {
        format!("   flat {}  up {}", length(flat), length(d.y))
    } else {
        String::new()
    };
    label(g, s + vec2(8.0, -26.0), &format!("{}{more}", length(d.length())));
}
/// Unter einem Meter in Zentimetern
pub fn length(m: f32) -> String {
    if m.abs() < 1.0 { format!("{:.1} cm", m * 100.0) } else { format!("{m:.2} m") }
}
/// Winkel bei `b` in Grad
fn angle(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let (u, v) = (a - b, c - b);
    if u.length() < 1e-4 || v.length() < 1e-4 { 0.0 } else { u.angle_between(v).to_degrees() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lengths_and_angles() {
        assert_eq!(
            (length(0.256), length(-0.5), length(12.3456)),
            ("25.6 cm".into(), "-50.0 cm".into(), "12.35 m".into())
        );
        assert!((angle(Vec3::X, Vec3::ZERO, Vec3::Y) - 90.0).abs() < 1e-3);
        assert_eq!(angle(Vec3::X, Vec3::X, Vec3::Y), 0.0);
    }
}
