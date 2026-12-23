//! Leitplanken, Betonwände, Reifenstapel und Zäune neben der Straße: ihr Verlauf, ihr Netz und ihre Festkörper.
use super::{
    desc::{Side, WallKind},
    mesh::Piece,
    road::Road,
};
use glam::{Quat, Vec2, Vec3};

#[derive(Clone, Debug)]
pub struct Wall {
    pub kind: WallKind,
    pub height: f32,
    /// Fuß der Wand alle zwei Meter und die Richtung zur Straße
    pub line: Vec<(Vec3, Vec3)>,
}
/// Gerades Stück als Quader
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub pos: Vec3,
    pub rot: Quat,
    pub half: Vec3,
}

pub fn walls(r: &Road, ground: &dyn Fn(f32, f32) -> f32) -> Vec<Wall> {
    let mut out = vec![];
    for w in &r.desc.wall {
        let (from, to, side) =
            if r.desc.reverse { (r.len - w.to, r.len - w.from, w.side.swap()) } else { (w.from, w.to, w.side) };
        // Rückwärts wäre es ein Balken quer durch die Mitte
        if to <= from {
            continue;
        }
        // Einmal herum ist genug
        let to = to.min(from + r.len);
        let height = w.height.unwrap_or(match w.kind {
            WallKind::Rail => 0.76,
            WallKind::Concrete => 1.0,
            WallKind::Tyres => 1.1,
            WallKind::Fence => 3.2,
        });
        for i in (0..2).filter(|i| Side::has(side, *i)) {
            let sign = if i == 0 { -1.0 } else { 1.0 };
            let n = ((to - from) / 2.0).ceil().max(1.0) as usize;
            let line = (0..=n).map(|k| {
                let s = r.wrap(from + (to - from) * k as f32 / n as f32);
                let c = r.at(s);
                let t = sign * (c.half + w.gap);
                let mut p = r.point(s, t);
                if w.gap > c.out[i] {
                    p.y = r.carve(p.x, p.z, ground(p.x, p.z));
                }
                let q = c.right() * -sign;
                (p, Vec3::new(q.x, 0.0, q.y))
            });
            out.push(Wall { kind: w.kind, height, line: line.collect() });
        }
    }
    out
}
impl Wall {
    fn thick(&self) -> f32 {
        match self.kind {
            WallKind::Rail | WallKind::Fence => 0.3,
            WallKind::Concrete => 0.4,
            WallKind::Tyres => 0.7,
        }
    }
    /// Vorn an der Wand liegt die Fläche der Quader, nach hinten sind sie dicker als das Netz
    pub fn blocks(&self) -> Vec<Block> {
        let deep = self.thick().max(0.5);
        self.line
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0].0, w[1].0);
                let to = b - a;
                let l = to.length().max(1e-3);
                let along = to / l;
                let face = (w[0].1 + w[1].1).normalize_or(Vec3::X);
                let up = face.cross(along).normalize_or(Vec3::Y);
                let up = if up.y < 0.0 { -up } else { up };
                let side = up.cross(along);
                let rot = Quat::from_mat3(&glam::Mat3::from_cols(side, up, along)).normalize();
                let h = self.height.max(1.0) + 0.4;
                Block {
                    pos: (a + b) * 0.5 + up * (h * 0.5 - 0.4) - face * deep * 0.5,
                    rot,
                    half: Vec3::new(deep * 0.5, h * 0.5, l * 0.5 + 0.02),
                }
            })
            .collect()
    }
}
/// Querschnitt entlang der Wand ziehen. Punkte: (vor der Wand, Höhe)
fn pull(p: &mut Piece, w: &Wall, shape: &[(f32, f32)]) {
    let mut run = 0.0;
    for pair in w.line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let l = a.0.distance(b.0);
        for s in shape.windows(2) {
            let at = |e: (Vec3, Vec3), q: (f32, f32)| e.0 + e.1 * q.0 + Vec3::Y * q.1;
            let v = [at(a, s[0]), at(b, s[0]), at(b, s[1]), at(a, s[1])];
            let mut n = (v[1] - v[0]).cross(v[3] - v[0]).normalize_or(Vec3::Y);
            // Nach außen zeigt, was vom Inneren des Querschnitts wegzeigt
            let mid = shape.iter().fold((0.0, 0.0), |m, q| (m.0 + q.0, m.1 + q.1));
            let c = (mid.0 / shape.len() as f32, mid.1 / shape.len() as f32);
            let turn = n.dot((v[0] + v[3]) * 0.5 - at(a, c)) < 0.0;
            if turn {
                n = -n;
            }
            let uv = [(run, s[0].1), (run + l, s[0].1), (run + l, s[1].1), (run, s[1].1)];
            let i: [u32; 4] = std::array::from_fn(|k| p.corner(v[k], n, Vec2::new(uv[k].0, uv[k].1), 0.0));
            if turn { p.quad(i[3], i[2], i[1], i[0]) } else { p.quad(i[0], i[1], i[2], i[3]) }
        }
        run += l;
    }
}
fn post(p: &mut Piece, at: (Vec3, Vec3), half: Vec2, height: f32, back: f32) {
    let (f, r) = (at.1, at.1.cross(Vec3::Y));
    let mid = at.0 - f * back;
    let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| r * (x * half.x) + f * (y * half.y));
    for i in 0..4 {
        let (a, b) = (ring[i], ring[(i + 1) % 4]);
        let n = (a + b).normalize_or(f);
        let v =
            [mid + a - Vec3::Y * 0.3, mid + b - Vec3::Y * 0.3, mid + b + Vec3::Y * height, mid + a + Vec3::Y * height];
        let turn = (v[1] - v[0]).cross(v[3] - v[0]).dot(n) < 0.0;
        let q = v.map(|x| p.corner(x, n, Vec2::new(x.x + x.z, x.y), 0.0));
        if turn { p.quad(q[3], q[2], q[1], q[0]) } else { p.quad(q[0], q[1], q[2], q[3]) }
    }
    let top = ring.map(|c| p.corner(mid + c + Vec3::Y * height, Vec3::Y, Vec2::new(c.x, c.z), 0.0));
    p.quad(top[3], top[2], top[1], top[0]);
    p.quad(top[0], top[1], top[2], top[3]);
}
pub fn mesh(w: &Wall, out: &mut Vec<Piece>) {
    let slot = match w.kind {
        WallKind::Rail => "rail",
        WallKind::Concrete => "concrete",
        WallKind::Tyres => "tyres",
        WallKind::Fence => "fence",
    };
    let mut p = Piece::new(slot);
    let h = w.height;
    match w.kind {
        WallKind::Rail => {
            // Doppelwelle nach vorn, dahinter Pfosten
            let wave = [(0.0, -0.31), (0.03, -0.29), (0.085, -0.25), (0.085, -0.21), (0.02, -0.16), (0.02, -0.14)];
            let mut shape: Vec<(f32, f32)> = wave.iter().map(|q| (q.0, h + q.1)).collect();
            shape.extend(wave.iter().rev().map(|q| (q.0, h - 0.3 - q.1 + 0.0)));
            let back: Vec<(f32, f32)> = shape.iter().rev().map(|q| (q.0 - 0.012, q.1)).collect();
            shape.extend(back);
            shape.push(shape[0]);
            pull(&mut p, w, &shape);
            w.line.iter().step_by(2).for_each(|at| post(&mut p, *at, Vec2::new(0.03, 0.05), h - 0.02, 0.07));
        }
        WallKind::Concrete => concrete(&mut p, w),
        WallKind::Tyres => {
            let mut painted = Piece::new("tyres_b");
            tyres(&mut p, &mut painted, w);
            merge(painted, out);
        }
        WallKind::Fence => {
            w.line.iter().step_by(2).for_each(|at| post(&mut p, *at, Vec2::new(0.035, 0.035), h, 0.0));
            for k in 0..(h / 0.5) as usize {
                let y = 0.1 + k as f32 * 0.5;
                pull(&mut p, w, &[(0.008, y), (0.008, y + 0.016), (-0.008, y + 0.016), (-0.008, y), (0.008, y)]);
            }
        }
    }
    merge(p, out);
}
fn merge(p: Piece, out: &mut Vec<Piece>) {
    match out.iter_mut().find(|o| o.slot == p.slot) {
        Some(o) => {
            let base = o.pos.len() as u32;
            o.pos.extend(p.pos);
            o.normal.extend(p.normal);
            o.uv.extend(p.uv);
            o.mix.extend(p.mix);
            o.index.extend(p.index.iter().map(|i| i + base));
        }
        None => out.push(p),
    }
}
/// Fertigteile von vier Metern mit gebrochenen Kanten und einer Fuge dazwischen; keins steht genau wie das nächste
fn concrete(p: &mut Piece, w: &Wall) {
    let h = w.height;
    let side = [(0.12, -0.3), (0.12, 0.08), (0.0, 0.3), (-0.045, h - 0.03), (-0.07, h)];
    let mut shape = side.to_vec();
    shape.extend(side.iter().rev().map(|q| (-0.25 - q.0, q.1)));
    let last = w.line.len() - 1;
    for k in 0..last.div_ceil(2) {
        let part = &w.line[k * 2..=(k * 2 + 2).min(last)];
        let wild = |n: usize| (((k * 7 + n * 13) * 40503) >> 5) as u8 as f32 / 255.0 - 0.5;
        let mut line = part.to_vec();
        let end = line.len() - 1;
        let to = (line[end].0 - line[0].0).normalize_or(Vec3::Z);
        line[0].0 += to * 0.012;
        line[end].0 -= to * 0.012;
        for (i, q) in line.iter_mut().enumerate() {
            q.0 += q.1 * (wild(0) + wild(1) * i as f32 * 0.5) * 0.025 + Vec3::Y * wild(2) * 0.02;
        }
        let one = Wall { kind: w.kind, height: h, line };
        pull(p, &one, &shape);
        for (at, n) in [(one.line[0], -to), (one.line[end], to)] {
            let mid = p.corner(at.0 - at.1 * 0.125 + Vec3::Y * h * 0.5, n, Vec2::new(0.0, h * 0.5), 0.0);
            let rim: Vec<u32> = shape
                .iter()
                .map(|q| p.corner(at.0 + at.1 * q.0 + Vec3::Y * q.1, n, Vec2::new(q.0, q.1), 0.0))
                .collect();
            let flip = at.1.cross(Vec3::Y).dot(n) < 0.0;
            for e in rim.windows(2) {
                p.index.extend(if flip { [mid, e[1], e[0]] } else { [mid, e[0], e[1]] });
            }
        }
    }
}
/// Stapel aus Reifen, dicht an dicht. Je vier Stapel sind abwechselnd schwarz und gestrichen (`tyres_b`)
fn tyres(black: &mut Piece, painted: &mut Piece, w: &Wall) {
    const R: f32 = 0.31;
    let mut run = 0.0;
    let mut next = R;
    let mut count = 0usize;
    for pair in w.line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let l = a.0.distance(b.0);
        while next <= run + l {
            let mid = a.0.lerp(b.0, (next - run) / l) - a.1 * R;
            let p = if (count / 4).is_multiple_of(2) { &mut *black } else { &mut *painted };
            for k in 0..(w.height / 0.21) as usize {
                // Von Hand gestapelt
                let a = (count * 5 + k * 3) as f32 * 2.4;
                let off = Vec3::new(a.cos(), 0.0, a.sin()) * 0.012;
                ring(p, mid + off + Vec3::Y * (0.105 + k as f32 * 0.21), R, 0.1);
            }
            count += 1;
            next += R * 2.02;
        }
        run += l;
    }
}
fn ring(p: &mut Piece, mid: Vec3, r: f32, half: f32) {
    const N: usize = 12;
    let shape =
        [(0.55, 0.6), (0.72, 1.0), (0.93, 0.85), (1.0, 0.4), (1.0, -0.4), (0.93, -0.85), (0.72, -1.0), (0.55, -0.6)];
    let mut first = 0;
    for i in 0..=N {
        let a = i as f32 / N as f32 * std::f32::consts::TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        for (k, q) in shape.iter().enumerate() {
            let n = (d * (q.0 - 0.75) * 2.0 + Vec3::Y * q.1).normalize_or(d);
            let v = p.corner(mid + d * (q.0 * r) + Vec3::Y * (q.1 * half), n, Vec2::new(a * r, q.1 * half), 0.0);
            if i == 0 && k == 0 {
                first = v;
            }
        }
    }
    let m = shape.len() as u32;
    for i in 0..N as u32 {
        for k in 0..m - 1 {
            let a = first + i * m + k;
            p.quad(a, a + m, a + m + 1, a + 1);
        }
    }
}
