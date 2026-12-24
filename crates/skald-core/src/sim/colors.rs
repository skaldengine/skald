//! Übersichten: eine Farbe je Zelle, je Straße und je Haus, dazu Umrisse von Ausgewähltem und Geplantem.
use super::{Living, report::ramp};
use glam::Vec2;
use skald_render::{Colors, Plan, PlanLine, rgba};
use skald_sim::{
    desc::SimDesc,
    rule::CELLS,
    town::{Town, col::*},
};
use std::sync::Arc;

/// Der Boden tritt zurück, damit die Farben der Häuser zählen
const DIM: [f32; 3] = [0.30, 0.31, 0.33];

impl Living {
    /// Was in diesem Bild auf dem Boden zu sehen ist
    pub(crate) fn ground_plan(&self) -> Option<Plan> {
        let mut p = match &self.paint {
            Some(p) => p.plan.clone(),
            None if self.has_nothing_drawn() => return None,
            // Ohne Stadt ist nichts gemalt. Farben und Linien brauchen trotzdem einen Plan, auf dem sie liegen
            None => {
                Plan { per_m: 1.0, w: 2, h: 2, grid: Arc::new(vec![Plan::point(99.0, 0); 4]), ..Default::default() }
            }
        };
        p.colors = self.colors.clone();
        p.lines = self.lines.clone();
        self.outlines(&mut p.lines);
        Some(p)
    }
    /// Ohne Stadt und ohne Striche braucht der Boden keinen Plan
    fn has_nothing_drawn(&self) -> bool {
        let hand = self.sim.factory.is_some() && !(self.ghosts.is_empty() && self.marked.is_empty());
        self.colors.is_none() && self.lines.is_empty() && self.ghost_lines.is_empty() && !hand
    }
    /// Farbkarte neu, höchstens viermal je Sekunde
    pub(super) fn recolor(&mut self, now: f32) {
        let Some(show) = self.show.clone() else {
            if self.colors.take().is_some() {
                self.streets(None);
            }
            return;
        };
        let due = self.colors.is_none() || now < self.colored.1 || now - self.colored.1 > 0.25;
        if !due && self.colored.0 == show {
            return;
        }
        let g = self.sim.stage.ground;
        let data = self.cells(&show);
        self.colors =
            Some(Colors { from: g.mid(0), per_m: 1.0 / g.cell, w: g.w as u32, h: g.h as u32, data: Arc::new(data) });
        self.streets(Some(&show));
        self.colored = (show, now);
    }
    fn cells(&self, show: &str) -> Vec<u32> {
        let n = self.sim.stage.ground.cells();
        let zones: Vec<[f32; 3]> = self.sim.desc.zone.values().map(|z| z.color).collect();
        match (show, &self.sim.town) {
            ("zones", Some(t)) => {
                let one = |z: &u8| zones.get((*z as usize).wrapping_sub(1)).map_or(rgba(DIM, 0.35), |c| rgba(*c, 0.6));
                t.zones.iter().map(one).collect()
            }
            _ => match layer(&self.sim.desc, show) {
                Some((k, d)) => {
                    let v = self.sim.stage.tables[CELLS].f(self.sim.layers[k].col);
                    let most = v.iter().fold(d.min, |a, b| a.max(*b));
                    // Bleibt alles weit unter der Grenze, zeigt die Karte den Bereich, den es gibt
                    let top = if d.max < 1e6 && most > d.max * 0.25 { d.max } else { most.max(d.min + 1e-3) };
                    let one = |v: &f32| {
                        let k = ((v - d.min) / (top - d.min)).clamp(0.0, 1.0);
                        rgba(scale(&d.colors, k), 0.35 + 0.4 * k)
                    };
                    v.iter().map(one).collect()
                }
                None => vec![rgba(DIM, 0.55); n],
            },
        }
    }
    /// Straßen nach Verkehr
    fn streets(&mut self, show: Option<&str>) {
        let (Some(p), Some(t)) = (&mut self.paint, &self.sim.town) else { return };
        for (k, _) in t.roads.live() {
            let Some(s) = p.road(k) else { continue };
            s.color = match show {
                Some("traffic") => rgba(ramp(1.0 - jam(t, k)), 0.9),
                Some(_) => rgba([0.55, 0.55, 0.56], 0.5),
                None => 0,
            };
        }
    }
    /// Ausgewählte Häuser und das geplante
    fn outlines(&self, out: &mut Vec<PlanLine>) {
        out.extend_from_slice(&self.ghost_lines);
        self.part_outlines(out);
        let Some(t) = &self.sim.town else { return };
        let mut frame = |c: [Vec2; 4], color: u32| {
            out.extend((0..4).map(|k| PlanLine { a: c[k].into(), b: c[(k + 1) % 4].into(), width: 0.05, color }));
        };
        let h = &self.sim.stage.tables[HOUSES];
        let marked = self.marked.iter().map(|m| super::decode(*m)).filter(|m| m.0 == HOUSES);
        for (_, id) in marked.take(12) {
            if let Some(r) = h.at(id) {
                frame(t.plan_of(&self.sim.stage, r).corners(), rgba([1.0, 0.82, 0.35], 1.0));
            }
        }
        // Viele zugleich zeigen ihre Farbe selbst, und jeder Strich kostet an jedem Bildpunkt
        if let [g] = &self.ghosts[..] {
            let size = t.list.works.get(g.kind).map_or(Vec2::ZERO, |w| w.size());
            let p = skald_sim::town::Plan::new(g.at, size, g.yaw);
            frame(p.corners(), if g.ok { rgba([0.4, 1.0, 0.5], 1.0) } else { rgba([1.0, 0.3, 0.2], 1.0) });
        }
    }
}
fn layer<'a>(d: &'a SimDesc, name: &str) -> Option<(usize, &'a skald_sim::LayerDesc)> {
    d.layer.iter().enumerate().find(|l| l.1.0 == name).map(|(k, (_, d))| (k, d))
}
/// Zwischen zwei bis fünf Farben
fn scale(c: &[[f32; 3]], k: f32) -> [f32; 3] {
    if c.is_empty() {
        return ramp(1.0 - k);
    }
    let q = k * (c.len() - 1) as f32;
    let i = (q as usize).min(c.len().saturating_sub(2));
    let (a, b) = (c[i], c[(i + 1).min(c.len() - 1)]);
    std::array::from_fn(|n| a[n] + (b[n] - a[n]) * (q - i as f32).clamp(0.0, 1.0))
}
/// Wie viel hier fährt und wie lange man wartet, 1 = Stau
fn jam(t: &Town, seg: u32) -> f32 {
    let (a, b) = (seg as usize * 2, seg as usize * 2 + 1);
    let most = |v: &[f32]| v.get(a).copied().unwrap_or(0.0).max(v.get(b).copied().unwrap_or(0.0));
    (most(&t.traffic.passed) / 120.0).min(0.5) + (most(&t.traffic.jam) / 20.0).min(0.5)
}

#[cfg(test)]
mod tests {
    #[test]
    fn colours_between_colours() {
        let c = [[0.0; 3], [1.0; 3], [0.0, 1.0, 0.0]];
        assert_eq!(super::scale(&c, 0.25), [0.5; 3]);
        assert_eq!(super::scale(&c, 1.0), [0.0, 1.0, 0.0]);
        assert_eq!(super::scale(&c[..1], 0.7), [0.0; 3]);
    }
}
