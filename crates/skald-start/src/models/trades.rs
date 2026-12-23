//! Was in einer kleinen Stadt gearbeitet wird: Hof, Mühle, Bäckerei, Holzplatz, Markt, Wirtshaus, Zollhaus.
use super::{
    parts::{ring, tube},
    town::site,
};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;
use std::f32::consts::FRAC_PI_2;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Bauernhof, 14 × 20 m: vorne die Scheune, dahinter Reihen von Korn
pub fn farm() -> RawMesh {
    site(|s| {
        s.put("stone", V(0.0, 0.12, -5.5), V(5.1, 0.16, 3.7));
        let mut b = s.moved(V(0.0, 0.0, -5.5));
        b.walls(5.0, 0.24, 2.9, 3.6);
        b.side(1).roof(3.6, 3.14, 3.2, 5.0);
        b.door(0.0, 3.6, 1.25);
        b.window(-3.0, 1.75, 3.6);
        b.window(3.0, 1.75, 3.6);
        b.chimney(-3.6, 1.0, 6.9);
        for k in 0..9 {
            let x = -5.6 + 1.4 * k as f32;
            for z in [1.0, 3.6, 6.2, 8.8] {
                let high = 0.42 + 0.05 * ((k * 7 + z as usize * 3) % 5) as f32;
                s.put("crop", V(x, high * 0.5, z), V(0.42, high * 0.5 + 0.1, 1.22));
            }
        }
        for x in [-6.7, 6.7] {
            for z in 0..5 {
                s.pole("timber", V(x, 0.0, -0.4 + 2.5 * z as f32), V(x, 1.1, -0.4 + 2.5 * z as f32), 0.06);
            }
            s.pole("timber", V(x, 0.9, -0.4), V(x, 0.9, 9.6), 0.045);
            s.pole("timber", V(x, 0.5, -0.4), V(x, 0.5, 9.6), 0.045);
        }
    })
}
/// Windmühle, 10 × 10 m, 10,6 m hoch. Die Flügel sind ein eigenes Modell, ihre Nabe sitzt bei (0, 8, −3)
pub fn mill() -> RawMesh {
    site(|s| {
        tube(s.m, "stone", V(0.0, 0.0, 0.0), V(0.0, 2.6, 0.0), 3.2, 2.95, 40);
        tube(s.m, "plaster", V(0.0, 2.58, 0.0), V(0.0, 7.9, 0.0), 2.9, 2.2, 40);
        for (y, r) in [(2.6, 2.98), (5.2, 2.58), (7.85, 2.24)] {
            ring(s.m, "timber", V(0.0, y, 0.0), Vec3::Y, r, 0.10, 40);
        }
        for k in 0..6 {
            // Schindelringe, jeder etwas kleiner
            let (y, r) = (7.9 + 0.46 * k as f32, 2.62 - 0.42 * k as f32);
            tube(s.m, "roof", V(0.0, y, 0.0), V(0.0, y + 0.56, 0.0), r, r - 0.50, 40);
        }
        s.pole("timber", V(0.0, 8.0, 0.0), V(0.0, 8.0, -3.0), 0.16);
        s.door(0.0, 3.08, 0.55);
        s.window(0.0, 4.4, 2.62);
        s.side(1).window(0.0, 6.2, 2.36);
        s.side(3).window(0.0, 6.2, 2.36);
    })
}
/// Flügel dazu, um die Nabe bei 0, drehen sich um z
pub fn sails() -> RawMesh {
    site(|s| {
        s.pole("timber", V(0.0, 0.0, 0.10), V(0.0, 0.0, -0.28), 0.24);
        for k in 0..4 {
            let turn = Mat3::from_rotation_z(k as f32 * FRAC_PI_2);
            s.tilt("timber", turn * V(0.0, 2.5, -0.1), V(0.08, 2.5, 0.06), turn);
            s.tilt("sail", turn * V(0.48, 3.0, -0.08), V(0.40, 1.9, 0.02), turn * Mat3::from_rotation_y(0.16));
            for y in 0..6 {
                s.tilt("timber", turn * V(0.45, 1.15 + 0.75 * y as f32, -0.12), V(0.45, 0.03, 0.03), turn);
            }
        }
    })
}
/// Bäckerei, 9 × 9 m: ein Haus mit dickem Ofen an der Seite, vorne die Theke
pub fn bakery() -> RawMesh {
    site(|s| {
        s.plinth(3.1, 3.5);
        s.walls(3.1, 0.24, 2.7, 3.5);
        s.roof(3.1, 2.94, 3.0, 3.5);
        s.door(1.55, 3.5, 0.50);
        s.put("window", V(-0.8, 1.75, -3.53), V(1.05, 0.55, 0.05));
        s.put("timber", V(-0.8, 1.12, -3.85), V(1.25, 0.05, 0.38));
        s.tilt("awning", V(-0.8, 2.62, -4.0), V(1.35, 0.03, 0.55), Mat3::from_rotation_x(-0.45));
        for k in 0..6 {
            let at = V(-1.75 + 0.38 * k as f32, 1.17, -3.9);
            tube(s.m, "bread", at, at + V(0.0, 0.13, 0.0), 0.15, 0.09, 14);
        }
        s.window(0.0, 3.8, 3.5);
        s.put("stone", V(3.55, 1.1, 1.0), V(0.60, 1.2, 1.1));
        s.chimney(3.6, 1.0, 5.6);
        s.sign(0.55, 3.15, 3.5);
    })
}
/// Holzplatz, 10 × 10 m: offener Schuppen, Stämme, Hackklotz
pub fn woodyard() -> RawMesh {
    site(|s| {
        for x in [-3.4, 3.4] {
            for z in [0.4, 3.8] {
                s.pole("timber", V(x, 0.0, z), V(x, 2.7, z), 0.12);
            }
        }
        s.moved(V(0.0, 0.0, 2.1)).side(1).tiles(2.0, 2.6, 1.3, 3.7);
        for (row, n) in [(0, 7), (1, 6), (2, 5), (3, 4)] {
            for k in 0..n {
                let (y, z) = (0.24 + 0.41 * row as f32, 0.7 + 0.48 * k as f32 + 0.24 * row as f32);
                s.pole("log", V(-2.9, y, z), V(2.9, y, z), 0.235);
            }
        }
        for k in 0..4 {
            let (y, z) = (0.24 + 0.40 * (k / 3) as f32, -3.4 + 0.5 * (k % 3) as f32 + 0.25 * (k / 3) as f32);
            s.pole("log", V(0.4, y, z), V(3.9, y, z), 0.23);
        }
        tube(s.m, "log", V(-2.2, 0.0, -2.4), V(-2.2, 0.55, -2.4), 0.42, 0.40, 24);
        for k in 0..7 {
            let at = V(-3.5 + 0.33 * (k % 4) as f32, 0.12, -1.3 - 0.4 * (k / 4) as f32);
            s.tilt("log", at, V(0.10, 0.10, 0.26), Mat3::from_rotation_y(k as f32 * 1.3));
        }
    })
}
/// Markt, 12 × 12 m: vier Stände unter bunten Tüchern um einen Brunnen
pub fn market() -> RawMesh {
    site(|s| {
        for (k, (x, z)) in [(-3.5, -3.6), (3.5, -3.6), (-3.5, 3.4), (3.5, 3.4)].into_iter().enumerate() {
            let cloth = if k % 3 == 0 { "awning" } else { "sail" };
            let mut b = s.moved(V(x, 0.0, z));
            for (px, pz, h) in [(-1.7, -1.0, 2.2), (1.7, -1.0, 2.2), (-1.7, 1.0, 2.7), (1.7, 1.0, 2.7)] {
                b.pole("timber", V(px, 0.0, pz), V(px, h, pz), 0.06);
            }
            b.tilt(cloth, V(0.0, 2.48, 0.0), V(1.95, 0.02, 1.30), Mat3::from_rotation_x(-0.25));
            b.tilt(cloth, V(0.0, 2.04, -1.25), V(1.95, 0.14, 0.015), Mat3::IDENTITY);
            b.put("timber", V(0.0, 0.86, -0.55), V(1.6, 0.05, 0.48));
            for px in [-1.4, 1.4] {
                b.put("timber", V(px, 0.42, -0.55), V(0.06, 0.42, 0.40));
            }
            for i in 0..5 {
                let at = V(-1.2 + 0.6 * i as f32, 1.0, -0.55);
                b.put("timber", at, V(0.24, 0.10, 0.34));
                b.put(["bread", "crop", "log"][(i + k) % 3], at + V(0.0, 0.08, 0.0), V(0.20, 0.09, 0.30));
            }
        }
        tube(s.m, "stone", V(0.0, 0.0, 0.0), V(0.0, 0.85, 0.0), 1.0, 0.95, 32);
        ring(s.m, "stone", V(0.0, 0.88, 0.0), Vec3::Y, 0.90, 0.12, 32);
        for x in [-0.85, 0.85] {
            s.pole("timber", V(x, 0.8, 0.0), V(x, 2.4, 0.0), 0.07);
        }
        s.tiles(0.95, 2.3, 0.8, 0.7);
        s.pole("timber", V(-0.95, 1.9, 0.0), V(0.95, 1.9, 0.0), 0.09);
    })
}
/// Wirtshaus, 10 × 11 m: breit, zwei Stockwerke, Tische vor der Tür
pub fn tavern() -> RawMesh {
    site(|s| {
        let mut b = s.moved(V(0.0, 0.0, 1.2));
        b.plinth(4.4, 3.5);
        b.walls(4.4, 0.24, 2.7, 3.5);
        b.walls(4.4, 2.94, 2.5, 3.5);
        b.side(1).roof(3.5, 5.44, 3.0, 4.4);
        b.door(0.0, 3.5, 0.62);
        for x in [-2.95, -1.45, 1.45, 2.95] {
            b.window(x, 4.3, 3.5);
            b.side(2).window(x, 4.3, 3.5);
        }
        for x in [-2.95, 2.95] {
            b.window(x, 1.7, 3.5);
        }
        b.chimney(-3.2, 1.0, 9.0);
        b.sign(1.15, 3.0, 3.5);
        for x in [-2.7, 2.7] {
            s.put("timber", V(x, 0.76, -4.1), V(0.85, 0.04, 0.38));
            s.put("timber", V(x, 0.38, -4.1), V(0.60, 0.36, 0.05));
            for z in [-4.75, -3.45] {
                s.put("timber", V(x, 0.44, z), V(0.85, 0.04, 0.15));
                s.put("timber", V(x, 0.21, z), V(0.60, 0.21, 0.04));
            }
        }
        for (x, z) in [(4.1, -3.2), (4.3, -4.0)] {
            tube(s.m, "timber", V(x, 0.0, z), V(x, 0.95, z), 0.33, 0.33, 24);
            ring(s.m, "stone", V(x, 0.24, z), Vec3::Y, 0.335, 0.018, 24);
            ring(s.m, "stone", V(x, 0.70, z), Vec3::Y, 0.335, 0.018, 24);
        }
    })
}
/// Zollhaus, 8 × 7 m: ein kurzer Turm mit Fahne. Hier kommen Leute und Waren an
pub fn tollhouse() -> RawMesh {
    site(|s| {
        s.put("stone", V(0.0, 1.9, 0.0), V(2.2, 1.9, 2.2));
        s.put("stone", V(0.0, 3.85, 0.0), V(2.4, 0.12, 2.4));
        s.walls(2.35, 3.95, 2.3, 2.35);
        s.roof(2.35, 6.25, 2.6, 2.35);
        s.door(0.0, 2.2, 0.60);
        for k in 0..4 {
            s.side(k).window(0.0, 5.1, 2.35);
        }
        s.pole("timber", V(0.0, 8.8, 0.0), V(0.0, 11.2, 0.0), 0.05);
        s.put("awning", V(0.72, 10.7, 0.0), V(0.68, 0.40, 0.012));
    })
}
