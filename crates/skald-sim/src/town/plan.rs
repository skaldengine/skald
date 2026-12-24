//! Die Stadt, wie sie jetzt steht, als `[[start.…]]`: So wird aus dem, was jemand gebaut hat, wieder eine Textdatei.
use super::*;
use crate::roads::Curve;
use std::fmt::Write;

impl Town {
    /// Wie viele Häuser jeder Art stehen
    pub fn kinds(&self, s: &Stage) -> Vec<(String, usize)> {
        let h = &s.tables[HOUSES];
        let mut n = vec![0; self.list.works.len()];
        h.each().for_each(|r| n[h.u(KIND)[r] as usize] += 1);
        self.list.works.iter().map(|w| w.name.clone()).zip(n).filter(|k| k.1 > 0).collect()
    }
    pub fn plan(&self, s: &Stage) -> String {
        let mut t = String::from("# Written by skald sim plan\n");
        for (_, r) in self.roads.live() {
            let p: Vec<String> = corners(&r.curve).iter().map(|p| point(*p)).collect();
            let kind = &self.roads.names[r.kind as usize];
            let _ = writeln!(t, "[[start.road]]\nkind = \"{kind}\"\npoints = [{}]", p.join(", "));
        }
        let h = &s.tables[HOUSES];
        for r in h.each() {
            let kind = &self.list.works[h.u(KIND)[r] as usize].name;
            let at = point(Vec2::new(h.f(crate::table::X)[r], h.f(crate::table::Z)[r]));
            let yaw = h.f(crate::table::HEADING)[r];
            let _ = writeln!(t, "[[start.building]]\nkind = \"{kind}\"\npos = {at}\nyaw = {yaw:.1}");
        }
        for (k, a, b) in self.fields(s, self.zones.clone()) {
            let all = [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)].map(point).join(", ");
            let _ = writeln!(t, "[[start.zone]]\nkind = \"{}\"\narea = [{all}]", self.list.zones[k].0);
        }
        t
    }
    /// Diese Zonen als möglichst große Rechtecke
    pub(super) fn fields(&self, s: &Stage, mut open: Vec<u8>) -> Vec<(usize, Vec2, Vec2)> {
        let (g, mut out) = (s.ground, vec![]);
        for i in 0..open.len() {
            let k = open[i];
            if k == 0 {
                continue;
            }
            let (x, z) = (i % g.w, i / g.w);
            let wide = (x..g.w).take_while(|x| open[z * g.w + x] == k).count();
            let row = |z: usize| (x..x + wide).all(|x| open[z * g.w + x] == k);
            let high = (z..g.h).take_while(|z| row(*z)).count();
            for z in z..z + high {
                open[z * g.w + x..z * g.w + x + wide].fill(0);
            }
            let half = Vec2::splat(g.cell * 0.5);
            out.push((k as usize - 1, g.mid(i) - half, g.mid((z + high - 1) * g.w + x + wide - 1) + half));
        }
        out
    }
}
fn point(p: Vec2) -> String {
    format!("[{:.2}, {:.2}]", p.x, p.y)
}
/// Punkte, durch die dieselbe Kurve wieder läuft
pub(super) fn corners(c: &Curve) -> Vec<Vec2> {
    let (a, b, n) = (c.at(0.0), c.at(c.len()), (c.len() / 12.0).ceil().max(1.0) as usize);
    let dir = (b - a).normalize_or_zero();
    let bent = c.pts.iter().any(|p| (Vec2::from(*p) - a).perp_dot(dir).abs() > 0.1);
    let n = if bent { n.max(2) } else { 1 };
    (0..=n).map(|k| c.at(c.len() * k as f32 / n as f32)).collect()
}
