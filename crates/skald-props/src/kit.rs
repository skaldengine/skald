use crate::cut::Cut;
use glam::{Affine3A, Mat3, Quat, Vec3};
use skald_asset::{RawMesh, make::rnd};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solid {
    Box(Vec3, Vec3, f32),
    Round(Vec3, f32, f32),
    Mesh,
}
#[derive(Default)]
pub struct Part {
    pub name: &'static str,
    pub at: Vec3,
    pub mesh: RawMesh,
    pub solid: Vec<Solid>,
    pub keys: String,
}
pub struct Kit {
    pub size: Vec3,
    pub wear: f32,
    pub cell: f32,
    pub parts: Vec<Part>,
    seed: u32,
    count: i32,
    pub(crate) at: Affine3A,
}
pub fn times(len: f32, step: f32) -> usize {
    (len / step).round().max(1.0) as usize
}
pub fn row(n: usize, half: f32) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| half * ((2 * i + 1) as f32 / n as f32 - 1.0))
}
impl Kit {
    pub fn new(size: Vec3, seed: u32, wear: f32) -> Self {
        let cell = (size.max_element() / 40.0).clamp(0.02, 0.16);
        Self { size, wear, cell, parts: vec![Part::default()], seed, count: 0, at: Affine3A::IDENTITY }
    }
    pub fn part(&mut self) -> &mut Part {
        self.parts.last_mut().unwrap()
    }
    pub fn next_part(&mut self, name: &'static str, at: Vec3) {
        self.parts.push(Part { name, at, ..Default::default() });
    }

    pub fn r(&mut self) -> f32 {
        self.count += 1;
        rnd(self.count, 77, self.seed)
    }
    pub fn s(&mut self) -> f32 {
        self.r() * 2.0 - 1.0
    }
    pub fn vary(&mut self, x: f32, by: f32) -> f32 {
        x * (1.0 + by * self.s())
    }
    pub fn lean(&mut self, deg: f32) -> Quat {
        let k = deg.to_radians() * (0.25 + 0.75 * self.wear);
        let (a, b, c) = (self.s() * k, self.s() * k, self.s() * k);
        Quat::from_euler(glam::EulerRot::XYZ, a, b, c)
    }
    pub fn seed(&self) -> u32 {
        self.seed
    }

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

    pub fn inside(&mut self, at: Affine3A, f: impl FnOnce(&mut Self)) {
        let old = self.at;
        self.at = old * at;
        f(self);
        self.at = old;
    }
    pub fn moved(&mut self, by: Vec3, f: impl FnOnce(&mut Self)) {
        self.inside(Affine3A::from_translation(by), f);
    }
    pub fn turned(&mut self, deg: f32, f: impl FnOnce(&mut Self)) {
        self.inside(Affine3A::from_rotation_y(deg.to_radians()), f);
    }
    pub fn bar(&mut self, mat: &str, at: Vec3, half: Vec3, c: Cut) {
        self.body(mat, half, c, Affine3A::from_translation(at), |p| p);
    }
    pub fn tilt(&mut self, mat: &str, at: Vec3, half: Vec3, turn: Quat, c: Cut) {
        self.body(mat, half, c, Affine3A::from_rotation_translation(turn, at), |p| p);
    }
    pub fn beam(&mut self, mat: &str, a: Vec3, b: Vec3, wide: f32, high: f32, c: Cut) {
        let x = (b - a).normalize();
        let z = x.cross(Vec3::Y).normalize_or(Vec3::Z);
        let turn = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z));
        self.tilt(mat, (a + b) * 0.5, Vec3::new(a.distance(b), high, wide) * 0.5, turn, c);
    }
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
    pub fn key(&mut self, line: &str) {
        let _ = writeln!(self.part().keys, "{line}");
    }
}
