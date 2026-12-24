//! Füße: Ein aufgesetzter Fuß bleibt in der Welt genau stehen, bis er abhebt. In der Luft zielt er dorthin, wo ihn der
//! Körper beim Aufsetzen braucht, und sucht sich dort festen, ebenen Grund.
use super::{gait::Beat, plan::Plan};
use crate::{
    anim::{
        animator::{Footfall, Frame},
        math::{mix, smooth, wrap},
    },
    phys::Ground,
};
use glam::{Quat, Vec3};
use std::f32::consts::PI;

/// Fuß unterwegs
#[derive(Clone, Copy, Debug)]
pub struct Air {
    from: Vec3,
    pub to: Vec3,
    /// 0..1
    pub q: f32,
    /// Sekunden bis zum Aufsetzen
    pub left: f32,
    /// Führt ihn der Takt? Sonst tritt er einmal schnell nach
    led: bool,
    /// Zuletzt ertastete Stelle und wann sie wieder geprüft wird
    felt: Vec3,
    ground: Ground,
    again: f32,
}
impl Air {
    pub fn carry(&mut self, carry: &dyn Fn(Vec3) -> Vec3) {
        (self.from, self.to) = (carry(self.from), carry(self.to));
        // Gleich neu ertasten
        self.again = 0.0;
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Foot {
    /// Berührpunkt der Sohle
    pub at: Vec3,
    pub yaw: f32,
    pub normal: Vec3,
    pub entity: u32,
    pub air: Option<Air>,
    /// Höhe über der Linie von Tritt zu Tritt
    pub lift: f32,
    /// Höhe des Bodens, der gerade für ihn gilt
    pub level: f32,
    /// Gewicht auf ihm, 0..1
    pub load: f32,
    /// Wie weit er vor (+) seiner Ruhelage steht, in Beinlängen
    pub ahead: f32,
    /// Im Sprung: Ort im Körper statt in der Welt
    pub loose: f32,
    /// So viel fehlte dem gestreckten Bein im letzten Bild bis hierher, in Hüfthöhen. Dann muss er loslassen
    pub short: f32,
    /// Eine Animation bewegt ihn von seiner Stelle weg
    pub posed: bool,
}
impl Default for Foot {
    fn default() -> Self {
        let g = Vec3::ZERO;
        Self {
            at: g,
            yaw: 0.0,
            normal: Vec3::Y,
            entity: 0,
            air: None,
            lift: 0.0,
            level: 0.0,
            load: 1.0,
            ahead: 0.0,
            loose: 0.0,
            short: 0.0,
            posed: false,
        }
    }
}
/// Bewegung des Körpers in diesem Bild
#[derive(Clone, Copy)]
pub struct Drive {
    pub vel: Vec3,
    /// Drehung in Grad je Sekunde
    pub spin: f32,
    /// Eine Animation führt die Füße: sie treten nicht von selbst
    pub quiet: bool,
}

/// Boden an einer Stelle: ertastet, wenn feste Körper in der Nähe sind, sonst aus der Höhenkarte
fn feel(f: &Frame, at: Vec3) -> Ground {
    match f.probe {
        Some(p) => p(at.x, at.z, Vec3::new(at.x - f.i.pos.x, 0.0, at.z - f.i.pos.z).length()),
        None => {
            let (y, normal) = (f.ground)(at.x, at.z);
            Ground { y, normal, entity: f.i.on, free: 1.0 }
        }
    }
}
/// Stelle neben einer Wand statt in ihr: zur Mitte des Leibs hin, so weit der Weg frei ist
fn beside(f: &Frame, at: Vec3, h: f32) -> (Vec3, Ground) {
    let g = feel(f, at);
    if g.free >= 1.0 {
        return (at, g);
    }
    let ahead = f.ry * Vec3::NEG_Z;
    let mid = (f.i.pos + ahead * (at - f.i.pos).dot(ahead)).with_y(at.y);
    let room = 0.1 * h / mid.distance(at).max(0.1 * h);
    let at = mid.lerp(at, (g.free - room).max(0.0));
    (at, feel(f, at))
}
/// Guter Tritt in der Nähe von `at`: eben und nicht auf einer Kante. Nur zwischen festen Körpern wird gesucht.
fn foothold(f: &Frame, at: Vec3, h: f32) -> (Vec3, Ground) {
    let (at, g) = beside(f, at, h);
    if f.probe.is_none() {
        return (at, g);
    }
    let rough = |p: Vec3, g: &Ground| {
        let edge = [(0.05, 0.0), (-0.05, 0.0), (0.0, 0.05), (0.0, -0.05)];
        let gap =
            edge.iter().map(|(x, z)| (feel(f, p + Vec3::new(x * h, 0.0, z * h)).y - g.y).abs()).fold(0.0, f32::max);
        gap / h + (0.9 - g.normal.y).max(0.0) + (1.0 - g.free)
    };
    let mut best = (rough(at, &g), at, g);
    if best.0 < 0.05 {
        return (at, g);
    }
    for (k, r) in [0.09, 0.09, 0.09, 0.09, 0.17, 0.17, 0.17, 0.17].iter().enumerate() {
        let a = k as f32 * PI * 0.5 + if k > 3 { PI * 0.25 } else { 0.0 };
        let p = at + Vec3::new(a.sin(), 0.0, a.cos()) * *r * h;
        let g = feel(f, p);
        let cost = rough(p, &g) + r * 0.35 + (g.y - best.2.y).abs() / h * 0.1;
        if cost < best.0 {
            best = (cost, p, g);
        }
    }
    (best.1, best.2)
}

/// Alle Füße einen Schritt weiter
pub fn walk(feet: &mut [Foot], p: &Plan, f: &Frame, b: &Beat, d: Drive, falls: &mut Vec<Footfall>) {
    let s = f.i.scale;
    let h = p.h * s;
    // Je schneller, desto näher an der Mittellinie treten sie auf
    let slim = mix(1.0, 0.55, b.run) * if p.legs.len() > 4 { 1.0 / mix(1.0, 0.55, b.run) } else { 1.0 };
    let spin = d.spin.to_radians();
    let homes: Vec<Vec3> = p.legs.iter().map(|l| f.ry * (l.home * Vec3::new(slim, 1.0, 1.0) * s)).collect();
    let flying = feet.iter().filter(|x| x.air.is_some()).count();
    let mut free = (p.legs.len() / 4).max(1).saturating_sub(flying);
    // Wer im Stand am weitesten weg ist, tritt zuerst
    let far = |k: usize, x: &Foot| (x.at - f.i.pos - homes[k]).with_y(0.0).length() / h;
    let worst = (0..feet.len()).max_by(|a, b| far(*a, &feet[*a]).total_cmp(&far(*b, &feet[*b])));
    for (k, leg) in p.legs.iter().enumerate() {
        let x = &mut feet[k];
        let beat = b.leg(k);
        let away = far(k, x);
        let long = p.sweep + 0.12;
        if x.air.is_none() {
            let led = b.goes && (0.0..0.6).contains(&((beat - b.duty) / (1.0 - b.duty)));
            let due = if b.goes {
                led || away > long || x.short > 0.002
            } else {
                let turned = wrap(x.yaw - f.i.yaw).abs() > 22.0;
                !d.quiet && free > 0 && worst == Some(k) && (away > 0.13 || turned) || !d.quiet && x.short > 0.002
            };
            if due {
                free = free.saturating_sub(1);
                let left = if b.goes { 0.17 } else { 0.30 } * h.sqrt();
                let ground = Ground { y: x.at.y, normal: x.normal, entity: x.entity, free: 1.0 };
                x.air = Some(Air { from: x.at, to: x.at, q: 0.0, left, led, felt: Vec3::MAX, ground, again: 0.0 });
            }
        }
        let Some(mut a) = x.air else {
            x.level = x.at.y;
            x.lift = 0.0;
            x.load = if b.goes { (beat / b.duty).clamp(0.0, 1.0).mul_add(PI, 0.0).sin() } else { 1.0 };
            x.ahead = -(f.ry.inverse() * (x.at - f.i.pos - homes[k])).z / h;
            continue;
        };
        a.left = if a.led && b.goes && beat > b.duty { (1.0 - beat) * b.cycle } else { a.left - f.dt };
        let left = a.left.max(0.0);
        // Dort landen, wo der Körper dann ist, und um den halben Standweg voraus
        let turn = Quat::from_rotation_y(spin * left);
        let home = turn * homes[k];
        let way = turn * d.vel + Vec3::new(home.z, 0.0, -home.x) * spin;
        let lead = if b.goes { way * (b.duty * b.cycle * 0.5) } else { Vec3::ZERO };
        let to = f.i.pos + d.vel * left + home + lead.clamp_length_max((p.sweep + 0.05) * h);
        a.again -= f.dt;
        if (a.felt - to).with_y(0.0).length() > 0.05 * h || a.again <= 0.0 {
            let (at, g) = if a.q < 0.75 { foothold(f, to, h) } else { beside(f, to, h) };
            (a.felt, a.ground, a.again) = (to, g, 0.12);
            a.to = at.with_y(g.y);
        } else {
            a.to = (a.to + (to - a.felt)).with_y(a.ground.y);
            if a.ground.entity == 0 && f.probe.is_none() {
                (a.to.y, a.ground.normal) = (f.ground)(a.to.x, a.to.z);
            }
            a.felt = to;
        }
        a.q += (1.0 - a.q) * (f.dt / left.max(f.dt)).min(1.0);
        x.yaw += wrap(f.i.yaw + d.spin * left - x.yaw) * (f.dt / left.max(f.dt)).min(1.0);
        if a.q >= 0.999 {
            (x.at, x.air, x.lift, x.level) = (a.to, None, 0.0, a.to.y);
            (x.normal, x.entity) = (a.ground.normal, a.ground.entity);
            let force = 0.45 + 0.65 * b.run + 0.4 * x.loose;
            falls.push(Footfall { pos: x.at, yaw: x.yaw, right: leg.right, force, on: x.entity });
            x.loose = 0.0;
            continue;
        }
        fly(x, &a, p, f, b, leg.row);
        x.air = Some(a);
        x.ahead = -(f.ry.inverse() * (x.at - f.i.pos - homes[k])).z / h;
    }
}
/// Lage auf dem Weg durch die Luft
fn fly(x: &mut Foot, a: &Air, p: &Plan, f: &Frame, b: &Beat, row: usize) {
    let h = p.h * f.i.scale;
    let q = a.q;
    let w = mix(smooth(q), q, 0.25);
    let mut at = a.from.lerp(a.to, w);
    // Hinauf früh, hinunter spät, damit er keine Kante streift
    let d = a.to.y - a.from.y;
    let rise = smooth(if d > 0.0 { q * 1.5 } else { q * 1.6 - 0.6 }.clamp(0.0, 1.0));
    let line = a.from.y + d * rise;
    let step = a.from.with_y(0.0).distance(a.to.with_y(0.0)) / h;
    let most = b.lift(p) * if row == 0 && b.run > 0.3 { 1.15 } else { 1.0 };
    let high = most * (0.35 + step).min(1.0) * if b.goes { 1.0 } else { 0.7 };
    let up = (q * PI).sin().powf(0.85) * high * h;
    x.level = line;
    let mut y = line + up;
    if f.probe.is_some() {
        // Über allem bleiben, was jetzt und gleich unter ihm liegt, aber nicht höher als nötig
        let ahead = (a.to - at).with_y(0.0).clamp_length_max(0.12 * h);
        let here = beside(f, at, h);
        at = here.0;
        let top = here.1.y.max(feel(f, at + ahead).y).min(a.from.y.max(a.to.y) + 0.35 * h);
        y = y.max(top + 0.03 * h * (q * PI).sin());
    } else {
        // Auch über eine Kuppe zwischen zwei Tritten
        y = y.max((f.ground)(at.x, at.z).0 + 0.02 * h * (q * PI).sin());
    }
    x.lift = y - line;
    at.y = y;
    x.at = at;
    x.load = 0.0;
    x.normal = x.normal.lerp(a.ground.normal, 0.15).normalize_or(Vec3::Y);
}

/// Im Sprung: Füße hängen am Körper. `tuck`: 1 = steigt noch, 0 = streckt sich zur Landung
pub fn hang(feet: &mut [Foot], p: &Plan, f: &Frame, tilt: Quat, tuck: f32) {
    let s = f.i.scale;
    for (x, leg) in feet.iter_mut().zip(&p.legs) {
        let front = p.place(leg.home.z) > 0.0;
        // Vorne angezogen, dann weit voraus, hinten erst gestreckt, dann unter den Bauch
        let (z, y) = match front {
            true => (mix(-0.38, -0.02, tuck), mix(0.10, 0.42, tuck)),
            false => (mix(-0.18, 0.42, tuck), mix(0.30, 0.14, tuck)),
        };
        let mid = p.middle();
        let want = f.i.pos + (tilt * (leg.home + Vec3::new(0.0, y, z) * p.h - mid) + f.ry * mid) * s;
        carried(x, want, front, p, f);
    }
}
/// Ein Fuß ohne Boden: folgt der Stelle `want` am Körper und ist bereit, gleich aufzusetzen
pub(super) fn carried(x: &mut Foot, want: Vec3, front: bool, p: &Plan, f: &Frame) {
    let h = p.h * f.i.scale;
    x.loose += (1.0 - x.loose) * (1.0 - (-14.0 * f.dt).exp());
    x.at = x.at.lerp(want, x.loose.max(0.15)) + f.i.vel * f.dt * (1.0 - x.loose);
    // Über eine Kuppe hinweg nicht durch sie hindurch
    x.at.y = x.at.y.max((f.ground)(x.at.x, x.at.z).0 + 0.02 * h);
    x.level = want.y;
    (x.yaw, x.load, x.lift, x.entity) = (f.i.yaw, 0.0, 0.0, 0);
    x.normal = x.normal.lerp(Vec3::Y, 0.2).normalize_or(Vec3::Y);
    let ground = Ground { y: x.at.y, normal: Vec3::Y, entity: 0, free: 1.0 };
    // Gelandet wird mit einem kurzen Schritt: vorne zuerst
    let left = if front { 0.05 } else { 0.13 } * h.sqrt();
    x.air = Some(Air { from: x.at, to: x.at, q: 0.0, left, led: false, felt: Vec3::MAX, ground, again: 0.0 });
}

/// Neu hinstellen, ohne Weg: nach einem Ortswechsel
pub fn plant(feet: &mut Vec<Foot>, p: &Plan, f: &Frame) {
    feet.clear();
    for leg in &p.legs {
        let at = f.root(leg.home * f.i.scale);
        let g = feel(f, at);
        feet.push(Foot {
            at: at.with_y(g.y),
            yaw: f.i.yaw,
            normal: g.normal,
            entity: g.entity,
            level: g.y,
            ..Foot::default()
        });
    }
}
