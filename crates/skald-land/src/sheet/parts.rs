//! Die einzelnen Körper: was wo welchen Querschnitt hat.
use super::{
    PIECE, PLAIN, Sheet, pieces,
    stones::Wall,
    sweep::{Cut, cap, cut, strokes, sweep},
};
use crate::{
    desc::SplineKind,
    land::{Land, Use, lean},
    line::Line,
    noise::smooth,
};
use glam::{Vec2, Vec3};

/// Stelle des Querschnitts neben der Mitte: `y` zählt ab der Fläche, auch wenn sie sich neigt
pub(super) fn beside(l: &Line, s: f32, c: Cut) -> Vec3 {
    let p = l.way.at(s);
    let half = p.width * 0.5;
    let right = Vec3::new(-p.dir.z, 0.0, p.dir.x).normalize_or(Vec3::X);
    // Vor dem Anfang und nach dem Ende geradeaus weiter
    let over = if l.way.closed() { 0.0 } else { s - l.way.wrap(s) };
    p.pos + p.dir * over + right * c.x + Vec3::Y * (c.y + lean(&p, l.desc.crown(), c.x.clamp(-half, half)))
}
/// Die Fahrbahn
pub fn surface(l: &Line, out: &mut Vec<Sheet>) {
    let d = &l.desc;
    if d.surface.is_empty() || l.widest <= 0.0 {
        return;
    }
    // Gerade viele Streifen, damit die Mitte eine Ecke hat
    let n = ((l.widest / 2.4).ceil() as usize * 2).clamp(2, 12);
    let section = |s: f32| {
        let half = l.way.at(s).width * 0.5;
        // Die Textur läuft über die Kante weiter, sonst zöge sich ihr Rand dort zu Streifen
        let over = 0.15 / (half * 2.0).max(0.1);
        let mut v = vec![cut(-half - 0.12, -0.09, -over)];
        v.extend((0..=n).map(|k| k as f32 / n as f32).map(|u| cut(half * (u * 2.0 - 1.0), 0.0, u)));
        v.push(cut(half + 0.12, -0.09, 1.0 + over));
        vec![v]
    };
    let wet = |a: f32, b: f32| l.bridges.iter().any(|w| a < w[1] + BANK && b > w[0] - BANK);
    let ends: Vec<f32> = l.bridges.iter().flat_map(|b| [b[0] - BANK, b[1] + BANK]).collect();
    for (k, [a, b]) in pieces(0.0, l.way.length(), &ends).into_iter().enumerate() {
        let mut o = Sheet { name: format!("{}_road_{k}", l.name), material: d.surface.clone(), ..Default::default() };
        // Auf Brücken trägt das Band selbst, sonst der Boden darunter
        o.solid = wet(a + 0.01, b - 0.01);
        sweep(&mut o, [a, b], d.tile, section, |s, c| beside(l, s, c));
        out.push(o);
    }
}
/// So weit reicht eine Brücke auf festen Boden
const BANK: f32 = 2.5;

/// Randsteine in engen Kurven
pub fn kerbs(l: &Line, out: &mut Vec<Sheet>) {
    let Some(k) = &l.desc.kerb else { return };
    let points: Vec<_> = l.way.points().collect();
    let tight = 1.0 / k.radius.max(1.0);
    for side in [1.0f32, -1.0] {
        let here = |i: usize| {
            let c = points[i].curve * side;
            (k.inside && c > tight) || (k.outside && -c > tight)
        };
        let mut i = 0;
        let mut nr = 0;
        while i < points.len() {
            if !here(i) {
                i += 1;
                continue;
            }
            let from = i;
            while i < points.len() && here(i) {
                i += 1;
            }
            let [a, b] = [from, i - 1].map(|i| i as f32 * l.way.step());
            // Die Steine beginnen vor der Kurve und hören nach ihr auf
            let (a, b) = ((a - 3.0).max(0.0), (b + 3.0).min(l.way.length()));
            if b - a < 9.0 {
                continue;
            }
            let section = |s: f32| {
                let high = k.height * smooth(0.0, 2.0, (s - a).min(b - s)) + 0.004;
                let half = l.way.at(s).width * 0.5;
                let mut v = vec![
                    cut(half - 0.03, -0.01, 0.0),
                    cut(half + k.width * 0.15, high * 0.7, 0.15),
                    cut(half + k.width * 0.8, high, 0.8),
                    cut(half + k.width, -0.12, 1.0),
                ];
                if side < 0.0 {
                    v.iter_mut().for_each(|c| c.x = -c.x);
                    v.reverse();
                }
                vec![v]
            };
            for [a, b] in pieces(a, b, &[]) {
                let word = if side > 0.0 { "right" } else { "left" };
                let name = format!("{}_kerb_{word}_{nr}", l.name);
                nr += 1;
                let mut o = Sheet { name, material: k.material.clone(), ..Default::default() };
                sweep(&mut o, [a, b], 2.0, section, |s, c| beside(l, s, c));
                out.push(o);
            }
        }
    }
}
/// Mauern, Leitplanken, Seile
pub fn profile(l: &Line, out: &mut Vec<Sheet>) {
    let d = &l.desc;
    let own: Vec<[f32; 2]> = match l.kind {
        _ if !d.profile.is_empty() => d.profile.clone(),
        _ if d.material.is_empty() => return,
        SplineKind::Wall => {
            let half = if l.widest > 0.0 { l.widest * 0.5 } else { 0.25 };
            vec![[-half, -0.6], [-half * 0.9, 1.1], [half * 0.9, 1.1], [half, -0.6]]
        }
        SplineKind::Cable => {
            let r = if l.widest > 0.0 { l.widest * 0.5 } else { 0.02 };
            (0..=6).map(|k| Vec2::from_angle(-1.047 * k as f32) * r).map(|p| p.into()).collect()
        }
        _ => return,
    };
    let section = strokes(&own, d.tile);
    let ends = !l.way.closed() && l.kind == SplineKind::Wall;
    let all = pieces(0.0, l.way.length(), &[]);
    let last = all.len() - 1;
    let stones = (l.kind == SplineKind::Wall && d.stones > 0.0 && own.len() > 2).then(|| Wall::new(l, &own));
    for (k, [a, b]) in all.into_iter().enumerate() {
        let mut o = Sheet { name: format!("{}_body_{k}", l.name), material: d.material.clone(), ..Default::default() };
        o.solid = l.kind != SplineKind::Cable;
        let place = |s, c| beside(l, s, c);
        sweep(&mut o, [a, b], d.tile, |_| section.clone(), place);
        if ends && k == 0 {
            cap(&mut o, a, &section, false, place);
        }
        if ends && k == last {
            cap(&mut o, b, &section, true, place);
        }
        if let Some(w) = &stones {
            o.hidden = true;
            let (name, material) = (format!("{}_stones_{k}", l.name), d.material.clone());
            let mut seen = Sheet { name, material, ..Default::default() };
            w.lay(&mut seen, [a, b], [ends && k == 0, ends && k == last]);
            out.push(seen);
        }
        out.push(o);
    }
}

/// Länger trägt eine Brücke nicht ohne Pfeiler
const SPAN: f32 = 16.0;

impl Land {
    /// Der Körper einer Brücke: Platte mit Brüstung, zu den Ufern hin dicker, bei langen mit Pfeilern
    pub(super) fn bridge(&self, l: &Line, nr: usize, b: [f32; 2]) -> Sheet {
        let d = &l.desc;
        let [a, b] = [(b[0] - BANK).max(0.0), (b[1] + BANK).min(l.way.length())];
        let road = l.widest > 4.0;
        let (high, wide) = if road { (0.42, 0.38) } else { (0.16, 0.14) };
        let arches = ((b - a) / SPAN).ceil().max(1.0);
        let deep = |s: f32| {
            let t = ((s - a) / (b - a) * arches).fract() * 2.0 - 1.0;
            let k = if s <= a || s >= b { 1.0 } else { t * t };
            (if road { 0.4 } else { 0.18 }) + k * if road { 1.0 } else { 0.35 }
        };
        let section = |s: f32| {
            let half = l.way.at(s).width * 0.5;
            let (o, i, low) = (half + wide, half, -deep(s));
            let line = |p: &[[f32; 2]]| {
                let mut run = 0.0;
                let mut last = Vec2::from(p[0]);
                p.iter()
                    .map(|p| {
                        run += last.distance(Vec2::from(*p));
                        last = Vec2::from(*p);
                        cut(p[0], p[1], run / d.tile.max(0.01))
                    })
                    .collect::<Vec<_>>()
            };
            vec![
                line(&[[-o, low], [-o, high]]),
                line(&[[-o, high], [-i, high]]),
                line(&[[-i, high], [-i, -0.03]]),
                line(&[[-i, -0.03], [0.0, -0.03], [i, -0.03]]),
                line(&[[i, -0.03], [i, high]]),
                line(&[[i, high], [o, high]]),
                line(&[[o, high], [o, low]]),
                line(&[[o, low], [0.0, low], [-o, low]]),
            ]
        };
        let material = if d.bridge.is_empty() { d.surface.clone() } else { d.bridge.clone() };
        let mut o = Sheet { name: format!("{}_bridge_{nr}", l.name), material, solid: true, ..Default::default() };
        let place = |s, c| beside(l, s, c);
        sweep(&mut o, [a, b], d.tile, section, place);
        // Zwischen den Brüstungen nur bis zur Fahrbahn, sonst stünde dort eine Schwelle quer über die Straße
        for (s, end) in [(a, false), (b, true)] {
            let (half, low) = (l.way.at(s).width * 0.5, -deep(s));
            for (from, to, top) in [(-half - wide, -half, high), (-half, half, -0.03), (half, half + wide, high)] {
                let face = vec![cut(from, low, 0.0), cut(from, top, 0.0), cut(to, top, 0.0), cut(to, low, 0.0)];
                cap(&mut o, s, &[face], end, place);
            }
        }
        for k in 1..arches as usize {
            self.pillar(l, a + (b - a) * k as f32 / arches, deep(a), &mut o);
        }
        const { assert!(PIECE > SPAN) };
        o
    }
    fn pillar(&self, l: &Line, s: f32, deep: f32, o: &mut Sheet) {
        let p = l.way.at(s);
        let (half, along) = (p.width * 0.36 + 0.2, 0.55);
        let foot = self.height(Vec2::new(p.pos.x, p.pos.z), 0.5, Use::Walk) - 1.5 - p.pos.y;
        let flat = Vec3::new(p.dir.x, 0.0, p.dir.z).normalize_or(Vec3::NEG_Z);
        let right = flat.cross(Vec3::Y);
        let at = |x: f32, z: f32, y: f32| p.pos + right * x + flat * z + Vec3::Y * y - o.origin;
        // Nach unten etwas breiter, gegen die Strömung angespitzt
        let ring: [[f32; 2]; 6] = [[-1.0, -1.0], [0.0, -2.0], [1.0, -1.0], [1.0, 1.0], [0.0, 2.0], [-1.0, 1.0]];
        let corner = |k: usize, y: f32, wide: f32| {
            let [z, x] = ring[k % 6];
            at(x.signum() * (half + (x.abs() - 1.0).max(0.0) * 0.5) * f32::from(x != 0.0) * wide, z * along * wide, y)
        };
        for k in 0..6 {
            let q =
                [corner(k, foot, 1.25), corner(k + 1, foot, 1.25), corner(k + 1, -deep, 1.0), corner(k, -deep, 1.0)];
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25 - at(0.0, 0.0, (foot - deep) * 0.5);
            let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::X);
            let flip = n.dot(mid) < 0.0;
            let first = o.points.len() as u32;
            let wide = q[0].distance(q[1]);
            for (k, q) in q.iter().enumerate() {
                let u = if k == 1 || k == 2 { wide } else { 0.0 };
                let uv = Vec2::new(u, q.y) / l.desc.tile.max(0.01);
                o.points.push(super::Point { pos: *q, normal: if flip { -n } else { n }, uv, ink: PLAIN });
            }
            let t = if flip { [[0, 2, 1], [0, 3, 2]] } else { [[0, 1, 2], [0, 2, 3]] };
            o.tris.extend(t.map(|t| t.map(|i| first + i)));
        }
    }
}
