//! Werkzeug für alle Dinge: Platz, Zufall, Teile. Ein Ding ruft hier Balken, Stangen und Drehkörper ab, die Formen
//! selbst stehen in `form`.
use crate::cut::Cut;
use glam::{Affine3A, Mat3, Quat, Vec3};
use skald_asset::{RawMesh, make::rnd};
use std::fmt::Write;

/// Woran man anstößt, in den Maßen des Teils
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solid {
    /// Mitte, halbe Kanten, Drehung um die Hochachse in Grad
    Box(Vec3, Vec3, f32),
    /// Mitte, Halbmesser, halbe Höhe
    Round(Vec3, f32, f32),
    /// Die Dreiecke des Modells
    Mesh,
}
/// Ein Modell mit allem, was an ihm hängt. Die meisten Dinge haben eins, eine Tür hat Rahmen und Blatt
#[derive(Default)]
pub struct Part {
    /// Hängt am Namen, beim ersten leer
    pub name: &'static str,
    pub at: Vec3,
    pub mesh: RawMesh,
    pub solid: Vec<Solid>,
    /// Weitere Zeilen für das Ding in der Szene
    pub keys: String,
}
pub struct Kit {
    /// Bestellte Maße: breit, hoch, tief
    pub size: Vec3,
    pub wear: f32,
    /// Längste Kante eines Vierecks, nach der Größe des Dings
    pub cell: f32,
    pub parts: Vec<Part>,
    seed: u32,
    /// Bei jedem Wurf eins weiter
    count: i32,
    pub(crate) at: Affine3A,
}
/// So oft passt `step` in `len`, wenigstens einmal
pub fn times(len: f32, step: f32) -> usize {
    (len / step).round().max(1.0) as usize
}
/// Mitten von `n` gleichen Stücken zwischen −half und half
pub fn row(n: usize, half: f32) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| half * ((2 * i + 1) as f32 / n as f32 - 1.0))
}
impl Kit {
    pub fn new(size: Vec3, seed: u32, wear: f32) -> Self {
        let cell = (size.max_element() / 40.0).clamp(0.02, 0.16);
        Self { size, wear, cell, parts: vec![Part::default()], seed, count: 0, at: Affine3A::IDENTITY }
    }
    /// Teil, an dem gerade gebaut wird
    pub fn part(&mut self) -> &mut Part {
        self.parts.last_mut().unwrap()
    }
    /// Neues Teil, das für sich beweglich ist. Alles Weitere gehört zu ihm und zählt ab `at`
    pub fn next_part(&mut self, name: &'static str, at: Vec3) {
        self.parts.push(Part { name, at, ..Default::default() });
    }

    /// Zufall 0..1
    pub fn r(&mut self) -> f32 {
        self.count += 1;
        rnd(self.count, 77, self.seed)
    }
    /// Zufall −1..1
    pub fn s(&mut self) -> f32 {
        self.r() * 2.0 - 1.0
    }
    /// `x`, um höchstens den Anteil `by` größer oder kleiner
    pub fn vary(&mut self, x: f32, by: f32) -> f32 {
        x * (1.0 + by * self.s())
    }
    /// Schief, neu wenig, alt bis zu so vielen Grad
    pub fn lean(&mut self, deg: f32) -> Quat {
        let k = deg.to_radians() * (0.25 + 0.75 * self.wear);
        let (a, b, c) = (self.s() * k, self.s() * k, self.s() * k);
        Quat::from_euler(glam::EulerRot::XYZ, a, b, c)
    }
    pub fn seed(&self) -> u32 {
        self.seed
    }

    /// Gesägtes und gehobeltes Holz
    pub fn wood(&self) -> Cut {
        let w = self.wear;
        Cut {
            round: 0.004 + 0.007 * w,
            rough: 0.001 + 0.005 * w,
            chip: 0.012 * w,
            cell: self.cell,
            tight: Vec3::ONE,
            grain: true,
            moss: 0.0,
            bare: 0.25 + 0.75 * w,
        }
    }
    /// Behauener Stein
    pub fn stone(&self) -> Cut {
        let w = self.wear;
        Cut {
            round: 0.012 + 0.022 * w,
            rough: 0.006 + 0.016 * w,
            chip: 0.015 + 0.045 * w,
            cell: self.cell,
            tight: Vec3::ONE,
            grain: false,
            moss: 0.15 + 0.85 * w,
            bare: 0.0,
        }
    }
    /// Geschmiedetes und Gewalztes
    pub fn iron(&self) -> Cut {
        let w = self.wear;
        Cut {
            round: 0.003,
            rough: 0.0006 + 0.0016 * w,
            chip: 0.0,
            cell: self.cell,
            tight: Vec3::ONE,
            grain: false,
            moss: 0.0,
            bare: 0.3 + 0.7 * w,
        }
    }

    /// Innerhalb von `f` zählt alles ab `at`
    pub fn inside(&mut self, at: Affine3A, f: impl FnOnce(&mut Self)) {
        let old = self.at;
        self.at = old * at;
        f(self);
        self.at = old;
    }
    pub fn moved(&mut self, by: Vec3, f: impl FnOnce(&mut Self)) {
        self.inside(Affine3A::from_translation(by), f);
    }
    /// Dasselbe, um so viele Grad um die Hochachse gedreht
    pub fn turned(&mut self, deg: f32, f: impl FnOnce(&mut Self)) {
        self.inside(Affine3A::from_rotation_y(deg.to_radians()), f);
    }
    /// Gerader Kasten um `at`
    pub fn bar(&mut self, mat: &str, at: Vec3, half: Vec3, c: Cut) {
        self.body(mat, half, c, Affine3A::from_translation(at), |p| p);
    }
    pub fn tilt(&mut self, mat: &str, at: Vec3, half: Vec3, turn: Quat, c: Cut) {
        self.body(mat, half, c, Affine3A::from_rotation_translation(turn, at), |p| p);
    }
    /// Balken von `a` nach `b`, quer `wide` breit und `high` hoch
    pub fn beam(&mut self, mat: &str, a: Vec3, b: Vec3, wide: f32, high: f32, c: Cut) {
        let x = (b - a).normalize();
        let z = x.cross(Vec3::Y).normalize_or(Vec3::Z);
        let turn = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z));
        self.tilt(mat, (a + b) * 0.5, Vec3::new(a.distance(b), high, wide) * 0.5, turn, c);
    }
    /// Runde Stange, überall gleich dick
    pub fn pole(&mut self, mat: &str, a: Vec3, b: Vec3, r: f32, c: Cut) {
        self.rod(mat, &[(a, r), (b, r)], c);
    }

    pub fn solid(&mut self, s: Solid) {
        let at = self.at;
        let s = match s {
            Solid::Box(p, h, deg) => {
                let turn = at.matrix3.x_axis;
                Solid::Box(at.transform_point3(p), h, deg + (-turn.z).atan2(turn.x).to_degrees())
            }
            Solid::Round(p, r, h) => Solid::Round(at.transform_point3(p), r, h),
            Solid::Mesh => s,
        };
        self.part().solid.push(s);
    }
    pub fn solid_box(&mut self, at: Vec3, half: Vec3) {
        self.solid(Solid::Box(at, half, 0.0));
    }
    /// Zeile für das Ding, etwa ein Licht
    pub fn key(&mut self, line: &str) {
        let _ = writeln!(self.part().keys, "{line}");
    }
}
