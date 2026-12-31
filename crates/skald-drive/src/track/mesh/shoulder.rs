use super::{Maker, across};
use crate::track::{
    line::Line,
    road::{Kerb, Patch, Road},
};
use glam::{Vec2, Vec3};

const PARTS: usize = 9;
const RAMP: f32 = 0.3;
const SINK: f32 = 0.06;
const FALL: f32 = 0.035;
const SAME: f32 = 0.02;

fn ramp(k: &Kerb) -> f32 {
    RAMP.min((k.to - k.from) * 0.25)
}
impl Maker<'_> {
    pub(super) fn kerb_ends(&self) -> Vec<f32> {
        let r = self.r;
        let ends = r.kerbs.iter().flat_map(|k| [k.from, k.from + ramp(k), k.to - ramp(k), k.to]);
        let mut out: Vec<f32> = ends.map(|s| r.wrap(s)).filter(|s| *s > SAME && *s < r.len - SAME).collect();
        out.sort_by(f32::total_cmp);
        out.dedup_by(|b, a| *b - *a < SAME);
        out
    }
    fn covered(&self, side: usize, s: f32) -> (f32, bool) {
        let (r, near) = (self.r, SAME * 0.5);
        let on = |k: &Kerb, by: f32| r.within(s, k.from + by - near, k.to - by + near);
        let over = r.kerbs.iter().filter(|k| k.side == side && on(k, 0.0));
        over.fold((0.0, false), |(wide, deep), k| (k.desc.width.max(wide), deep || on(k, ramp(k))))
    }
    pub(super) fn verges(&mut self, rows: &[f32]) {
        let r = self.r;
        for side in 0..2 {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let mut last: Option<(Vec<Vec3>, f32)> = None;
            for s in rows {
                let (c, t) = self.at(*s);
                let (wide, deep) = self.covered(side, t);
                let sink = if deep { SINK } else { 0.0 };
                let mut row = vec![across(&c, sign * c.half)];
                row.extend((0..PARTS).map(|k| {
                    let x = (k as f32 / (PARTS - 1) as f32).powf(1.3) * c.out[side];
                    if k == 0 || wide > 0.0 && x < wide + 0.1 {
                        across(&c, sign * (c.half + x)) - Vec3::Y * (sink + FALL * x)
                    } else {
                        r.point(t, sign * (c.half + x))
                    }
                }));
                let out = c.right() * sign;
                row.push(row[PARTS] + Vec3::new(out.x * 0.7, -0.6, out.y * 0.7));
                if let Some((before, from)) = last.take() {
                    self.strip(&before, &row, side, from, *s, t);
                }
                last = Some((row, *s));
            }
        }
    }
    fn strip(&mut self, a: &[Vec3], b: &[Vec3], side: usize, from: f32, to: f32, t: f32) {
        let (r, line) = (self.r, self.line);
        let c = r.at(t);
        let mut up = Self::normal(&c);
        for k in (0..a.len() - 1).filter(|k| a[*k] != a[k + 1] || b[*k] != b[k + 1]) {
            let mid = (b[k] + b[k + 1]) * 0.5;
            let e = (Vec2::new(mid.x - c.p.x, mid.z - c.p.z).dot(c.right())).abs() - c.half;
            let on = |p: &&Patch| p.side == side && e >= p.gap && e < p.gap + p.width && r.within(t, p.from, p.to);
            let slot = r.patches.iter().find(on).map_or("verge".into(), |p| format!("surface:{}", p.surface));
            let n = (b[k] - a[k]).cross(a[k + 1] - a[k]).normalize_or(Vec3::Y);
            let n = if n.y < 0.0 { -n } else { n };
            let n = if k == 0 || k + 2 == a.len() { up } else { n };
            up = n;
            let p = self.piece(&slot);
            let q = |p: Vec3| Vec2::new(p.x, p.z);
            let v = [(a[k], from), (a[k + 1], from), (b[k + 1], to), (b[k], to)];
            let v = v.map(|(x, s)| p.corner(x, n, q(x), worn(r, line, side, s, q(x))));
            if side == 1 { p.quad(v[0], v[1], v[2], v[3]) } else { p.quad(v[3], v[2], v[1], v[0]) }
        }
    }
}
fn worn(r: &Road, line: &Line, side: usize, s: f32, p: Vec2) -> f32 {
    let s = if r.desc.closed && s >= r.len { 0.0 } else { s };
    let (c, sign) = (r.at(s), if side == 0 { -1.0 } else { 1.0 });
    let x = (p - Vec2::new(c.p.x, c.p.z)).dot(c.right()).abs() - c.half;
    let room = c.half - sign * line.read(&line.t, s);
    let wide = 1.0 - crate::smooth(1.2, 3.4, room);
    let uneven = 0.5 + 0.28 * (p.x * 0.9 + p.y * 0.37).sin() + 0.22 * (p.y * 0.61 - p.x * 0.23).sin();
    let reach = 0.25 + 0.5 * uneven + 1.9 * wide;
    (0.35 + 0.35 * uneven + 0.5 * wide) * (1.0 - x / reach).clamp(0.0, 1.0).sqrt()
}
