//! Umrisse von Buchstaben und Zeichen als gerade Stücke, dazu das Abstandsfeld daraus.
use glam::Vec2;
use skrifa::PathSink;

/// Umriss in Punkten des Bogens, y nach oben
#[derive(Default, Clone)]
pub struct Outline {
    segs: Vec<[Vec2; 2]>,
    first: Vec2,
    at: Vec2,
}
/// Abstandsfeld: 0.5 auf der Kante, innen heller. `x`, `y`: linke obere Ecke zum Ursprung des Buchstabens, y nach oben
pub struct Field {
    pub w: u32,
    pub h: u32,
    pub x: f32,
    pub y: f32,
    pub px: Vec<u8>,
}

impl PathSink for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.close();
        (self.first, self.at) = (Vec2::new(x, y), Vec2::new(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = Vec2::new(x, y);
        if p != self.at {
            self.segs.push([self.at, p]);
            self.at = p;
        }
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let (a, c, b) = (self.at, Vec2::new(cx, cy), Vec2::new(x, y));
        self.bend((a - c * 2.0 + b).length(), |t| a.lerp(c, t).lerp(c.lerp(b, t), t));
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        let (p, a, b, q) = (self.at, Vec2::new(ax, ay), Vec2::new(bx, by), Vec2::new(x, y));
        let off = (p - a * 2.0 + b).length().max((a - b * 2.0 + q).length()) * 1.5;
        self.bend(off, |t| {
            let m = a.lerp(b, t);
            p.lerp(a, t).lerp(m, t).lerp(m.lerp(b.lerp(q, t), t), t)
        });
    }
    fn close(&mut self) {
        let f = self.first;
        self.line_to(f.x, f.y);
    }
}
impl Outline {
    pub fn points(&self) -> impl Iterator<Item = Vec2> {
        self.segs.iter().flatten().copied()
    }
    /// Kurve in so viele Stücke teilen, dass keines mehr als ein Vierzigstel Punkt danebenliegt
    fn bend(&mut self, off: f32, f: impl Fn(f32) -> Vec2) {
        let n = (off * 10.0).sqrt().ceil().clamp(1.0, 24.0) as u32;
        for i in 1..=n {
            let p = f(i as f32 / n as f32);
            self.line_to(p.x, p.y);
        }
    }
    /// Umlaufzahl eines Punktes, 0 = außen
    fn winding(&self, p: Vec2) -> i32 {
        self.segs.iter().map(|s| cross(s, p.y).filter(|(x, _)| *x > p.x).map_or(0, |c| c.1)).sum()
    }
    /// Kanten im Inneren, wo sich zwei Teile überlappen, gehören nicht zum Rand
    fn rim(&self) -> Vec<[Vec2; 2]> {
        let inside = |s: &[Vec2; 2]| {
            let (m, n) = ((s[0] + s[1]) * 0.5, (s[1] - s[0]).perp().normalize_or_zero() * 0.02);
            self.winding(m + n) != 0 && self.winding(m - n) != 0
        };
        self.pieces().into_iter().filter(|s| !inside(s)).collect()
    }
    /// Kanten dort geteilt, wo sie andere kreuzen. Teile, die sich überlappen, haben vor allem veränderliche Schriften
    fn pieces(&self) -> Vec<[Vec2; 2]> {
        let mut out = Vec::with_capacity(self.segs.len());
        let mut at = vec![];
        for s in &self.segs {
            at.clear();
            at.extend(self.segs.iter().filter_map(|o| crossing(s, o)));
            at.sort_by(f32::total_cmp);
            let mut from = s[0];
            for t in &at {
                let to = s[0].lerp(s[1], *t);
                out.push([from, to]);
                from = to;
            }
            out.push([from, s[1]]);
        }
        out.retain(|s| s[0].distance_squared(s[1]) > 1e-8);
        out
    }
    /// Abstandsfeld mit `reach` Punkten Reichweite nach innen und außen. Leeres ergibt `None`
    pub fn field(mut self, reach: f32) -> Option<Field> {
        self.close();
        if self.segs.is_empty() {
            return None;
        }
        let lo = self.points().fold(Vec2::MAX, Vec2::min) - reach;
        let hi = self.points().fold(Vec2::MIN, Vec2::max) + reach;
        let (x, y) = (lo.x.floor(), hi.y.ceil());
        let (w, h) = ((hi.x - x).ceil() as usize, (y - lo.y).ceil() as usize);
        let mut far = vec![reach * reach; w * h];
        let place = |i: usize, j: usize| Vec2::new(x + i as f32 + 0.5, y - j as f32 - 0.5);
        for [a, b] in self.rim() {
            let (l, r) = (a.min(b) - reach, a.max(b) + reach);
            let d = b - a;
            let k = 1.0 / d.length_squared();
            for j in ((y - r.y - 0.5).max(0.0) as usize)..((y - l.y).ceil().max(0.0) as usize).min(h) {
                for i in ((l.x - x - 0.5).max(0.0) as usize)..((r.x - x).ceil().max(0.0) as usize).min(w) {
                    let p = place(i, j) - a;
                    let q = (p - d * (p.dot(d) * k).clamp(0.0, 1.0)).length_squared();
                    let f = &mut far[j * w + i];
                    *f = f.min(q);
                }
            }
        }
        let mut px = Vec::with_capacity(w * h);
        for j in 0..h {
            let mut cuts: Vec<_> = self.segs.iter().filter_map(|s| cross(s, place(0, j).y)).collect();
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut k, mut n) = (0, 0);
            for i in 0..w {
                while k < cuts.len() && cuts[k].0 <= place(i, j).x {
                    n += cuts[k].1;
                    k += 1;
                }
                let d = far[j * w + i].sqrt() * if n != 0 { 1.0 } else { -1.0 };
                px.push(((0.5 + d / (2.0 * reach)).clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            }
        }
        Some(Field { w: w as u32, h: h as u32, x, y, px })
    }
}
/// Anteil auf `s`, bei dem `o` es schneidet
fn crossing(s: &[Vec2; 2], o: &[Vec2; 2]) -> Option<f32> {
    let (lo, hi) = (s[0].min(s[1]), s[0].max(s[1]));
    if o[0].min(o[1]).cmpgt(hi).any() || o[0].max(o[1]).cmplt(lo).any() {
        return None;
    }
    let (d, e, c) = (s[1] - s[0], o[1] - o[0], o[0] - s[0]);
    let n = d.perp_dot(e);
    if n.abs() < 1e-9 {
        return None;
    }
    let (t, u) = (c.perp_dot(e) / n, c.perp_dot(d) / n);
    ((1e-4..=0.9999).contains(&t) && (0.0..=1.0).contains(&u)).then_some(t)
}
/// Wo ein Stück die Höhe `y` kreuzt, und in welcher Richtung
fn cross(s: &[Vec2; 2], y: f32) -> Option<(f32, i32)> {
    let [a, b] = *s;
    let up = a.y <= y && b.y > y;
    (up || b.y <= y && a.y > y).then(|| (a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x), if up { 1 } else { -1 }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn square(o: &mut Outline, a: f32, b: f32) {
        o.move_to(a, a);
        o.line_to(b, a);
        o.line_to(b, b);
        o.line_to(a, b);
    }
    #[test]
    fn field_is_half_on_the_edge() {
        let mut o = Outline::default();
        square(&mut o, 0.0, 20.0);
        let f = o.field(4.0).unwrap();
        assert_eq!((f.w, f.h, f.x, f.y), (28, 28, -4.0, 24.0));
        let at = |x: usize, y: usize| f.px[y * 28 + x];
        // Ein halber Punkt außerhalb und innerhalb der linken Kante
        assert!((at(3, 14) as f32 - 127.5 + 16.0).abs() < 1.0, "{}", at(3, 14));
        assert!((at(4, 14) as f32 - 127.5 - 16.0).abs() < 1.0, "{}", at(4, 14));
        assert_eq!((at(14, 14), at(0, 0)), (255, 0));
    }
    #[test]
    fn overlapping_parts_leave_no_seam() {
        let mut o = Outline::default();
        square(&mut o, 0.0, 20.0);
        square(&mut o, 10.0, 30.0);
        let f = o.field(4.0).unwrap();
        // Auf der Kante des zweiten Quadrats, tief im ersten
        let (x, y) = ((10.0 - f.x) as usize, (f.y - 15.0) as usize);
        assert_eq!(f.px[y * f.w as usize + x], 255);
    }
}
