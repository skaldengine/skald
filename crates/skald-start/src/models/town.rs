//! Häuser einer kleinen Stadt: Sockel, Fachwerk, Schindeldach. Alle stehen auf 0 und sehen mit ihrer Front nach −z,
//! zur Straße. Unter ihrem Grundriss bleibt Platz bis zu den Maßen in `[building.…] size`.
use super::{
    mesh::{grid, vert},
    parts::{tube, turned, wind},
};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;
use std::f32::consts::FRAC_PI_2;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Baustelle: legt alles gedreht und verschoben ab
pub struct Site<'a> {
    pub m: &'a mut RawMesh,
    turn: Mat3,
    at: Vec3,
}
impl Site<'_> {
    /// Dieselbe Baustelle, um `k` Viertel gedreht
    pub fn side(&mut self, k: usize) -> Site<'_> {
        Site { turn: self.turn * Mat3::from_rotation_y(k as f32 * FRAC_PI_2), at: self.at, m: &mut *self.m }
    }
    /// und um `by` verschoben
    pub fn moved(&mut self, by: Vec3) -> Site<'_> {
        Site { turn: self.turn, at: self.at + self.turn * by, m: &mut *self.m }
    }
    pub fn put(&mut self, mat: &str, at: Vec3, half: Vec3) {
        self.tilt(mat, at, half, Mat3::IDENTITY);
    }
    pub fn tilt(&mut self, mat: &str, at: Vec3, half: Vec3, tilt: Mat3) {
        turned(self.m, mat, self.at + self.turn * at, half, 0.02, self.turn * tilt);
    }
    pub fn pole(&mut self, mat: &str, a: Vec3, b: Vec3, r: f32) {
        tube(self.m, mat, self.at + self.turn * a, self.at + self.turn * b, r, r, 14);
    }
    /// Vier Wände mit Fachwerk: halbe Breite, Höhe des Bodens, Höhe, halbe Tiefe
    pub fn walls(&mut self, hx: f32, y: f32, h: f32, hz: f32) {
        self.put("plaster", V(0.0, y + h * 0.5, 0.0), V(hx, h * 0.5, hz));
        for k in 0..4 {
            let (w, d) = if k % 2 == 0 { (hx, hz) } else { (hz, hx) };
            let mut s = self.side(k);
            for at in [y + 0.09, y + h - 0.09] {
                s.put("timber", V(0.0, at, -d), V(w + 0.07, 0.10, 0.07));
            }
            let n = (2.0 * w / 1.5).round().max(1.0) as usize;
            let bay = 2.0 * w / n as f32;
            for i in 0..=n {
                s.put("timber", V(-w + bay * i as f32, y + h * 0.5, -d), V(0.09, h * 0.5 - 0.02, 0.06));
            }
            // Streben in den Feldern an den Ecken, unten nach außen
            for e in [-1.0, 1.0] {
                let lean = Mat3::from_rotation_z(e * (bay * 0.8).atan2(h));
                let at = V(e * (w - bay * 0.5), y + h * 0.5, -d);
                s.tilt("timber", at, V(0.07, (bay * 0.8).hypot(h) * 0.5 - 0.10, 0.045), lean);
            }
        }
    }
    /// Satteldach, First entlang z. Giebel vorne und hinten mit Putz und Balken
    pub fn roof(&mut self, hx: f32, y: f32, rise: f32, hz: f32) {
        for s in [-1.0, 1.0] {
            let (turn, to) = (self.turn, self.at);
            let from = grid(self.m, "plaster", 1, 1, false, |u, v| {
                let p = V((u * 2.0 - 1.0) * hx * (1.0 - v), y + rise * v, hz * s);
                vert(to + turn * p, turn * V(0.0, 0.0, s), [1.0, 0.0, 0.5, 0.0])
            });
            wind(self.m, from);
            self.put("timber", V(0.0, y + rise * 0.48, hz * s), V(0.09, rise * 0.48, 0.05));
            self.put("timber", V(0.0, y + rise * 0.45, hz * s), V(hx * 0.52, 0.08, 0.05));
        }
        self.tiles(hx, y, rise, hz);
    }
    /// Nur das Dach, ohne Giebel
    pub fn tiles(&mut self, hx: f32, y: f32, rise: f32, hz: f32) {
        let (a, over) = (rise.atan2(hx), 0.5);
        let long = hx.hypot(rise) + over;
        let rows = (long / 0.5).round();
        let step = long / rows;
        for s in [-1.0, 1.0] {
            let slope = Mat3::from_rotation_z(-s * a);
            let on = |t: f32, up: f32| V(0.0, y + rise, 0.0) + slope * V(s * t, up, 0.0);
            self.tilt("timber", on(long * 0.5, 0.02), V(long * 0.5 - 0.05, 0.03, hz + over - 0.06), slope);
            // Reihen von Schindeln, jede liegt auf der unter ihr
            let lifted = Mat3::from_rotation_z(-s * (a - 0.07));
            for k in 0..rows as usize {
                let at = on((k as f32 + 0.5) * step, 0.10);
                self.tilt("roof", at, V(step * 0.5 + 0.07, 0.035, hz + over), lifted);
            }
            for e in [-1.0, 1.0] {
                let at = on(long * 0.5, 0.03) + V(0.0, 0.0, e * (hz + over - 0.02));
                self.tilt("timber", at, V(long * 0.5, 0.10, 0.04), slope);
            }
        }
        self.pole("roof", V(0.0, y + rise + 0.10, -hz - over), V(0.0, y + rise + 0.10, hz + over), 0.12);
    }
    /// Fenster in der Wand bei z = −d, mit Läden
    pub fn window(&mut self, x: f32, y: f32, d: f32) {
        self.put("window", V(x, y, -d - 0.03), V(0.36, 0.46, 0.05));
        for s in [-1.0, 1.0] {
            self.put("timber", V(x + 0.40 * s, y, -d - 0.04), V(0.05, 0.54, 0.07));
            self.put("timber", V(x, y + 0.50 * s, -d - 0.04), V(0.45, 0.05, 0.07));
            self.put("shutter", V(x + 0.66 * s, y, -d - 0.09), V(0.20, 0.50, 0.025));
        }
        self.put("timber", V(x, y, -d - 0.07), V(0.025, 0.46, 0.03));
    }
    pub fn door(&mut self, x: f32, d: f32, half: f32) {
        self.put("shutter", V(x, 1.22, -d - 0.05), V(half, 0.98, 0.05));
        for s in [-1.0, 1.0] {
            self.put("timber", V(x + (half + 0.07) * s, 1.24, -d - 0.06), V(0.08, 1.02, 0.09));
        }
        self.put("timber", V(x, 2.28, -d - 0.07), V(half + 0.22, 0.09, 0.11));
        self.put("stone", V(x, 0.10, -d - 0.42), V(half + 0.2, 0.12, 0.40));
    }
    pub fn chimney(&mut self, x: f32, z: f32, top: f32) {
        self.put("stone", V(x, top * 0.5, z), V(0.34, top * 0.5, 0.34));
        self.put("stone", V(x, top, z), V(0.42, 0.09, 0.42));
    }
    pub fn plinth(&mut self, hx: f32, hz: f32) {
        self.put("stone", V(0.0, 0.12, 0.0), V(hx + 0.10, 0.16, hz + 0.10));
    }
    /// Schild an einem Ausleger über der Tür
    pub fn sign(&mut self, x: f32, y: f32, d: f32) {
        self.pole("timber", V(x, y, -d), V(x, y, -d - 1.0), 0.04);
        self.put("shutter", V(x, y - 0.45, -d - 0.62), V(0.03, 0.30, 0.30));
    }
}
pub fn site(f: impl Fn(&mut Site)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut Site { m: &mut m, turn: Mat3::IDENTITY, at: Vec3::ZERO });
    m
}
/// Wohnhäuser, 8 × 9 m: niedrig mit Giebel zur Straße, hoch mit Traufe zur Straße, hoch mit vorgebautem Stock
pub fn cottage(k: usize) -> RawMesh {
    site(|s| match k {
        0 => {
            s.plinth(3.1, 3.7);
            s.walls(3.1, 0.24, 2.7, 3.7);
            s.roof(3.1, 2.94, 3.3, 3.7);
            s.door(-1.55, 3.7, 0.50);
            s.window(0.75, 1.65, 3.7);
            s.window(0.0, 3.75, 3.7);
            s.side(1).window(0.0, 1.65, 3.1);
            s.side(3).window(0.0, 1.65, 3.1);
            s.side(2).window(0.8, 1.65, 3.7);
            s.chimney(1.3, 1.2, 6.5);
        }
        1 => {
            s.plinth(3.4, 3.2);
            s.walls(3.4, 0.24, 2.6, 3.2);
            s.walls(3.4, 2.84, 2.4, 3.2);
            s.side(1).roof(3.2, 5.24, 2.7, 3.4);
            s.door(0.75, 3.2, 0.50);
            for (x, y) in [(-1.6, 1.65), (-1.6, 4.1), (0.75, 4.1)] {
                s.window(x, y, 3.2);
                s.side(2).window(x, y, 3.2);
            }
            s.side(1).window(0.0, 4.1, 3.4);
            s.chimney(-2.2, 0.9, 8.4);
        }
        _ => {
            s.plinth(2.9, 3.5);
            s.walls(2.9, 0.24, 2.6, 3.5);
            s.walls(3.15, 2.84, 2.4, 3.8);
            s.roof(3.15, 5.24, 3.2, 3.8);
            s.door(1.45, 3.5, 0.50);
            s.window(-0.75, 1.65, 3.5);
            for x in [-1.05, 1.05] {
                s.window(x, 4.1, 3.8);
                s.side(2).window(x, 4.1, 3.8);
            }
            s.window(0.0, 6.0, 3.8);
            s.side(1).window(0.0, 4.1, 3.15);
            s.side(3).window(0.0, 4.1, 3.15);
            s.chimney(1.2, 1.4, 8.9);
        }
    })
}
