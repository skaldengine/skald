//! Fabrik, was seinen eigenen Platz braucht: Maschinen, Haltestellen, Verladung, Strom. Alle stehen auf 0, vorn ist −z.
//! `lit` leuchtet nur, solange die Maschine arbeitet.
use super::lanes::{V, mesh};
use super::parts::{ring, slab, tube, turned};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;
use std::f32::consts::FRAC_PI_2;

const CORNERS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];

/// Dasselbe an allen vier Seiten
fn sides(mut f: impl FnMut(Mat3)) {
    (0..4).for_each(|k| f(Mat3::from_rotation_y(k as f32 * FRAC_PI_2)));
}
/// Bohrer auf vier Beinen, 2 × 2 m
pub fn digger() -> RawMesh {
    mesh(|m| {
        for (x, z) in CORNERS {
            slab(m, "steel", V(0.82 * x, 0.05, 0.82 * z), V(0.15, 0.05, 0.15), 0.015);
            tube(m, "paint", V(0.82 * x, 0.08, 0.82 * z), V(0.52 * x, 1.45, 0.52 * z), 0.075, 0.065, 12);
        }
        slab(m, "paint", V(0.0, 1.48, 0.0), V(0.66, 0.09, 0.66), 0.03);
        slab(m, "steel", V(0.0, 0.62, 0.0), V(0.60, 0.04, 0.60), 0.012);
        // Das Gestänge: ein Kegel, darüber Windungen
        tube(m, "steel", V(0.0, 0.0, 0.0), V(0.0, 0.40, 0.0), 0.03, 0.30, 24);
        tube(m, "steel", V(0.0, 0.40, 0.0), V(0.0, 1.45, 0.0), 0.13, 0.13, 18);
        for k in 0..4 {
            ring(m, "seam", V(0.0, 0.46 + 0.22 * k as f32, 0.0), V(0.12, 1.0, 0.0), 0.17, 0.028, 22);
        }
        tube(m, "yellow", V(0.0, 1.56, 0.0), V(0.0, 2.02, 0.0), 0.36, 0.32, 26);
        tube(m, "steel", V(0.0, 2.02, 0.0), V(0.0, 2.10, 0.0), 0.20, 0.16, 20);
        slab(m, "paint", V(0.40, 1.74, 0.36), V(0.16, 0.17, 0.14), 0.03);
        slab(m, "lit", V(0.40, 1.80, 0.215), V(0.09, 0.05, 0.008), 0.003);
    })
}
/// Schmelzofen, 2 × 2 m. Vorn und hinten glüht er
pub fn furnace() -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 0.08, 0.0), V(0.96, 0.08, 0.96), 0.02);
        slab(m, "brick", V(0.0, 0.76, 0.0), V(0.84, 0.62, 0.84), 0.05);
        slab(m, "brick", V(0.0, 1.52, 0.0), V(0.62, 0.18, 0.62), 0.05);
        for y in [0.30, 1.22] {
            slab(m, "steel", V(0.0, y, 0.0), V(0.865, 0.05, 0.865), 0.012);
        }
        for s in [-1.0, 1.0] {
            slab(m, "steel", V(0.0, 0.72, 0.85 * s), V(0.40, 0.29, 0.03), 0.012);
            slab(m, "lit", V(0.0, 0.70, 0.875 * s), V(0.30, 0.19, 0.012), 0.006);
            for x in [-0.15, 0.0, 0.15] {
                slab(m, "seam", V(x, 0.70, 0.893 * s), V(0.016, 0.21, 0.012), 0.004);
            }
        }
        tube(m, "brick", V(0.30, 1.62, 0.30), V(0.30, 3.00, 0.30), 0.24, 0.18, 22);
        ring(m, "steel", V(0.30, 3.00, 0.30), Vec3::Y, 0.19, 0.035, 22);
    })
}
/// Montagehalle, 3 × 3 m, mit Fenstern an allen Seiten
pub fn fitter() -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 0.07, 0.0), V(1.46, 0.07, 1.46), 0.02);
        slab(m, "steel", V(0.0, 0.92, 0.0), V(1.27, 0.78, 1.27), 0.04);
        for (x, z) in CORNERS {
            slab(m, "paint", V(1.24 * x, 0.94, 1.24 * z), V(0.13, 0.82, 0.13), 0.03);
        }
        sides(|t| {
            let m = &mut *m;
            turned(m, "paint", t * V(0.0, 0.34, -1.28), V(1.14, 0.20, 0.05), 0.02, t);
            turned(m, "paint", t * V(0.0, 1.60, -1.28), V(1.14, 0.12, 0.05), 0.02, t);
            for x in [-0.72, 0.0, 0.72] {
                turned(m, "lit", t * V(x, 1.00, -1.275), V(0.29, 0.34, 0.012), 0.006, t);
            }
        });
        slab(m, "paint", V(0.0, 1.78, 0.0), V(1.36, 0.08, 1.36), 0.03);
        tube(m, "steel", V(-0.45, 1.84, -0.35), V(-0.45, 2.02, -0.35), 0.44, 0.42, 30);
        for k in 0..4 {
            let t = Mat3::from_rotation_y(k as f32 * FRAC_PI_2 * 0.5);
            turned(m, "yellow", V(-0.45, 2.06, -0.35), V(0.50, 0.035, 0.07), 0.012, t);
        }
        tube(m, "yellow", V(-0.45, 2.02, -0.35), V(-0.45, 2.11, -0.35), 0.31, 0.30, 26);
        for z in [0.25, 0.75] {
            slab(m, "steel", V(0.55, 1.97, z), V(0.46, 0.13, 0.16), 0.02);
        }
    })
}
/// Dampfmaschine mit Kessel, 2 × 3 m
pub fn boiler() -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 0.08, 0.0), V(0.96, 0.08, 1.46), 0.02);
        tube(m, "paint", V(0.0, 0.92, -1.20), V(0.0, 0.92, 0.55), 0.66, 0.66, 36);
        for z in [-1.10, -0.55, 0.0, 0.45] {
            ring(m, "steel", V(0.0, 0.92, z), Vec3::Z, 0.665, 0.028, 36);
        }
        for z in [-0.85, 0.20] {
            slab(m, "steel", V(0.0, 0.26, z), V(0.60, 0.14, 0.09), 0.02);
        }
        slab(m, "steel", V(0.0, 0.62, -1.23), V(0.26, 0.19, 0.03), 0.012);
        slab(m, "lit", V(0.0, 0.62, -1.258), V(0.19, 0.12, 0.010), 0.005);
        tube(m, "steel", V(0.0, 1.50, -0.80), V(0.0, 2.85, -0.80), 0.19, 0.16, 20);
        ring(m, "seam", V(0.0, 2.85, -0.80), Vec3::Y, 0.17, 0.03, 20);
        // Hinten steht der Generator
        slab(m, "yellow", V(0.0, 0.62, 1.05), V(0.56, 0.46, 0.34), 0.05);
        tube(m, "steel", V(0.0, 0.92, 0.55), V(0.0, 0.92, 0.76), 0.16, 0.16, 18);
        slab(m, "lit", V(0.0, 0.86, 1.395), V(0.34, 0.06, 0.010), 0.004);
    })
}
/// Pumpe über einem Brunnen, 2 × 2 m
pub fn pump() -> RawMesh {
    mesh(|m| {
        tube(m, "concrete", V(0.0, 0.0, 0.0), V(0.0, 0.34, 0.0), 0.86, 0.82, 40);
        ring(m, "steel", V(0.0, 0.34, 0.0), Vec3::Y, 0.78, 0.045, 40);
        tube(m, "pipe", V(0.0, 0.30, 0.0), V(0.0, 1.15, 0.0), 0.24, 0.22, 24);
        tube(m, "paint", V(0.0, 1.10, 0.0), V(0.0, 1.62, 0.0), 0.34, 0.30, 26);
        sides(|t| {
            let m = &mut *m;
            tube(m, "pipe", t * V(0.0, 0.62, -0.18), t * V(0.0, 0.62, -0.62), 0.11, 0.11, 16);
            tube(m, "pipe", t * V(0.0, 0.66, -0.62), t * V(0.0, 0.20, -0.86), 0.11, 0.11, 16);
        });
        ring(m, "yellow", V(0.0, 1.70, 0.0), Vec3::Y, 0.22, 0.028, 28);
        slab(m, "lit", V(0.0, 1.36, -0.325), V(0.10, 0.05, 0.012), 0.004);
    })
}
/// Verladung, 3 × 3 m: Hier geht alles auf Lastwagen, die man nie sieht
pub fn dock() -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 0.09, 0.0), V(1.48, 0.09, 1.48), 0.02);
        slab(m, "paint", V(0.0, 1.20, 0.0), V(1.14, 0.98, 1.14), 0.03);
        sides(|t| {
            let m = &mut *m;
            // Eine Luke für ein Band
            turned(m, "steel", t * V(0.0, 0.52, -1.25), V(0.52, 0.34, 0.12), 0.02, t);
            turned(m, "seam", t * V(0.0, 0.48, -1.375), V(0.42, 0.24, 0.012), 0.004, t);
            for x in [-0.95, -0.57, 0.57, 0.95] {
                turned(m, "paint", t * V(x, 1.20, -1.15), V(0.06, 0.94, 0.03), 0.012, t);
            }
            turned(m, "lit", t * V(0.0, 1.72, -1.155), V(0.40, 0.12, 0.012), 0.005, t);
        });
        for (x, z) in CORNERS {
            slab(m, "yellow", V(1.16 * x, 1.20, 1.16 * z), V(0.07, 1.02, 0.07), 0.015);
        }
        slab(m, "yellow", V(0.0, 2.21, 0.0), V(1.22, 0.05, 1.22), 0.015);
    })
}
/// Haltestelle, 2 × 2 m. Zum Laden steht vorn ein hoher Trichter, zum Ausladen eine Rinne nach hinten
fn stop(loads: bool) -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 0.07, 0.0), V(0.97, 0.07, 0.97), 0.02);
        for (x, z) in CORNERS {
            slab(m, "yellow", V(0.80 * x, 0.72, 0.80 * z), V(0.055, 0.62, 0.055), 0.012);
        }
        let (high, turn) = if loads { (1.55, -0.55) } else { (0.80, 0.30) };
        slab(m, "paint", V(0.0, high, 0.12), V(0.84, 0.30, 0.74), 0.03);
        slab(m, "seam", V(0.0, high + 0.29, 0.12), V(0.76, 0.02, 0.66), 0.006);
        for s in [-1.0, 1.0] {
            slab(m, "paint", V(0.84 * s, high + 0.32, 0.12), V(0.03, 0.10, 0.76), 0.01);
        }
        // Die Rinne reicht über die Schiene davor, 1 m vor der Mitte
        let lean = Mat3::from_rotation_x(turn);
        turned(m, "steel", V(0.0, high - 0.36, -0.90), V(0.28, 0.02, 0.34), 0.006, lean);
        for s in [-1.0, 1.0] {
            turned(m, "steel", V(0.28 * s, high - 0.28, -0.90), V(0.015, 0.09, 0.34), 0.006, lean);
        }
        tube(m, "steel", V(0.72, high + 0.30, 0.70), V(0.72, high + 0.95, 0.70), 0.03, 0.03, 10);
        tube(m, "lamp", V(0.72, high + 0.95, 0.70), V(0.72, high + 1.10, 0.70), 0.07, 0.07, 16);
    })
}
pub fn stop_load() -> RawMesh {
    stop(true)
}
pub fn stop_unload() -> RawMesh {
    stop(false)
}
/// Umspanner, 2 × 2 m: der Anschluss an das Netz draußen
pub fn mains() -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 0.08, 0.0), V(0.96, 0.08, 0.96), 0.02);
        slab(m, "paint", V(0.0, 0.76, 0.0), V(0.62, 0.60, 0.50), 0.04);
        for k in 0..7 {
            let x = -0.51 + 0.17 * k as f32;
            for s in [-1.0, 1.0] {
                slab(m, "steel", V(x, 0.72, 0.62 * s), V(0.025, 0.46, 0.13), 0.008);
            }
        }
        for x in [-0.38, 0.0, 0.38] {
            tube(m, "steel", V(x, 1.34, 0.0), V(x, 1.92, 0.0), 0.035, 0.03, 12);
            for y in [1.42, 1.54, 1.66, 1.78] {
                ring(m, "seam", V(x, y, 0.0), Vec3::Y, 0.06, 0.028, 16);
            }
        }
        slab(m, "yellow", V(0.0, 0.90, -0.765), V(0.13, 0.13, 0.008), 0.003);
    })
}
/// Sonnenfeld, 3 × 3 m, nach Süden geneigt
pub fn panel() -> RawMesh {
    mesh(|m| {
        let lean = Mat3::from_rotation_x(0.42);
        let at = V(0.0, 1.02, 0.0);
        turned(m, "steel", at, V(1.40, 0.035, 1.40), 0.012, lean);
        for i in 0..4 {
            for k in 0..4 {
                let p = V(-1.02 + 0.68 * i as f32, 0.045, -1.02 + 0.68 * k as f32);
                turned(m, "cell", at + lean * p, V(0.325, 0.014, 0.325), 0.004, lean);
            }
        }
        for (x, z) in CORNERS {
            let top = at + lean * V(1.05 * x, -0.04, 0.95 * z);
            tube(m, "steel", top.with_y(0.0), top, 0.045, 0.045, 12);
            slab(m, "concrete", top.with_y(0.04), V(0.12, 0.05, 0.12), 0.015);
        }
    })
}
