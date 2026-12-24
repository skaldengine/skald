//! Fabrik, was in Linien steht und was darauf liegt: Bänder, Greifer, Schienen, Rohre, Masten, Wagen und Waren. Ein
//! Feld ist 1 m groß, vorn ist −z. Biegungen führen von links nach vorn.
use super::{
    mesh::{grid, vert},
    parts::{ring, slab, tube, turned, wind},
    solid::cube,
};
use glam::{Mat3, Vec3};
use skald_asset::{RawMesh, make::fbm3};
use std::f32::consts::FRAC_PI_2;

pub const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
/// Oberkante eines Bandes
const TOP: f32 = 0.30;

pub fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
/// Zwei gelbe Striche, die nach vorn zeigen
fn arrow(m: &mut RawMesh, at: Vec3, turn: f32) {
    let all = Mat3::from_rotation_y(turn);
    for s in [-1.0, 1.0] {
        let lean = all * Mat3::from_rotation_y(s * -0.85);
        turned(m, "yellow", at + all * V(0.075 * s, 0.0, 0.0), V(0.11, 0.004, 0.018), 0.003, lean);
    }
}
fn legs(m: &mut RawMesh) {
    for s in [-1.0, 1.0] {
        slab(m, "steel", V(0.40 * s, 0.10, 0.0), V(0.03, 0.10, 0.03), 0.006);
        slab(m, "steel", V(0.40 * s, 0.012, 0.0), V(0.055, 0.012, 0.055), 0.004);
    }
    slab(m, "steel", V(0.0, 0.14, 0.0), V(0.38, 0.018, 0.018), 0.005);
}
pub fn belt() -> RawMesh {
    mesh(|m| {
        slab(m, "rubber", V(0.0, TOP - 0.02, 0.0), V(0.385, 0.02, 0.499), 0.006);
        for s in [-1.0, 1.0] {
            slab(m, "paint", V(0.425 * s, TOP - 0.045, 0.0), V(0.035, 0.075, 0.499), 0.010);
        }
        for z in [-0.33, 0.0, 0.33] {
            tube(m, "steel", V(-0.39, TOP - 0.075, z), V(0.39, TOP - 0.075, z), 0.03, 0.03, 10);
        }
        arrow(m, V(0.0, TOP + 0.001, 0.0), 0.0);
        legs(m);
    })
}
/// Punkt auf einem Viertelbogen um die linke vordere Ecke: `t` von 0 (links) bis 1 (vorn)
fn bow(r: f32, t: f32, y: f32) -> Vec3 {
    let (s, c) = (t * FRAC_PI_2).sin_cos();
    V(-0.5 + s * r, y, -0.5 + c * r)
}
/// Leiste auf demselben Bogen aus kurzen Stücken
fn bent(m: &mut RawMesh, mat: &str, r: f32, y: f32, half: (f32, f32), n: usize) {
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let long = r * FRAC_PI_2 / n as f32 * 0.5 + half.0 * 0.25;
        turned(m, mat, bow(r, t, y), V(long, half.1, half.0), 0.006, Mat3::from_rotation_y(t * FRAC_PI_2));
    }
}
pub fn belt_curve() -> RawMesh {
    mesh(|m| {
        for (y, up) in [(TOP, 1.0), (TOP - 0.04, -1.0)] {
            let from = grid(m, "rubber", 12, 2, false, |u, v| {
                vert(bow(0.115 + 0.77 * v, u, y), V(0.0, up, 0.0), [1.0, 0.0, 0.5, 0.0])
            });
            wind(m, from);
        }
        bent(m, "paint", 0.925, TOP - 0.045, (0.035, 0.075), 8);
        bent(m, "paint", 0.075, TOP - 0.045, (0.035, 0.075), 3);
        arrow(m, bow(0.5, 0.5, TOP + 0.001), std::f32::consts::FRAC_PI_4 * -1.0);
        slab(m, "steel", bow(0.90, 0.5, 0.11), V(0.03, 0.11, 0.03), 0.006);
        slab(m, "steel", bow(0.10, 0.5, 0.11), V(0.03, 0.11, 0.03), 0.006);
    })
}
/// Weiche: eine Drehscheibe unter einem Bügel
pub fn splitter() -> RawMesh {
    mesh(|m| {
        slab(m, "paint", V(0.0, 0.13, 0.0), V(0.49, 0.13, 0.49), 0.02);
        tube(m, "rubber", V(0.0, 0.24, 0.0), V(0.0, TOP, 0.0), 0.40, 0.40, 28);
        ring(m, "steel", V(0.0, TOP - 0.01, 0.0), Vec3::Y, 0.42, 0.018, 28);
        for (x, z) in [(-0.44, -0.44), (0.44, -0.44), (-0.44, 0.44), (0.44, 0.44)] {
            slab(m, "steel", V(x, 0.42, z), V(0.03, 0.18, 0.03), 0.008);
        }
        slab(m, "yellow", V(0.0, 0.63, 0.0), V(0.47, 0.035, 0.47), 0.014);
        for (x, z, turn) in [(0.0, -0.25, 0.0), (-0.25, 0.0, FRAC_PI_2), (0.25, 0.0, -FRAC_PI_2)] {
            for s in [-1.0, 1.0] {
                let all = Mat3::from_rotation_y(turn);
                let lean = all * Mat3::from_rotation_y(s * -0.85);
                turned(m, "seam", V(x, 0.667, z) + all * V(0.05 * s, 0.0, 0.0), V(0.08, 0.004, 0.02), 0.003, lean);
            }
        }
    })
}
/// Einfahrt eines Tunnels: hinten Band, vorn eine Haube
pub fn tunnel() -> RawMesh {
    mesh(|m| {
        let down = Mat3::from_rotation_x(0.42);
        turned(m, "rubber", V(0.0, TOP - 0.12, 0.10), V(0.385, 0.02, 0.44), 0.006, down);
        for s in [-1.0, 1.0] {
            slab(m, "paint", V(0.445 * s, 0.17, 0.25), V(0.04, 0.17, 0.25), 0.012);
            slab(m, "paint", V(0.445 * s, 0.34, -0.25), V(0.045, 0.34, 0.25), 0.012);
        }
        slab(m, "paint", V(0.0, 0.66, -0.25), V(0.47, 0.04, 0.25), 0.014);
        slab(m, "paint", V(0.0, 0.34, -0.475), V(0.47, 0.34, 0.02), 0.008);
        slab(m, "seam", V(0.0, 0.32, -0.43), V(0.40, 0.31, 0.02), 0.004);
        slab(m, "yellow", V(0.0, 0.66, 0.005), V(0.475, 0.045, 0.018), 0.006);
    })
}
pub fn grabber_base() -> RawMesh {
    mesh(|m| {
        slab(m, "steel", V(0.0, 0.03, 0.0), V(0.34, 0.03, 0.34), 0.012);
        tube(m, "steel", V(0.0, 0.05, 0.0), V(0.0, 0.40, 0.0), 0.20, 0.15, 20);
        ring(m, "seam", V(0.0, 0.40, 0.0), Vec3::Y, 0.15, 0.02, 20);
    })
}
/// Was sich auf dem Sockel dreht, ein Meter weit nach vorn
pub fn grabber() -> RawMesh {
    mesh(|m| {
        tube(m, "yellow", V(0.0, 0.41, 0.0), V(0.0, 0.54, 0.0), 0.17, 0.15, 20);
        let (a, b, c) = (V(0.0, 0.52, 0.02), V(0.0, 1.02, -0.36), V(0.0, 0.66, -1.0));
        tube(m, "yellow", a, b, 0.055, 0.045, 12);
        tube(m, "yellow", b, c, 0.042, 0.032, 12);
        for p in [a, b] {
            tube(m, "steel", p - Vec3::X * 0.085, p + Vec3::X * 0.085, 0.06, 0.06, 14);
        }
        tube(m, "steel", V(0.0, 0.70, -1.0), V(0.0, 0.58, -1.0), 0.045, 0.06, 12);
        for s in [-1.0, 1.0] {
            let lean = Mat3::from_rotation_z(s * 0.22);
            turned(m, "steel", V(0.105 * s, 0.50, -1.0), V(0.012, 0.10, 0.035), 0.005, lean);
        }
    })
}
pub fn railway() -> RawMesh {
    mesh(|m| {
        slab(m, "gravel", V(0.0, 0.02, 0.0), V(0.49, 0.04, 0.499), 0.02);
        for z in [-0.25, 0.25] {
            slab(m, "timber", V(0.0, 0.075, z), V(0.43, 0.03, 0.09), 0.012);
        }
        for s in [-1.0, 1.0] {
            slab(m, "steel", V(0.29 * s, 0.135, 0.0), V(0.022, 0.035, 0.499), 0.006);
        }
    })
}
pub fn railway_curve() -> RawMesh {
    mesh(|m| {
        for (y, up) in [(0.055, 1.0), (0.0, -1.0)] {
            let from = grid(m, "gravel", 12, 2, false, |u, v| {
                vert(bow(0.02 + 0.97 * v, u, y), V(0.0, up, 0.0), [1.0, 0.0, 0.5, 0.0])
            });
            wind(m, from);
        }
        for t in [0.2, 0.5, 0.8] {
            let turn = Mat3::from_rotation_y(t * FRAC_PI_2);
            turned(m, "timber", bow(0.52, t, 0.075), V(0.075, 0.03, 0.40), 0.012, turn);
        }
        bent(m, "steel", 0.21, 0.135, (0.022, 0.035), 4);
        bent(m, "steel", 0.79, 0.135, (0.022, 0.035), 8);
    })
}
/// Offener Wagen. Seine Ladung liegt auf 0,42 m
pub fn wagon() -> RawMesh {
    mesh(|m| {
        slab(m, "steel", V(0.0, 0.32, 0.0), V(0.30, 0.04, 0.46), 0.012);
        slab(m, "paint", V(0.0, 0.385, 0.0), V(0.37, 0.025, 0.44), 0.010);
        for s in [-1.0, 1.0] {
            slab(m, "paint", V(0.37 * s, 0.56, 0.0), V(0.025, 0.19, 0.45), 0.010);
            slab(m, "paint", V(0.0, 0.56, 0.44 * s), V(0.35, 0.19, 0.022), 0.010);
            slab(m, "yellow", V(0.0, 0.745, 0.445 * s), V(0.40, 0.016, 0.03), 0.006);
            slab(m, "yellow", V(0.375 * s, 0.745, 0.0), V(0.03, 0.016, 0.42), 0.006);
            for z in [-0.28, 0.28] {
                tube(m, "seam", V(0.255 * s, 0.265, z), V(0.325 * s, 0.265, z), 0.095, 0.095, 18);
            }
        }
        tube(m, "seam", V(0.0, 0.30, -0.44), V(0.0, 0.30, -0.50), 0.04, 0.05, 12);
        tube(m, "seam", V(0.0, 0.30, 0.44), V(0.0, 0.30, 0.50), 0.04, 0.05, 12);
    })
}
pub fn conduit() -> RawMesh {
    mesh(|m| {
        tube(m, "pipe", V(0.0, 0.13, 0.0), V(0.0, 0.47, 0.0), 0.165, 0.165, 20);
        ring(m, "steel", V(0.0, 0.47, 0.0), Vec3::Y, 0.10, 0.022, 20);
        slab(m, "steel", V(0.0, 0.065, 0.0), V(0.09, 0.065, 0.09), 0.01);
    })
}
/// Stutzen bis zum Rand des Feldes
pub fn conduit_arm() -> RawMesh {
    mesh(|m| {
        tube(m, "pipe", V(0.0, 0.30, -0.10), V(0.0, 0.30, -0.50), 0.115, 0.115, 18);
        ring(m, "steel", V(0.0, 0.30, -0.47), Vec3::Z, 0.125, 0.026, 18);
    })
}
/// Leitungsmast, die Leitung hängt auf 3,6 m
pub fn pylon() -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 0.06, 0.0), V(0.17, 0.10, 0.17), 0.02);
        tube(m, "timber", V(0.0, 0.10, 0.0), V(0.0, 3.72, 0.0), 0.085, 0.06, 14);
        slab(m, "timber", V(0.0, 3.40, 0.0), V(0.42, 0.045, 0.045), 0.012);
        for x in [-0.36, 0.0, 0.36] {
            let foot = if x == 0.0 { 3.72 } else { 3.44 };
            tube(m, "seam", V(x, foot, 0.0), V(x, foot + 0.10, 0.0), 0.035, 0.025, 10);
        }
    })
}
/// Ein Meter Leitung nach vorn
pub fn cord() -> RawMesh {
    mesh(|m| tube(m, "seam", V(0.0, 0.0, 0.0), V(0.0, 0.0, -1.0), 0.012, 0.012, 6))
}

/// Ein Brocken, 18 cm groß, liegt auf 0
fn lump(mat: &str, seed: u32) -> RawMesh {
    mesh(|m| {
        cube(m, mat, 3, |c| {
            let d = c.normalize();
            let r = 0.088 * (1.0 + 0.55 * fbm3(d * 1.7 + seed as f32 * 5.3, 3, seed));
            vert(d * r * V(1.0, 0.8, 1.0) + Vec3::Y * 0.066, d, [1.0, 0.0, 0.5, 0.4])
        })
    })
}
pub fn ore_iron() -> RawMesh {
    lump("iron_ore", 3)
}
pub fn ore_copper() -> RawMesh {
    lump("copper_ore", 8)
}
pub fn ore_coal() -> RawMesh {
    lump("coal", 13)
}
fn sheet(mat: &str) -> RawMesh {
    mesh(|m| {
        for (k, y) in [0.014, 0.043].into_iter().enumerate() {
            let turn = Mat3::from_rotation_y(0.12 * k as f32 - 0.05);
            turned(m, mat, V(0.0, y, 0.0), V(0.105, 0.013, 0.085), 0.005, turn);
        }
    })
}
pub fn sheet_iron() -> RawMesh {
    sheet("iron")
}
pub fn sheet_copper() -> RawMesh {
    sheet("copper")
}
pub fn cog() -> RawMesh {
    mesh(|m| {
        tube(m, "iron", V(0.0, 0.0, 0.0), V(0.0, 0.045, 0.0), 0.078, 0.078, 16);
        tube(m, "seam", V(0.0, 0.0, 0.0), V(0.0, 0.06, 0.0), 0.028, 0.028, 10);
        for k in 0..4 {
            let turn = Mat3::from_rotation_y(k as f32 * FRAC_PI_2 * 0.5);
            turned(m, "iron", V(0.0, 0.022, 0.0), V(0.105, 0.020, 0.018), 0.004, turn);
        }
    })
}
pub fn coil() -> RawMesh {
    mesh(|m| {
        tube(m, "copper", V(-0.055, 0.075, 0.0), V(0.055, 0.075, 0.0), 0.062, 0.062, 16);
        for s in [-1.0, 1.0] {
            tube(m, "timber", V(0.055 * s, 0.075, 0.0), V(0.075 * s, 0.075, 0.0), 0.078, 0.078, 16);
        }
    })
}
pub fn chip() -> RawMesh {
    mesh(|m| {
        slab(m, "board", V(0.0, 0.02, 0.0), V(0.10, 0.010, 0.08), 0.003);
        slab(m, "seam", V(-0.02, 0.040, 0.01), V(0.04, 0.012, 0.035), 0.004);
        slab(m, "copper", V(0.065, 0.037, 0.0), V(0.012, 0.010, 0.05), 0.003);
    })
}
