//! Das sichtbare Netz der Straße. Jede Reihe quer zur Straße hat gleich viele Ecken, deshalb gibt es keine Fugen. Kerbs
//! haben eigene, engere Reihen und stecken mit ihrer Kante etwas unter dem Asphalt.
use super::{
    line::Line,
    road::{Road, Station},
    walls,
};
use glam::{Vec2, Vec3};

/// Ein Stück Netz mit einem Material. `slot`: Name aus `SLOTS`, bei Streifen `surface:<Nummer>`
#[derive(Clone, Debug, Default)]
pub struct Piece {
    pub slot: String,
    pub pos: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    /// Meter: quer, längs
    pub uv: Vec<Vec2>,
    /// Anteil der zweiten Schicht: Gummi auf der Ideallinie, auf dem Bankett nackte Erde
    pub mix: Vec<f32>,
    pub index: Vec<u32>,
}
impl Piece {
    pub fn new(slot: &str) -> Self {
        Self { slot: slot.into(), ..Default::default() }
    }
    pub fn corner(&mut self, p: Vec3, n: Vec3, uv: Vec2, mix: f32) -> u32 {
        self.pos.push(p);
        self.normal.push(n);
        self.uv.push(uv);
        self.mix.push(mix);
        self.pos.len() as u32 - 1
    }
    /// Viereck, von vorn gesehen gegen den Uhrzeiger
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.index.extend([a, b, c, a, c, d]);
    }
    /// Zwei gleich lange Reihen von links nach rechts verbinden, die zweite liegt weiter vorn
    fn sew(&mut self, a: u32, b: u32, n: u32) {
        (0..n - 1).for_each(|i| self.quad(a + i, a + i + 1, b + i + 1, b + i));
    }
}

struct Maker<'a> {
    r: &'a Road,
    line: &'a Line,
    out: Vec<Piece>,
}
/// Netz aller Teile. `ground`: Gelände, auf dem Wände stehen, die neben dem eigenen Boden der Straße liegen
pub fn build(r: &Road, line: &Line, ground: &dyn Fn(f32, f32) -> f32) -> Vec<Piece> {
    let mut m = Maker { r, line, out: vec![] };
    let rows = m.rows();
    m.deck(&rows);
    m.verges(&rows);
    m.kerbs();
    m.start();
    for w in walls::walls(r, ground) {
        walls::mesh(&w, &mut m.out);
    }
    m.out.retain(|p| !p.index.is_empty());
    m.out
}
impl Maker<'_> {
    fn piece(&mut self, slot: &str) -> &mut Piece {
        let i = self.out.iter().position(|p| p.slot == slot).unwrap_or_else(|| {
            self.out.push(Piece::new(slot));
            self.out.len() - 1
        });
        &mut self.out[i]
    }
    /// Stellen der Reihen: in Kurven und an Kuppen dichter
    fn rows(&self) -> Vec<f32> {
        let (r, n) = (self.r, self.r.list.len());
        let mut out = vec![0.0];
        let mut i = 0;
        while i < n {
            let c = &r.list[i];
            let next = r.list[(i + 4) % n];
            let bend = (next.slope - c.slope).abs();
            i += if c.k.abs() > 1.0 / 60.0 || bend > 0.02 {
                1
            } else if c.k.abs() > 1.0 / 300.0 {
                2
            } else {
                4
            };
            let s = i as f32 * r.step;
            if s < r.len - r.step * 0.5 {
                out.push(s);
            }
        }
        out.push(r.len);
        out
    }
    fn at(&self, s: f32) -> (Station, f32) {
        // Die letzte Reihe eines Rundkurses ist die erste
        let s = if self.r.desc.closed && s >= self.r.len { 0.0 } else { s };
        (self.r.at(s), s)
    }
    fn normal(c: &Station) -> Vec3 {
        let g = c.t * c.slope - c.right() * c.bank;
        Vec3::new(-g.x, 1.0, -g.y).normalize()
    }
    fn deck(&mut self, rows: &[f32]) {
        let r = self.r;
        let lines = &r.desc.lines;
        let wide = r.list.iter().map(|s| s.half).fold(0.0, f32::max);
        let inner = ((wide * 2.0 / 0.8).ceil() as usize).max(4);
        let (mut last, mut last_line) = (None, [None; 2]);
        for s in rows {
            let (c, t) = self.at(*s);
            let n = Self::normal(&c);
            let best = self.line.read(&self.line.t, t);
            // In Kurven und beim Bremsen davor bleibt mehr Gummi liegen
            let ahead = (0..6).map(|k| r.at(r.wrap(t + k as f32 * 14.0)).k.abs()).fold(0.0, f32::max);
            let much = lines.rubber * (0.45 + 0.55 * crate::smooth(0.002, 0.012, ahead));
            let mix = |x: f32| {
                let d = x - best;
                much * (0.75 * (-d * d / 2.2).exp() + 0.25 * (-d * d / 9.0).exp())
            };
            let edge =
                if lines.edge > 0.0 { vec![c.half, c.half - 0.1, c.half - 0.1 - lines.edge] } else { vec![c.half] };
            let end = *edge.last().unwrap_or(&c.half);
            let mut xs: Vec<f32> = edge.iter().map(|e| -e).collect();
            xs.extend((1..inner).map(|k| end * (2.0 * k as f32 / inner as f32 - 1.0)));
            xs.extend(edge.iter().rev());
            let at = |x: f32| {
                let p = Vec2::new(c.p.x, c.p.z) + c.right() * x;
                Vec3::new(p.x, c.p.y - x * c.bank, p.y)
            };
            let road = self.piece("road");
            let first = road.pos.len() as u32;
            xs.iter().for_each(|x| _ = road.corner(at(*x), n, Vec2::new(*x, *s), mix(*x)));
            if let Some(before) = last.replace(first) {
                let count = xs.len() as u32;
                // Unter den weißen Linien liegt kein Asphalt
                let skip = if lines.edge > 0.0 { vec![1, count - 3] } else { vec![] };
                for i in (0..count - 1).filter(|i| !skip.contains(i)) {
                    road.quad(before + i, before + i + 1, first + i + 1, first + i);
                }
            }
            if lines.edge > 0.0 {
                for (side, pair) in [[xs[1], xs[2]], [xs[xs.len() - 3], xs[xs.len() - 2]]].into_iter().enumerate() {
                    let p = self.piece("line");
                    let a = p.corner(at(pair[0]), n, Vec2::new(pair[0], *s), mix(pair[0]) * 0.5);
                    p.corner(at(pair[1]), n, Vec2::new(pair[1], *s), mix(pair[1]) * 0.5);
                    if let Some(b) = last_line[side].replace(a) {
                        p.sew(b, a, 2);
                    }
                }
            }
        }
    }
    /// Boden neben der Straße bis unter das Gelände. Wo Räder über den Rand geraten, wächst nichts mehr
    fn verges(&mut self, rows: &[f32]) {
        const PARTS: usize = 9;
        let r = self.r;
        for side in 0..2 {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let mut last: Option<(Vec<Vec3>, f32)> = None;
            for s in rows {
                let (c, t) = self.at(*s);
                let mut row: Vec<Vec3> = (0..PARTS)
                    .map(|k| {
                        let x = (k as f32 / (PARTS - 1) as f32).powf(1.3) * c.out[side];
                        let mut p = r.point(t, sign * (c.half + x));
                        // Unter Kerbs tiefer, sonst flimmern beide ineinander
                        if c.kerb[side] > 0 && x < r.kerbs[c.kerb[side] as usize - 1].desc.width + 0.1 {
                            p.y = c.p.y - sign * (c.half + x) * c.bank - 0.06 - 0.035 * x;
                        }
                        p
                    })
                    .collect();
                row[0].y -= 0.004;
                // Schürze: verschwindet im Gelände
                let out = c.right() * sign;
                row.push(row[PARTS - 1] + Vec3::new(out.x * 0.7, -0.6, out.y * 0.7));
                if let Some((before, from)) = last.take() {
                    self.strip(&before, &row, side, from, *s, t);
                }
                last = Some((row, *s));
            }
        }
    }
    fn strip(&mut self, a: &[Vec3], b: &[Vec3], side: usize, from: f32, to: f32, t: f32) {
        let (r, line) = (self.r, self.line);
        let half = r.at(t).half;
        let mut up = Vec3::Y;
        for k in 0..a.len() - 1 {
            let mid = (b[k] + b[k + 1]) * 0.5;
            let c = r.at(t);
            let e = (Vec2::new(mid.x - c.p.x, mid.z - c.p.z).dot(c.right())).abs() - half;
            let on = |p: &&super::road::Patch| {
                p.side == side && e >= p.gap && e < p.gap + p.width && r.within(t, p.from, p.to)
            };
            let slot = r.patches.iter().find(on).map_or("verge".into(), |p| format!("surface:{}", p.surface));
            let n = (b[k] - a[k]).cross(a[k + 1] - a[k]).normalize_or(Vec3::Y);
            let n = if n.y < 0.0 { -n } else { n };
            // Wo die Schürze aus dem Gelände schaut, soll sie nicht als dunkler Spalt auffallen
            let n = if k + 2 == a.len() { up } else { n };
            up = n;
            let p = self.piece(&slot);
            let q = |p: Vec3| Vec2::new(p.x, p.z);
            let v = [(a[k], from), (a[k + 1], from), (b[k + 1], to), (b[k], to)];
            let v = v.map(|(x, s)| p.corner(x, n, q(x), worn(r, line, side, s, q(x))));
            if side == 1 { p.quad(v[0], v[1], v[2], v[3]) } else { p.quad(v[3], v[2], v[1], v[0]) }
        }
    }
    fn kerbs(&mut self) {
        let r = self.r;
        for k in &r.kerbs {
            let sign = if k.side == 0 { -1.0 } else { 1.0 };
            let l = k.to - k.from;
            let fine = if k.desc.kind == super::desc::KerbKind::Ridges { 0.125 } else { 0.5 };
            let n = (l / fine).ceil() as usize;
            let xs: &[f32] = match k.desc.kind {
                super::desc::KerbKind::Sausage => &[-0.03, 0.0, 0.3, 0.45, 0.55, 0.65, 0.73, 0.8, 0.88, 0.96, 1.0],
                _ => &[-0.03, 0.0, 0.12, 0.25, 0.6, 1.0],
            };
            let row = |i: usize| -> Vec<Vec3> {
                let s = k.from + l * i as f32 / n as f32;
                let (c, s) = (r.at(r.wrap(s)), r.wrap(s));
                let mut v: Vec<Vec3> = xs
                    .iter()
                    .map(|x| r.point_on(&c, s, sign * (c.half + x.max(0.0) * k.desc.width + 1e-3), k))
                    .collect();
                let q = c.right() * sign;
                v[0] -= Vec3::new(q.x * 0.05, 0.02, q.y * 0.05);
                let last = v[v.len() - 1];
                v.push(last + Vec3::new(q.x * 0.04, -0.14, q.y * 0.04));
                v
            };
            let mut before = row(0);
            for i in 1..=n {
                let now = row(i);
                let s = k.from + l * (i as f32 - 0.5) / n as f32;
                let slot = if (s / k.desc.step.max(0.1)).rem_euclid(2.0) < 1.0 { "kerb_a" } else { "kerb_b" };
                let p = self.piece(slot);
                for j in 0..now.len() - 1 {
                    let (a, b, c, d) = (before[j], before[j + 1], now[j + 1], now[j]);
                    let n = (d - a).cross(b - a).normalize_or(Vec3::Y) * -sign;
                    let n = if n.y < -0.1 { -n } else { n };
                    let w = [a, b, c, d].map(|x| p.corner(x, n, Vec2::new(x.x, x.z), 0.0));
                    if sign > 0.0 { p.quad(w[0], w[1], w[2], w[3]) } else { p.quad(w[3], w[2], w[1], w[0]) }
                }
                before = now;
            }
        }
    }
    /// Start und Ziel im Schachbrett und die Plätze der Aufstellung
    fn start(&mut self) {
        let r = self.r;
        let mut flat = |s: f32, t: f32, l: f32, w: f32| {
            let up = Vec3::Y * 0.006;
            let q = [(s, t), (s, t + w), (s + l, t + w), (s + l, t)].map(|(s, t)| r.point(r.wrap(s), t) + up);
            let n = Self::normal(&r.at(r.wrap(s)));
            let p = self.piece("line");
            let v = q.map(|x| p.corner(x, n, Vec2::new(x.x, x.z), 0.0));
            p.quad(v[0], v[1], v[2], v[3]);
        };
        let two = !r.desc.closed && r.desc.finish > 0.0;
        for at in [Some(r.start), two.then(|| r.start + r.goal())].into_iter().flatten() {
            let (size, wide) = (0.5, r.at(at).half - 0.35);
            let n = (wide * 2.0 / size) as usize;
            for i in 0..n {
                for j in (0..2).filter(|j| (i + j) % 2 == 0) {
                    flat(at + j as f32 * size - size, -wide + i as f32 * size, size, size);
                }
            }
        }
        for k in 0..r.desc.grid.slots {
            let (s, t) = r.slot(k);
            // Klammer vor dem Platz
            flat(s, t - 1.25, 0.12, 2.5);
            flat(s - 0.9, t - 1.25, 0.9, 0.12);
            flat(s - 0.9, t + 1.13, 0.9, 0.12);
        }
    }
}
/// Anteil nackter Erde neben dem Asphalt: ein schmaler, unruhiger Saum, breiter dort, wo die Ideallinie den Rand streift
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
