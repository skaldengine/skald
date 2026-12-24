//! Zwiebelhaut: die Haltungen davor und danach als Umrisse über der Figur, und der Weg, den Hände, Füße und Klinge nehmen.
use super::{
    doll, marks,
    read::{Clip, time},
};
use crate::{editor::Cx, lens::Lens, theme};
use egui::{Color32, Painter, Shape, Stroke};
use glam::Vec3;
use skald_core::world::{Figure, Puppet};

pub const BEFORE: Color32 = theme::LINK;
pub const AFTER: Color32 = theme::ACCENT;

/// Was über der Figur liegt. Bleibt, wenn eine andere Datei aufgeht
#[derive(Clone, Copy, Debug)]
pub struct Over {
    /// So viele Haltungen davor und danach
    pub ghosts: usize,
    /// Wege von Händen, Füßen und Klinge
    pub trails: bool,
    /// Griffe zum Ziehen
    pub grips: bool,
}
impl Default for Over {
    fn default() -> Self {
        Self { ghosts: 0, trails: false, grips: true }
    }
}
impl Over {
    /// Eine Haltung mehr auf jeder Seite, nach der dritten keine mehr
    pub fn more(&mut self) {
        self.ghosts = (self.ghosts + 1) % 4;
    }
}
/// Augenblicke der Umrisse: Zeit, danach statt davor, der wievielte. Eine Aufnahme hat keine Haltungen, dort sind es
/// gleiche Abstände
pub fn times(c: &Clip, secs: f32, now: f32, n: usize) -> Vec<(f32, bool, usize)> {
    let all: Vec<f32> = match c.motion() {
        Some(_) => {
            let step = (secs / 10.0).clamp(0.04, 0.2);
            let far = |i: usize| i as f32 * step;
            (1..=n).flat_map(|i| [now - far(i), now + far(i)]).filter(|t| (0.0..=secs).contains(t)).collect()
        }
        None => c.keys().iter().map(time).collect(),
    };
    let mut out = vec![];
    for after in [false, true] {
        let mut side: Vec<f32> =
            all.iter().copied().filter(|t| if after { *t > now + 2e-3 } else { *t < now - 2e-3 }).collect();
        side.sort_by(|a, b| (a - now).abs().total_cmp(&(b - now).abs()));
        out.extend(side.into_iter().take(n).enumerate().map(|(i, t)| (t, after, i)));
    }
    out
}
pub fn show(g: &Painter, cx: &mut Cx, l: &Lens, p: &Puppet, c: &Clip, (secs, t): (f32, f32)) {
    let over = cx.ed.clips.over;
    for (at, after, i) in times(c, secs, t, over.ghosts).into_iter().rev() {
        let Some(f) = doll::at(cx, p, &c.name, at) else { continue };
        let ink = if after { AFTER } else { BEFORE };
        doll::outline(g, l, p, &f, ink.gamma_multiply(0.8 / (i + 1) as f32), 2.5);
    }
    if over.trails {
        trails(g, cx, l, p, c, secs);
    }
}
/// Was einen Weg zeigt: Name des Knochens, `` für die Spitze der Klinge
const LINES: [(&str, Color32); 5] =
    [("", theme::BRIGHT), ("hand_r", AFTER), ("hand_l", BEFORE), ("foot_r", AFTER), ("foot_l", BEFORE)];

fn trails(g: &Painter, cx: &mut Cx, l: &Lens, p: &Puppet, c: &Clip, secs: f32) {
    let n = ((secs * 30.0) as usize).clamp(8, 72);
    let poses: Vec<_> = (0..=n).filter_map(|i| doll::at(cx, p, &c.name, i as f32 / n as f32 * secs)).collect();
    let place = |f: &Figure, b: &str| -> Option<Vec3> {
        if b.is_empty() { p.blade(f).map(|b| b.1) } else { p.rig().bone(b).map(|b| f.bones[b].1) }
    };
    for (b, ink) in LINES {
        let line: Vec<_> = poses.iter().filter_map(|f| l.at(place(f, b)?)).collect();
        g.add(Shape::line(line, Stroke::new(1.3, ink.gamma_multiply(0.55))));
        for k in c.keys() {
            let f = doll::at(cx, p, &c.name, time(k));
            if let Some(q) = f.and_then(|f| l.at(place(&f, b)?)) {
                g.circle_filled(q, 2.2, ink);
            }
        }
    }
    sweep(g, cx, l, p, c);
}
/// Die Fläche, die die Klinge überstreicht, solange sie trifft
pub fn sweep(g: &Painter, cx: &mut Cx, l: &Lens, p: &Puppet, c: &Clip) {
    for w in marks::windows(c) {
        let n = (((w.to - w.from) * 60.0) as usize).clamp(2, 40);
        let edge = |i: usize| {
            let t = w.from + (w.to - w.from) * i as f32 / n as f32;
            let f = doll::at(cx, p, &c.name, t)?;
            let (a, b, _) = p.blade(&f)?;
            Some((l.at(a)?, l.at(b)?))
        };
        let all: Vec<_> = (0..=n).map_while(edge).collect();
        for s in all.windows(2) {
            let [(a, b), (d, e)] = [s[0], s[1]];
            // Zwei Dreiecke: Als Viereck wäre es nicht immer konvex
            for t in [vec![a, b, e], vec![a, e, d]] {
                g.add(Shape::convex_polygon(t, theme::BAD.gamma_multiply(0.22), Stroke::NONE));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use skald_edit::ThingId;

    fn clip(v: serde_json::Value) -> Clip {
        Clip { beast: false, name: "x".into(), thing: ThingId(1), v, start: json!({}) }
    }
    #[test]
    fn neighbours_are_the_nearest_on_both_sides() {
        let c = clip(json!({ "key": [{ "t": 0 }, { "t": 0.2 }, { "t": 0.5 }, { "t": 0.9 }] }));
        assert_eq!(times(&c, 0.9, 0.5, 1), [(0.2, false, 0), (0.9, true, 0)]);
        assert_eq!(times(&c, 0.9, 0.0, 2), [(0.2, true, 0), (0.5, true, 1)]);
        let c = clip(json!({ "motion": "held/strike1" }));
        let all = times(&c, 1.0, 0.05, 1);
        assert!(all.len() == 1 && all[0].1 && (all[0].0 - 0.15).abs() < 1e-3, "{all:?}");
    }
}
