//! Wo sich Straßen treffen: kreuzen oder eine an der anderen endet. Was nah beieinanderliegt, ist eine Kreuzung.
use super::net::Lay;
use glam::{Vec2, Vec3, Vec3Swizzles};

/// Höher liegt nur eine Brücke über der anderen Straße, m
const LEVEL: f32 = 3.0;
/// Punkte, die zusammen einen Kasten bekommen, damit nicht jeder mit jedem verglichen wird
const PART: usize = 24;

/// Ein Treffpunkt: Ort und die Straßen dort mit den Metern von ihrem Anfang
#[derive(Clone, Debug)]
pub(super) struct Meet {
    pub pos: Vec3,
    pub roads: Vec<(usize, f32)>,
    /// So weit reicht die Fläche der Kreuzung
    pub radius: f32,
}
struct Box2(Vec2, Vec2);
impl Box2 {
    fn of(p: &[Vec3]) -> Self {
        p.iter().fold(Self(Vec2::MAX, Vec2::MIN), |b, p| Self(b.0.min(p.xz()), b.1.max(p.xz())))
    }
    fn near(&self, o: &Self, by: f32) -> bool {
        self.0.cmple(o.1 + by).all() && o.0.cmple(self.1 + by).all()
    }
}
/// Teile einer Straße, die sich um einen Punkt überlappen, damit keine Strecke dazwischen fehlt
fn parts(n: usize) -> impl Iterator<Item = std::ops::Range<usize>> {
    (0..n.saturating_sub(1)).step_by(PART).map(move |a| a..(a + PART + 1).min(n))
}
fn cross(a: [Vec3; 2], b: [Vec3; 2]) -> Option<(f32, f32)> {
    let (p, r) = (a[0].xz(), a[1].xz() - a[0].xz());
    let (q, s) = (b[0].xz(), b[1].xz() - b[0].xz());
    let d = r.perp_dot(s);
    if d.abs() < 1e-6 {
        return None;
    }
    let (t, u) = ((q - p).perp_dot(s) / d, (q - p).perp_dot(r) / d);
    let on = 0.0..1.0;
    (on.contains(&t) && on.contains(&u)).then_some((t, u))
}
/// So viel Platz braucht eine Kreuzung um ihre Mitte: Je spitzer der Winkel, desto mehr
fn reach(a: &Lay, b: &Lay, angle: f32) -> f32 {
    let half = a.width.max(b.width) * 0.5;
    (half / angle.sin().abs().max(0.4) + 4.0).min(40.0)
}
fn angle(a: Vec3, b: Vec3) -> f32 {
    a.xz().perp_dot(b.xz()).atan2(a.xz().dot(b.xz()))
}
pub(super) fn meets(all: &[Lay]) -> Vec<Meet> {
    let mut out: Vec<Meet> = vec![];
    let boxes: Vec<Vec<(std::ops::Range<usize>, Box2)>> =
        all.iter().map(|l| parts(l.points.len()).map(|r| (r.clone(), Box2::of(&l.points[r]))).collect()).collect();
    let along: Vec<Vec<f32>> = all
        .iter()
        .map(|l| {
            let mut s = 0.0;
            let mut out = vec![0.0];
            out.extend(l.points.windows(2).map(|w| {
                s += w[0].distance(w[1]);
                s
            }));
            out
        })
        .collect();
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            for (ra, ba) in &boxes[i] {
                for (rb, _) in boxes[j].iter().filter(|(_, bb)| ba.near(bb, 1.0)) {
                    for a in ra.start..ra.end - 1 {
                        for b in rb.start..rb.end - 1 {
                            let (pa, pb) = (&all[i].points, &all[j].points);
                            let Some((t, u)) = cross([pa[a], pa[a + 1]], [pb[b], pb[b + 1]]) else { continue };
                            let (p, q) = (pa[a].lerp(pa[a + 1], t), pb[b].lerp(pb[b + 1], u));
                            if (p.y - q.y).abs() > LEVEL {
                                continue;
                            }
                            let sa = along[i][a] + t * (along[i][a + 1] - along[i][a]);
                            let sb = along[j][b] + u * (along[j][b + 1] - along[j][b]);
                            let radius = reach(&all[i], &all[j], angle(pa[a + 1] - pa[a], pb[b + 1] - pb[b]));
                            out.push(Meet { pos: (p + q) * 0.5, roads: vec![(i, sa), (j, sb)], radius });
                        }
                    }
                }
            }
        }
    }
    ends(all, &boxes, &along, &mut out);
    merge(out)
}
/// Eine Straße endet an einer anderen, oder zwei Enden stoßen aneinander
fn ends(all: &[Lay], boxes: &[Vec<(std::ops::Range<usize>, Box2)>], along: &[Vec<f32>], out: &mut Vec<Meet>) {
    for (i, l) in all.iter().enumerate().filter(|(_, l)| !l.closed) {
        let n = l.points.len();
        for (p, dir, s) in [
            (l.points[0], l.points[1] - l.points[0], 0.0),
            (l.points[n - 1], l.points[n - 1] - l.points[n - 2], along[i][n - 1]),
        ] {
            for (j, o) in all.iter().enumerate().filter(|(j, _)| *j != i) {
                let far = o.width * 0.5 + 4.0;
                let me = Box2(p.xz(), p.xz());
                let mut best: Option<(f32, Vec3, f32, Vec3)> = None;
                for (r, _) in boxes[j].iter().filter(|(_, b)| b.near(&me, far)) {
                    for b in r.start..r.end - 1 {
                        let (a, d) = (o.points[b], o.points[b + 1] - o.points[b]);
                        let k = ((p - a).xz().dot(d.xz()) / d.xz().length_squared().max(1e-6)).clamp(0.0, 1.0);
                        let q = a + d * k;
                        let away = q.xz().distance(p.xz());
                        if away < best.map_or(far, |b| b.0) && (q.y - p.y).abs() < LEVEL {
                            best = Some((away, q, along[j][b] + k * d.length(), d));
                        }
                    }
                }
                if let Some((_, q, t, d)) = best {
                    out.push(Meet { pos: q, roads: vec![(i, s), (j, t)], radius: reach(l, o, angle(dir, d)) });
                }
            }
        }
    }
}
/// Treffpunkte, deren Flächen sich berühren, sind eine Kreuzung
fn merge(mut all: Vec<Meet>) -> Vec<Meet> {
    loop {
        let pair = (0..all.len()).find_map(|i| {
            let near = |j: &usize| {
                let (a, b) = (&all[i], &all[*j]);
                let level = (a.pos.y - b.pos.y).abs() < LEVEL * 2.0;
                level && a.pos.xz().distance(b.pos.xz()) < a.radius + b.radius + 5.0
            };
            (i + 1..all.len()).find(near).map(|j| (i, j))
        });
        let Some((i, j)) = pair else { return all };
        let b = all.swap_remove(j);
        let a = &mut all[i];
        let same = a.pos.xz().distance(b.pos.xz());
        a.radius = if same < 1.0 { a.radius.max(b.radius) } else { (a.radius.max(b.radius) + same * 0.5).min(60.0) };
        a.pos = (a.pos + b.pos) * 0.5;
        for (r, s) in b.roads {
            if !a.roads.iter().any(|(q, t)| *q == r && (s - t).abs() < 1.0) {
                a.roads.push((r, s));
            }
        }
    }
}
