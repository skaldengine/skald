//! Bauplan einer schlaffen Figur: welche Knochen einen Körper bekommen, wie dick und schwer er ist und wie weit sich
//! seine Gelenke biegen. Kommt von selbst aus dem Skelett, `[ragdoll]` in der Figurendatei ändert Einzelnes.
use super::super::{math::FWD, rig::Rig};
use super::{catch::NOD, desc::RagdollDesc};
use anyhow::{Context, Result};
use glam::{Mat3, Quat, Vec3};
use std::collections::BTreeMap;

/// Form in den Achsen des Knochens bei Größe 1
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Capsule { a: Vec3, b: Vec3, r: f32 },
    Box { mid: Vec3, half: Vec3 },
}
/// Gelenk zum Elternteil. Kugel: x = Drehung um das Glied selbst, y und z kippen es. Scharnier: x klappt, y dreht.
#[derive(Clone, Copy, Debug)]
pub struct Socket {
    /// Drehpunkt in den Achsen des Kindes und des Elternteils
    pub at: Vec3,
    pub on: Vec3,
    /// Achsen des Gelenks am Kind und am Elternteil
    pub child: Quat,
    pub parent: Quat,
    /// Bogenmaß
    pub limit: [[f32; 2]; 3],
    /// Welche Achse das Glied verdreht, zur Seite kippt und beugt
    pub order: [usize; 3],
    /// Haltung zum Abfangen eines Sturzes, relativ zum Elternteil
    pub brace: Quat,
}
#[derive(Clone, Debug)]
pub struct Part {
    pub bone: usize,
    pub parent: Option<usize>,
    pub form: Form,
    /// Anteil am Gewicht der Figur
    pub mass: f32,
    /// Kraft der Muskeln in Nm bei 80 kg
    pub power: f32,
    pub socket: Socket,
    /// Gehört zum Rumpf: gibt bei einem Treffer an Arm oder Bein nicht nach
    pub trunk: bool,
}
#[derive(Clone, Debug, Default)]
pub struct DollPlan {
    /// Eltern stehen vor ihren Kindern, das erste Teil trägt alle anderen
    pub parts: Vec<Part>,
    /// Knochen, in dessen Richtung der Kopf liegt
    pub head: usize,
    /// Oberarm, Unterarm und Hand, links und rechts, wenn es ein Mensch ist
    pub arms: Option<[[usize; 3]; 2]>,
    /// Kein Mensch: steht nicht mit den eingebauten Bewegungen auf
    pub free: bool,
}

fn deg(l: [f32; 2]) -> [f32; 2] {
    l.map(f32::to_radians)
}
/// Drehung mit x entlang `x` und z möglichst entlang `z`
fn axes(x: Vec3, z: Vec3) -> Quat {
    let x = x.normalize();
    let y = z.cross(x).normalize_or(x.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

/// Baut die Teile nacheinander auf
struct Builder<'a> {
    rig: &'a Rig,
    u: f32,
    /// Gemessene Dicke je Knochen, sonst Erfahrungswerte
    girth: &'a BTreeMap<usize, f32>,
    parts: Vec<Part>,
}
impl Builder<'_> {
    fn off(&self, a: usize, b: usize) -> Vec3 {
        self.rig.bind[b] - self.rig.bind[a]
    }
    fn thick(&self, bone: usize, usual: f32) -> f32 {
        let r = usual * self.u;
        self.girth.get(&bone).map_or(r, |g| g.clamp(r * 0.55, r * 2.2))
    }
    fn add(&mut self, bone: usize, parent: Option<usize>, form: Form, mass: f32, power: f32, socket: Socket) -> usize {
        self.parts.push(Part { bone, parent, form, mass, power, socket, trunk: false });
        self.parts.len() - 1
    }
    fn on(&self, parent: usize, bone: usize, at: Vec3) -> Vec3 {
        self.off(self.parts[parent].bone, bone) + at
    }
    /// Kugelgelenk: Ruherichtung `rest` und Mitte des Bereichs `mid`, `flat` ist die Achse, um die z kippt
    fn ball(&self, parent: usize, bone: usize, at: Vec3, dir: [Vec3; 3], limit: [[f32; 2]; 3], brace: Vec3) -> Socket {
        let [rest, mid, flat] = dir;
        // Aus der Ruherichtung auf kürzestem Weg in die Mitte, sonst verdreht sich das Glied
        let parent_axes = axes(mid, flat);
        let child = Quat::from_rotation_arc(rest.normalize(), mid.normalize()).inverse() * parent_axes;
        let brace = Quat::from_rotation_arc(rest.normalize(), brace.normalize());
        Socket {
            at,
            on: self.on(parent, bone, at),
            child,
            parent: parent_axes,
            limit: limit.map(deg),
            order: [0, 1, 2],
            brace,
        }
    }
    /// Scharnier: `dir` klappt nach `to`
    fn hinge(&self, parent: usize, bone: usize, dir: Vec3, to: Vec3, limit: [[f32; 2]; 3], brace: f32) -> Socket {
        let x = dir.cross(to).normalize_or(Vec3::X);
        let q = axes(x, dir.cross(x));
        let brace = Quat::from_axis_angle(x, brace.to_radians());
        let on = self.on(parent, bone, Vec3::ZERO);
        Socket { at: Vec3::ZERO, on, child: q, parent: q, limit: limit.map(deg), order: [1, 2, 0], brace }
    }
    fn trunk(&mut self) -> [usize; 4] {
        let [hi, si, ci, ni, he] = self.rig.spine;
        let u = self.u;
        let none = Socket {
            at: Vec3::ZERO,
            on: Vec3::ZERO,
            child: Quat::IDENTITY,
            parent: Quat::IDENTITY,
            limit: [[0.0; 2]; 3],
            order: [0, 1, 2],
            brace: Quat::IDENTITY,
        };
        let r = self.thick(hi, 0.115);
        let wide = |s: &Self, w: f32| Vec3::X * (w * u).max(s.off(s.rig.leg[0].a, s.rig.leg[1].a).length() * 0.42);
        let w = wide(self, 0.075);
        let hips = self.add(hi, None, Form::Capsule { a: -w, b: w, r }, 0.15, 0.0, none);
        let bend = |s: &Self, p, b, at, l, by: f32| {
            let by = Quat::from_rotation_x(-by.to_radians()) * Vec3::Y;
            s.ball(p, b, at, [Vec3::Y, Vec3::Y, Vec3::X], l, by)
        };
        // Kippen um y neigt zur Seite, um z nach vorne und hinten
        let j = bend(self, hips, si, Vec3::ZERO, [[-20.0, 20.0], [-16.0, 16.0], [-34.0, 14.0]], 10.0);
        let up = self.off(si, ci) * 0.5;
        let (r, w) = (self.thick(si, 0.105), Vec3::X * 0.045 * u);
        let belly = self.add(si, Some(hips), Form::Capsule { a: up - w, b: up + w, r }, 0.14, 260.0, j);
        let j = bend(self, belly, ci, Vec3::ZERO, [[-24.0, 24.0], [-16.0, 16.0], [-32.0, 14.0]], 8.0);
        let up = self.off(ci, ni) * 0.48;
        let deep = self.thick(ci, 0.115);
        let half = Vec3::new(0.135 * u, (up.y * 1.05).max(0.08 * u), deep * 0.92);
        let chest = self.add(ci, Some(belly), Form::Box { mid: up, half }, 0.205, 260.0, j);
        let neck = self.off(he, ni);
        let j = bend(self, chest, he, neck, [[-60.0, 60.0], [-32.0, 32.0], [-48.0, 38.0]], NOD);
        let r = self.thick(he, 0.1);
        let (a, b) = (Vec3::Y * 0.045 * u, Vec3::new(0.0, 0.1, -0.02) * u);
        let head = self.add(he, Some(chest), Form::Capsule { a, b, r }, 0.08, 45.0, j);
        self.parts.iter_mut().for_each(|p| p.trunk = true);
        [hips, belly, chest, head]
    }
    fn arm(&mut self, k: usize, chest: usize) -> [usize; 3] {
        let l = self.rig.arm[k].clone();
        let (s, u) = (if k == 0 { -1.0 } else { 1.0 }, self.u);
        let (d0, d1) = (self.off(l.a, l.b), self.off(l.b, l.c));
        let mid = Vec3::new(s * 0.62, -0.35, -0.6);
        let l0 = [[-75.0, 75.0], [-88.0, 88.0], [-88.0, 88.0]];
        let brace = Vec3::new(s * 0.35, -0.45, -0.8);
        let j = self.ball(chest, l.a, Vec3::ZERO, [d0, mid, Vec3::Y], l0, brace);
        let form = Form::Capsule { a: d0 * 0.12, b: d0 * 0.92, r: self.thick(l.a, 0.046) };
        let upper = self.add(l.a, Some(chest), form, 0.028, 80.0, j);
        let j = self.hinge(upper, l.b, d1, FWD, [[-2.0, 142.0], [-85.0, 85.0], [-12.0, 12.0]], 62.0);
        let form = Form::Capsule { a: d1 * 0.08, b: d1 * 0.92, r: self.thick(l.b, 0.036) };
        let fore = self.add(l.b, Some(upper), form, 0.018, 50.0, j);
        let j = self.ball(fore, l.c, Vec3::ZERO, [d1, d1, FWD], [[-14.0, 14.0], [-24.0, 24.0], [-62.0, 62.0]], d1);
        let d2 = d1.normalize() * 0.13 * u;
        self.add(l.c, Some(fore), Form::Capsule { a: d2 * 0.2, b: d2, r: 0.032 * u }, 0.007, 14.0, j);
        [upper, fore, fore + 1]
    }
    fn leg(&mut self, k: usize, hips: usize) {
        let l = self.rig.leg[k].clone();
        let (s, u) = (if k == 0 { -1.0 } else { 1.0 }, self.u);
        let (d0, d1) = (self.off(l.a, l.b), self.off(l.b, l.c));
        // Mitte des Bereichs halb nach vorne angehoben: gestreckt bis 18° nach hinten, vorne bis 112°
        let mid = Vec3::new(s * 0.12, -0.68, -0.73);
        let limit = [[-32.0, 32.0], [-34.0, 34.0], [-65.0, 65.0]];
        let brace = Vec3::new(s * 0.1, -0.86, -0.5);
        let j = self.ball(hips, l.a, Vec3::ZERO, [d0, mid, Vec3::X], limit, brace);
        let form = Form::Capsule { a: d0 * 0.12, b: d0 * 0.94, r: self.thick(l.a, 0.074) };
        let thigh = self.add(l.a, Some(hips), form, 0.105, 230.0, j);
        let j = self.hinge(thigh, l.b, d1, -FWD, [[-1.0, 140.0], [-10.0, 10.0], [-5.0, 5.0]], 48.0);
        let form = Form::Capsule { a: d1 * 0.06, b: d1 * 0.94, r: self.thick(l.b, 0.052) };
        let shin = self.add(l.b, Some(thigh), form, 0.047, 170.0, j);
        let down = -Vec3::Y * self.rig.ankle * 0.45;
        let j = self.hinge(shin, l.c, down, FWD, [[-38.0, 30.0], [-14.0, 14.0], [-16.0, 16.0]], -12.0);
        let (mid, half) = (down + FWD * 0.055 * u, Vec3::new(0.042 * u, self.rig.ankle * 0.5, 0.122 * u));
        self.add(l.c, Some(shin), Form::Box { mid, half }, 0.015, 70.0, j);
    }
    /// Beliebiges Skelett: jeder Knochen, der lang genug ist, wird eine Kapsel an einem steifen Kugelgelenk.
    fn tree(&mut self, skip: &[usize]) {
        let n = self.rig.bind.len();
        let (lo, hi) = self.rig.bind.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let short = (hi - lo).length() * 0.025;
        let rig = self.rig;
        let kids = |b: usize| (0..n).filter(move |c| rig.parent[*c] == b as i32);
        let reach: Vec<Vec3> = (0..n)
            .map(|b| {
                let far = kids(b).max_by(|x, y| self.off(b, *x).length().total_cmp(&self.off(b, *y).length()));
                far.map_or(Vec3::ZERO, |c| self.off(b, c))
            })
            .collect();
        let mut part: Vec<Option<usize>> = vec![None; n];
        for b in 0..n {
            let above = usize::try_from(self.rig.parent[b]).ok().and_then(|p| part[p]);
            part[b] = above;
            let d = reach[b];
            // Kurze Stücke gehören zu ihrem Elternteil, nur eines muss am Anfang stehen
            if skip.contains(&b) || (d.length() < short && !self.parts.is_empty()) {
                continue;
            }
            let d = if d.length() < short { FWD * short } else { d };
            let r = self.girth.get(&b).copied().unwrap_or(d.length() * 0.3).min(d.length() * 1.5).max(short * 0.4);
            let root = self.parts.is_empty();
            if !root && above.is_none() {
                continue;
            }
            let l = [[-10.0, 10.0], [-28.0, 28.0], [-28.0, 28.0]];
            let j = above.map(|p| self.ball(p, b, Vec3::ZERO, [d, d, Vec3::X], l, d));
            let j = j.unwrap_or_else(|| self.ball_root(d));
            let end = (d.length() - r * 0.5).max(d.length() * 0.3) / d.length();
            let volume = r * r * d.length();
            part[b] = Some(self.add(b, above, Form::Capsule { a: d * 0.1, b: d * end, r }, volume, 60.0, j));
        }
        let all: f32 = self.parts.iter().map(|p| p.mass).sum();
        self.parts.iter_mut().for_each(|p| p.mass = (p.mass / all).max(0.002));
        self.parts.iter_mut().for_each(|p| p.power = 60.0 + 900.0 * p.mass);
    }
    fn ball_root(&self, d: Vec3) -> Socket {
        let q = axes(d, Vec3::X);
        let limit = [[0.0; 2]; 3];
        Socket { at: Vec3::ZERO, on: Vec3::ZERO, child: q, parent: q, limit, order: [0, 1, 2], brace: Quat::IDENTITY }
    }
}

impl DollPlan {
    /// `girth`: Dicke der Figur um jeden Knochen, gemessen am Netz
    pub fn new(rig: &Rig, d: &RagdollDesc, girth: &BTreeMap<usize, f32>) -> Result<Self> {
        let mut b = Builder { rig, u: rig.unit(), girth, parts: vec![] };
        let wild = rig.free.as_ref().map(|f| (&f.hair, f.body.first().copied()));
        let wild = wild.or_else(|| rig.beast.as_ref().map(|p| (&p.hair, p.head)));
        let mut arms = None;
        let head = if let Some((hair, head)) = wild {
            b.tree(&hair.concat());
            head.unwrap_or(0)
        } else {
            let [hips, _, chest, _] = b.trunk();
            arms = Some([0, 1].map(|k| {
                b.leg(k, hips);
                b.arm(k, chest)
            }));
            rig.spine[4]
        };
        let mut p = Self { parts: b.parts, head, arms, free: rig.free.is_some() };
        p.change(rig, d)?;
        Ok(p)
    }
    /// Was die Figurendatei anders haben will
    fn change(&mut self, rig: &Rig, d: &RagdollDesc) -> Result<()> {
        for (name, c) in &d.part {
            let k = rig.bone(name).and_then(|b| self.parts.iter().position(|p| p.bone == b));
            let k = k.with_context(|| {
                let have: Vec<&String> = self.parts.iter().map(|p| &rig.names[p.bone]).collect();
                format!("ragdoll.part.{name}: this bone has no body. Available: {have:?}")
            })?;
            let p = &mut self.parts[k];
            if let Some(r) = c.radius {
                match &mut p.form {
                    Form::Capsule { r: old, .. } => *old = r,
                    Form::Box { half, .. } => half.z = r,
                }
            }
            p.mass = c.mass.unwrap_or(p.mass);
            p.power = c.power.unwrap_or(p.power);
            for (k, l) in p.socket.order.into_iter().zip([c.twist, c.side, c.bend]) {
                p.socket.limit[k] = l.map_or(p.socket.limit[k], deg);
            }
        }
        let all: f32 = self.parts.iter().map(|p| p.mass).sum();
        self.parts.iter_mut().for_each(|p| p.mass /= all.max(1e-3));
        Ok(())
    }
}
