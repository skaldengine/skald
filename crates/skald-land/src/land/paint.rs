//! Woraus der Boden an einer Stelle besteht.
use super::Land;
use crate::{
    desc::{MOST_GROUNDS, StrokeMode},
    mask::Facts,
    noise::smooth,
    shape::Form,
};
use glam::Vec2;

/// Anteile der Böden, zusammen 1, in der Reihenfolge der Datei
pub type Paint = [f32; MOST_GROUNDS];

impl Land {
    /// `least`: Abstand der Punkte, damit schmale Wege auf groben Gittern nicht flimmern
    pub fn paint(&self, p: Vec2, f: &Facts, least: f32) -> Paint {
        let mut w = [0.0; MOST_GROUNDS];
        w[0] = 1.0;
        let s = self.setting();
        let mut over = |k: usize, a: f32| {
            if a > 0.0 {
                w.iter_mut().for_each(|w| *w *= 1.0 - a);
                w[k] += a;
            }
        };
        // Ohne Bedingung liegt nur der erste überall. Die übrigen malen dann Straßen und Pinsel
        for (k, m) in self.grounds.iter().enumerate().skip(1).filter(|g| !g.1.everywhere()) {
            over(k, m.broken(p, f, &s, least).clamp(0.0, 1.0));
        }
        for l in &self.lines {
            let Ok(Some(k)) = self.desc.ground_or_none(&l.desc.paint) else { continue };
            let half = l.widest * 0.5 + l.desc.shoulder();
            if let Some(n) = l.way.within(p, half + 1.0 + least) {
                let half = l.way.at(n.s).width * 0.5 + l.desc.shoulder();
                let ragged = crate::noise::fbm(p / 1.7, 91, 3, 0.6, least / 1.7) * 0.9;
                let edge = 0.5 + least * 0.5;
                let share = (half * 2.0 / least.max(0.01)).min(1.0);
                over(k, (1.0 - smooth(half - edge, half + edge, n.away + ragged)) * share);
            }
        }
        for form in self.forms() {
            let Some(st) = form.strokes().filter(|s| s.mode == StrokeMode::Paint) else { continue };
            if let Ok(Some(k)) = self.desc.ground_or_none(&form.d.ground) {
                over(k, st.cover(p) * form.d.strength.min(1.0));
            }
        }
        w
    }
    /// Womit gemalte Pflanzen-Pinsel die Menge einer Pflanze malnehmen
    pub fn planted(&self, p: Vec2, plant: &str) -> f32 {
        self.forms()
            .filter(|f| f.d.kinds.is_empty() || f.d.kinds.iter().any(|k| k == plant))
            .filter_map(|f| f.strokes().filter(|s| s.mode == StrokeMode::Plants))
            .fold(1.0, |k, s| k * s.factor(p))
    }
    fn forms(&self) -> impl Iterator<Item = &Form> {
        self.early.iter().chain(&self.late)
    }
    /// Nummer des Bodens, der überwiegt
    pub fn ground_at(&self, p: Vec2) -> Option<usize> {
        if self.desc.ground.is_empty() {
            return None;
        }
        let w = self.paint(p, &self.facts(p), 0.25);
        (0..self.desc.ground.len()).max_by(|a, b| w[*a].total_cmp(&w[*b]))
    }
    /// Sein Name, oder die Art der Straße, auf deren Fläche die Stelle liegt
    pub fn kind_at(&self, p: Vec2) -> &str {
        for l in self.lines.iter().rev().filter(|l| !l.desc.surface.is_empty()) {
            if let Some(n) = l.way.within(p, l.widest * 0.5)
                && n.away <= l.way.at(n.s).width * 0.5
            {
                return l.kind.word();
            }
        }
        self.ground_at(p).map_or("", |i| &self.desc.ground[i].name)
    }
}
