//! Baukasten für Hallen: Boden, Wand, Tür, Treppe, Laufsteg, Knöpfe. Raster 4 m, Wände 4 m hoch.
use super::parts::{ring, slab, tube, turned};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
/// Boden 4 × 4 m aus vier Platten, Oberkante bei 0
pub fn floor() -> RawMesh {
    mesh(|m| {
        slab(m, "seam", V(0.0, -0.16, 0.0), V(2.0, 0.14, 2.0), 0.01);
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            slab(m, "concrete", V(x, -0.15, z), V(0.988, 0.15, 0.988), 0.014);
        }
    })
}
/// Wand 4 m breit und hoch, 0,3 m dick, steht auf z = 0
pub fn wall() -> RawMesh {
    mesh(|m| {
        slab(m, "seam", V(0.0, 2.0, 0.0), V(1.99, 1.99, 0.12), 0.01);
        for x in [-1.0, 1.0] {
            slab(m, "concrete", V(x, 0.62, 0.0), V(0.985, 0.60, 0.15), 0.016);
            slab(m, "concrete", V(x, 2.62, 0.0), V(0.985, 1.37, 0.15), 0.016);
            for (dx, y) in [(-0.7, 1.55), (0.7, 1.55), (-0.7, 3.7), (0.7, 3.7)] {
                for s in [-1.0, 1.0] {
                    tube(m, "seam", V(x + dx, y, 0.149 * s), V(x + dx, y, 0.153 * s), 0.028, 0.026, 14);
                }
            }
        }
        for s in [-1.0, 1.0] {
            slab(m, "steel", V(0.0, 0.09, 0.165 * s), V(2.0, 0.09, 0.018), 0.008);
        }
    })
}
/// Wand mit Durchgang, 1,8 m breit und 2,6 m hoch
pub fn gate() -> RawMesh {
    mesh(|m| {
        for s in [-1.0, 1.0] {
            slab(m, "concrete", V(1.46 * s, 1.35, 0.0), V(0.53, 1.35, 0.15), 0.016);
            slab(m, "steel", V(0.96 * s, 1.32, 0.0), V(0.06, 1.32, 0.21), 0.012);
        }
        slab(m, "concrete", V(0.0, 3.36, 0.0), V(1.99, 0.635, 0.15), 0.016);
        slab(m, "steel", V(0.0, 2.68, 0.0), V(1.02, 0.06, 0.21), 0.012);
        for s in [-1.0, 1.0] {
            slab(m, "lit", V(0.0, 2.68, 0.212 * s), V(0.7, 0.018, 0.006), 0.004);
        }
    })
}
/// Türblatt für `gate`, zwei Lagen mit Streifen
pub fn door() -> RawMesh {
    mesh(|m| {
        slab(m, "steel", V(0.0, 1.31, 0.0), V(0.92, 1.31, 0.05), 0.012);
        for y in [0.45, 1.31, 2.17] {
            slab(m, "paint", V(0.0, y, 0.0), V(0.84, 0.36, 0.072), 0.02);
        }
        for s in [-1.0, 1.0] {
            slab(m, "lit", V(0.0, 1.74, 0.066 * s), V(0.6, 0.014, 0.012), 0.004);
        }
    })
}
pub fn pillar() -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 2.0, 0.0), V(0.32, 2.0, 0.32), 0.035);
        slab(m, "steel", V(0.0, 0.14, 0.0), V(0.40, 0.14, 0.40), 0.02);
        slab(m, "steel", V(0.0, 3.88, 0.0), V(0.42, 0.12, 0.42), 0.02);
        for (x, z) in [(-0.34, -0.34), (0.34, -0.34), (-0.34, 0.34), (0.34, 0.34)] {
            tube(m, "seam", V(x, 0.28, z), V(x, 0.31, z), 0.03, 0.028, 10);
        }
    })
}
/// Leuchtband, 2 m lang, zum Aufhängen und Anlegen
pub fn strip() -> RawMesh {
    mesh(|m| {
        slab(m, "steel", V(0.0, 0.0, 0.0), V(1.0, 0.05, 0.09), 0.012);
        slab(m, "lit", V(0.0, -0.045, 0.0), V(0.95, 0.018, 0.06), 0.01);
    })
}
/// Acht Stufen entlang −z, 1,6 m hoch und 2,4 m lang, 2 m breit
pub fn steps() -> RawMesh {
    mesh(|m| {
        for k in 0..8 {
            let top = (k + 1) as f32 * 0.2;
            slab(m, "concrete", V(0.0, top * 0.5, -0.15 - k as f32 * 0.3), V(1.0, top * 0.5, 0.152), 0.012);
            slab(m, "yellow", V(0.0, top - 0.018, -0.012 - k as f32 * 0.3), V(0.98, 0.020, 0.018), 0.006);
        }
    })
}
/// Laufsteg aus Gitter, 4 m lang und 1,6 m breit, Oberkante bei 0
pub fn grate() -> RawMesh {
    mesh(|m| {
        for k in 0..27 {
            slab(m, "steel", V(0.0, -0.025, -1.95 + k as f32 * 0.15), V(0.77, 0.025, 0.014), 0.004);
        }
        for x in [-0.8, 0.8] {
            slab(m, "paint", V(x, -0.09, 0.0), V(0.035, 0.13, 2.0), 0.01);
        }
        for x in [-0.3, 0.3] {
            slab(m, "steel", V(x, -0.045, 0.0), V(0.012, 0.03, 1.98), 0.004);
        }
    })
}
/// Geländer für den Laufsteg, 4 m
pub fn rail() -> RawMesh {
    mesh(|m| {
        for z in [-1.9, 0.0, 1.9] {
            tube(m, "yellow", V(0.0, -0.1, z), V(0.0, 1.05, z), 0.024, 0.024, 12);
        }
        for y in [0.55, 1.05] {
            tube(m, "yellow", V(0.0, y, -2.0), V(0.0, y, 2.0), 0.022, 0.022, 12);
        }
    })
}
/// Wand zum Entlanglaufen: helle Tafeln mit Pfeilen, 4 m breit, 3 m hoch, Mitte bei 0
pub fn runwall() -> RawMesh {
    mesh(|m| {
        slab(m, "steel", V(0.0, 0.0, 0.0), V(2.0, 1.5, 0.10), 0.02);
        slab(m, "paint", V(0.0, 0.0, 0.0), V(1.94, 1.42, 0.125), 0.02);
        for s in [-1.0, 1.0] {
            for x in [-1.2, 0.0, 1.2] {
                for up in [-1.0, 1.0] {
                    let t = Mat3::from_rotation_z(0.70 * up);
                    turned(m, "lit", V(x, -0.17 * up, 0.127 * s), V(0.30, 0.035, 0.008), 0.004, t);
                }
            }
            slab(m, "steel", V(0.0, 1.47, 0.08 * s), V(2.0, 0.05, 0.07), 0.01);
            slab(m, "steel", V(0.0, -1.47, 0.08 * s), V(2.0, 0.05, 0.07), 0.01);
        }
    })
}
/// Kiste, 1 m
pub fn crate_() -> RawMesh {
    mesh(|m| {
        slab(m, "steel", V(0.0, 0.5, 0.0), V(0.44, 0.44, 0.44), 0.01);
        for a in [-1.0, 1.0] {
            for b in [-1.0, 1.0] {
                slab(m, "paint", V(0.46 * a, 0.5, 0.46 * b), V(0.04, 0.5, 0.04), 0.012);
                slab(m, "paint", V(0.0, 0.5 + 0.46 * a, 0.46 * b), V(0.44, 0.04, 0.04), 0.012);
                slab(m, "paint", V(0.46 * a, 0.5 + 0.46 * b, 0.0), V(0.04, 0.04, 0.44), 0.012);
            }
        }
        for s in [-1.0, 1.0] {
            let t = |a: f32| Mat3::from_rotation_z(a);
            turned(m, "paint", V(0.0, 0.5, 0.445 * s), V(0.56, 0.035, 0.015), 0.006, t(0.785));
            let q = Mat3::from_rotation_y(std::f32::consts::FRAC_PI_2) * t(0.785);
            turned(m, "paint", V(0.445 * s, 0.5, 0.0), V(0.56, 0.035, 0.015), 0.006, q);
        }
    })
}
/// Ständer mit Knopf
pub fn button() -> RawMesh {
    mesh(|m| {
        slab(m, "steel", V(0.0, 0.03, 0.0), V(0.20, 0.03, 0.20), 0.012);
        tube(m, "paint", V(0.0, 0.05, 0.0), V(0.0, 0.98, 0.0), 0.075, 0.065, 24);
        slab(m, "steel", V(0.0, 1.02, 0.0), V(0.15, 0.045, 0.15), 0.02);
        ring(m, "seam", V(0.0, 1.066, 0.0), Vec3::Y, 0.085, 0.012, 32);
    })
}
/// Knopf, der auf dem Ständer sitzt
pub fn knob() -> RawMesh {
    mesh(|m| tube(m, "lit", V(0.0, 1.05, 0.0), V(0.0, 1.11, 0.0), 0.072, 0.066, 32))
}
/// Druckplatte
pub fn plate() -> RawMesh {
    mesh(|m| {
        tube(m, "paint", V(0.0, 0.0, 0.0), V(0.0, 0.075, 0.0), 0.62, 0.60, 48);
        ring(m, "lit", V(0.0, 0.078, 0.0), Vec3::Y, 0.46, 0.014, 48);
    })
}
pub fn plate_rim() -> RawMesh {
    mesh(|m| ring(m, "steel", V(0.0, 0.02, 0.0), Vec3::Y, 0.68, 0.045, 48))
}
/// Sprungfeder: Teller auf einer Spirale
pub fn spring() -> RawMesh {
    mesh(|m| {
        tube(m, "steel", V(0.0, 0.0, 0.0), V(0.0, 0.06, 0.0), 0.62, 0.60, 40);
        for k in 0..4 {
            ring(m, "steel", V(0.0, 0.10 + k as f32 * 0.055, 0.0), V(0.05, 1.0, 0.0), 0.36, 0.020, 36);
        }
        tube(m, "paint", V(0.0, 0.30, 0.0), V(0.0, 0.38, 0.0), 0.60, 0.57, 48);
        ring(m, "lit", V(0.0, 0.384, 0.0), Vec3::Y, 0.42, 0.016, 48);
    })
}
/// Schwebende Plattform, 2 × 2 m, Oberkante bei 0
pub fn lift() -> RawMesh {
    mesh(|m| {
        slab(m, "steel", V(0.0, -0.10, 0.0), V(1.0, 0.10, 1.0), 0.02);
        slab(m, "paint", V(0.0, -0.015, 0.0), V(0.86, 0.02, 0.86), 0.008);
        for (a, b, h) in [(0.0, 0.93, V(0.8, 0.012, 0.015)), (0.93, 0.0, V(0.015, 0.012, 0.8))] {
            for s in [-1.0, 1.0] {
                slab(m, "lit", V(a * s, 0.0, b * s), h, 0.004);
            }
        }
        tube(m, "seam", V(0.0, -0.32, 0.0), V(0.0, -0.18, 0.0), 0.25, 0.45, 32);
        ring(m, "lit", V(0.0, -0.30, 0.0), Vec3::Y, 0.24, 0.018, 32);
    })
}
/// Träger unter der Decke: I-Profil, 8 m entlang x
pub fn girder() -> RawMesh {
    mesh(|m| {
        for y in [-0.24, 0.24] {
            slab(m, "paint", V(0.0, y, 0.0), V(4.0, 0.022, 0.15), 0.008);
        }
        slab(m, "paint", V(0.0, 0.0, 0.0), V(4.0, 0.23, 0.018), 0.006);
        for k in 0..9 {
            let x = -3.8 + k as f32 * 0.95;
            slab(m, "paint", V(x, 0.0, 0.0), V(0.012, 0.22, 0.13), 0.004);
        }
    })
}
/// Rohrbündel mit Schellen, 4 m entlang x
pub fn pipes() -> RawMesh {
    mesh(|m| {
        for (y, z, r, mat) in [(0.0, 0.0, 0.11, "paint"), (0.24, 0.02, 0.07, "steel"), (-0.21, 0.02, 0.05, "steel")] {
            tube(m, mat, V(-2.0, y, z), V(2.0, y, z), r, r, 28);
            for x in [-1.4, 1.4] {
                ring(m, "seam", V(x, y, z), Vec3::X, r + 0.006, 0.014, 28);
            }
        }
    })
}
/// Stacheln auf einer Platte, 1 × 1 m
pub fn spikes() -> RawMesh {
    mesh(|m| {
        for x in 0..4 {
            for z in 0..4 {
                let at = V(-0.36 + x as f32 * 0.24, 0.0, -0.36 + z as f32 * 0.24);
                tube(m, "steel", at, at + V(0.0, 0.42, 0.0), 0.055, 0.001, 14);
            }
        }
    })
}
pub fn spike_base() -> RawMesh {
    mesh(|m| {
        slab(m, "seam", V(0.0, 0.012, 0.0), V(0.52, 0.02, 0.52), 0.008);
        for s in [-1.0, 1.0] {
            slab(m, "yellow", V(0.0, 0.02, 0.5 * s), V(0.52, 0.03, 0.03), 0.008);
            slab(m, "yellow", V(0.5 * s, 0.02, 0.0), V(0.03, 0.03, 0.47), 0.008);
        }
    })
}
/// Münze: Scheibe mit Rand und erhabener Raute
pub fn coin() -> RawMesh {
    mesh(|m| {
        tube(m, "gold", V(0.0, 0.0, -0.022), V(0.0, 0.0, 0.022), 0.20, 0.20, 48);
        ring(m, "gold", Vec3::ZERO, Vec3::Z, 0.205, 0.030, 48);
        let t = Mat3::from_rotation_z(std::f32::consts::FRAC_PI_4);
        turned(m, "gold", Vec3::ZERO, V(0.07, 0.07, 0.040), 0.012, t);
    })
}
/// Zielring: ein stehendes Tor
pub fn goal() -> RawMesh {
    mesh(|m| {
        ring(m, "steel", V(0.0, 1.5, 0.0), Vec3::Z, 1.42, 0.10, 72);
        ring(m, "lit", V(0.0, 1.5, 0.0), Vec3::Z, 1.30, 0.035, 72);
        slab(m, "steel", V(0.0, 0.06, 0.0), V(0.9, 0.06, 0.4), 0.02);
    })
}
/// Lichtstrahl zwischen zwei Haltern, 2,4 m entlang x
pub fn ray() -> RawMesh {
    mesh(|m| {
        tube(m, "beam", V(-1.15, 0.0, 0.0), V(1.15, 0.0, 0.0), 0.016, 0.016, 12);
        for s in [-1.0, 1.0] {
            slab(m, "steel", V(1.18 * s, 0.0, 0.0), V(0.05, 0.10, 0.10), 0.015);
            ring(m, "beam", V(1.125 * s, 0.0, 0.0), Vec3::X, 0.04, 0.008, 24);
        }
    })
}
/// Pfosten, der einen Zwischenpunkt zeigt
pub fn beacon() -> RawMesh {
    mesh(|m| {
        tube(m, "steel", V(0.0, 0.0, 0.0), V(0.0, 0.12, 0.0), 0.26, 0.22, 32);
        tube(m, "paint", V(0.0, 0.10, 0.0), V(0.0, 1.20, 0.0), 0.05, 0.045, 20);
        tube(m, "lit", V(0.0, 1.20, 0.0), V(0.0, 1.46, 0.0), 0.085, 0.085, 28);
        for y in [1.19, 1.47] {
            ring(m, "steel", V(0.0, y, 0.0), Vec3::Y, 0.085, 0.018, 28);
        }
    })
}
