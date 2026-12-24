//! Ebene, Hof und Werkzeug: Boden bis zum Horizont, Laterne, Fass, Mauer, Gewehr, Geschütz.
use super::{
    mesh::{grid, vert},
    parts::{ring, slab, tube, turned},
    solid::block,
};
use glam::{Mat3, Vec3};
use skald_asset::{
    RawMesh,
    make::{fbm, st},
};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
/// Ebener Boden, 240 × 240 m, Oberkante bei 0. Die Maske für Lage b wechselt in großen Flecken
pub fn plain() -> RawMesh {
    mesh(|m| {
        grid(m, "ground", 240, 240, false, |u, v| {
            let p = V((u - 0.5) * 240.0, 0.0, (0.5 - v) * 240.0);
            let big = fbm(p.x * 0.055 + 3.0, p.z * 0.055, 4, 12);
            let fine = fbm(p.x * 0.45, p.z * 0.45 + 9.0, 4, 13);
            let mask = st(0.02, 0.42, big + 0.45 * fine);
            // Der Körper liegt genau bei 0, das Bild darf kaum davon abweichen
            let y = 0.008 * fine - 0.006 * mask;
            vert(p.with_y(y), Vec3::Y, [0.94 + 0.06 * fine, 0.0, 0.5 + 0.5 * big, mask])
        });
    })
}
/// Dieselbe Ebene für ein Material mit special = "terrain", auf das Straßen gemalt werden. Dort ist Grün die Lage b
pub fn pasture() -> RawMesh {
    mesh(|m| {
        grid(m, "ground", 240, 240, false, |u, v| {
            let p = V((u - 0.5) * 240.0, 0.0, (0.5 - v) * 240.0);
            let big = fbm(p.x * 0.055 + 3.0, p.z * 0.055, 4, 12);
            let fine = fbm(p.x * 0.45, p.z * 0.45 + 9.0, 4, 13);
            let mask = st(0.12, 0.5, big + 0.45 * fine);
            vert(p.with_y(0.008 * fine - 0.006 * mask), Vec3::Y, [0.94 + 0.06 * fine, 0.8 * mask, 0.0, 0.0])
        });
    })
}
/// Dieselbe Ebene als Lichtung: um die Mitte und auf Wegen, die von dort ausgehen, ist das Gras zertreten
pub fn clearing() -> RawMesh {
    /// Wohin die Wege führen (x, z) und wie breit der Platz am Ende ist
    const WAYS: [(f32, f32, f32); 5] =
        [(10.4, -5.3, 2.6), (-11.1, -6.9, 2.6), (3.0, 13.8, 2.6), (-60.0, 15.0, 0.0), (60.0, 22.0, 0.0)];
    mesh(|m| {
        // Innen alle 27 cm eine Ecke
        let warp = |t: f32| {
            let s = t * 2.0 - 1.0;
            120.0 * s * (0.34 + 0.66 * s * s)
        };
        grid(m, "ground", 300, 300, false, |u, v| {
            let p = V(warp(u), 0.0, -warp(v));
            let big = fbm(p.x * 0.055 + 3.0, p.z * 0.055, 4, 12);
            let fine = fbm(p.x * 0.45, p.z * 0.45 + 9.0, 4, 13);
            let ragged = 0.9 * fine + 0.6 * fbm(p.x * 1.7, p.z * 1.7, 3, 14);
            let mut trod = st(5.0, 2.6, p.length() + 1.4 * ragged);
            for (x, z, r) in WAYS {
                let to = V(x, 0.0, z);
                let t = (p.dot(to) / to.length_squared()).clamp(0.0, 1.0);
                // Ein Weg schlängelt sich ein wenig
                let bend = V(-z, 0.0, x).normalize() * (t * to.length() * 0.35).sin() * 0.7 * st(0.0, 0.15, t);
                let d = (p - to * t - bend).length() + 1.1 * ragged;
                trod = trod.max(0.92 * st(1.35, 0.35, d));
                if r > 0.0 {
                    trod = trod.max(st(r + 0.6, r - 1.0, p.distance(to) + 1.3 * ragged));
                }
            }
            let mask = trod.max(0.8 * st(0.10, 0.46, big + 0.45 * fine));
            let y = 0.008 * fine - 0.008 * mask;
            vert(p.with_y(y), Vec3::Y, [0.94 + 0.06 * fine, 0.0, 0.5 + 0.5 * big, mask])
        });
    })
}
/// Würfel, 1 m, steht auf 0
pub fn cube() -> RawMesh {
    mesh(|m| slab(m, "cube", V(0.0, 0.5, 0.0), V(0.5, 0.5, 0.5), 0.04))
}
/// Straßenlaterne, 3,6 m
pub fn lantern() -> RawMesh {
    mesh(|m| {
        slab(m, "stone", V(0.0, 0.12, 0.0), V(0.24, 0.13, 0.24), 0.035);
        tube(m, "iron", V(0.0, 0.24, 0.0), V(0.0, 0.62, 0.0), 0.11, 0.07, 24);
        ring(m, "iron", V(0.0, 0.64, 0.0), Vec3::Y, 0.065, 0.022, 28);
        tube(m, "iron", V(0.0, 0.6, 0.0), V(0.0, 2.95, 0.0), 0.048, 0.036, 20);
        tube(m, "iron", V(0.0, 2.93, 0.0), V(0.0, 3.0, 0.0), 0.05, 0.17, 24);
        for k in 0..4 {
            let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_2 + 0.785).sin_cos();
            tube(m, "iron", V(0.15 * c, 2.99, 0.15 * s), V(0.21 * c, 3.40, 0.21 * s), 0.012, 0.012, 10);
        }
        tube(m, "lit", V(0.0, 3.01, 0.0), V(0.0, 3.36, 0.0), 0.10, 0.15, 24);
        tube(m, "iron", V(0.0, 3.39, 0.0), V(0.0, 3.56, 0.0), 0.27, 0.05, 28);
        tube(m, "iron", V(0.0, 3.55, 0.0), V(0.0, 3.68, 0.0), 0.022, 0.008, 12);
    })
}
/// Fass aus Blech, 0,9 m
pub fn barrel() -> RawMesh {
    mesh(|m| {
        tube(m, "drum", V(0.0, 0.02, 0.0), V(0.0, 0.88, 0.0), 0.285, 0.285, 48);
        for y in [0.03, 0.31, 0.60, 0.87] {
            ring(m, "drum", V(0.0, y, 0.0), Vec3::Y, 0.285, 0.014, 48);
        }
        tube(m, "yellow", V(0.0, 0.41, 0.0), V(0.0, 0.50, 0.0), 0.2875, 0.2875, 48);
        tube(m, "iron", V(0.12, 0.88, 0.05), V(0.12, 0.90, 0.05), 0.04, 0.038, 18);
    })
}
/// Niedrige Mauer aus Quadern mit Deckplatten, 4 m entlang x, 1,15 m hoch
pub fn parapet() -> RawMesh {
    mesh(|m| {
        let mut seed = 70;
        for (row, y, half) in [(0, 0.24, 0.24), (1, 0.70, 0.22)] {
            let n = 4 + row;
            for k in 0..n {
                let w = 2.0 / n as f32;
                let at = V(-2.0 + (2 * k + 1) as f32 * w, y, 0.0);
                seed += 1;
                block(m, "stone", V(w - 0.006, half, 0.21), 0.035, 22, seed, 0.8, |p| p + at);
            }
        }
        for k in 0..3 {
            let at = V(-1.333 + k as f32 * 1.333, 1.02, 0.0);
            block(m, "stone", V(0.655, 0.10, 0.27), 0.035, 26, 90 + k, 0.8, |p| p + at);
        }
    })
}
/// Pfeiler für die Ecken der Mauer, 1,9 m
pub fn post() -> RawMesh {
    mesh(|m| {
        for k in 0..3 {
            let at = V(0.0, 0.29 + k as f32 * 0.56, 0.0);
            block(m, "stone", V(0.33, 0.285, 0.33), 0.04, 26, 110 + k, 0.8, |p| p + at);
        }
        block(m, "stone", V(0.41, 0.10, 0.41), 0.045, 26, 120, 0.8, |p| p + V(0.0, 1.79, 0.0));
    })
}
/// Gewehr. Liegt in der Hand: der Lauf zeigt nach +x, der Griff sitzt bei 0
pub fn gun() -> RawMesh {
    mesh(|m| {
        slab(m, "iron", V(0.13, 0.045, 0.0), V(0.20, 0.035, 0.022), 0.008);
        slab(m, "grip", V(-0.17, 0.02, 0.0), V(0.12, 0.045, 0.018), 0.012);
        slab(m, "grip", V(0.0, -0.045, 0.0), V(0.022, 0.06, 0.016), 0.008);
        slab(m, "grip", V(0.36, 0.035, 0.0), V(0.09, 0.026, 0.024), 0.008);
        tube(m, "iron", V(0.30, 0.055, 0.0), V(0.62, 0.055, 0.0), 0.013, 0.012, 16);
        tube(m, "iron", V(0.58, 0.055, 0.0), V(0.66, 0.055, 0.0), 0.021, 0.020, 16);
        turned(m, "iron", V(0.15, -0.045, 0.0), V(0.024, 0.075, 0.012), 0.006, Mat3::from_rotation_z(0.16));
        tube(m, "lit", V(0.06, 0.088, 0.0), V(0.10, 0.088, 0.0), 0.007, 0.007, 10);
    })
}
/// Sockel des Geschützes, 1 m hoch
pub fn turret() -> RawMesh {
    mesh(|m| {
        tube(m, "steel", V(0.0, 0.0, 0.0), V(0.0, 0.10, 0.0), 0.75, 0.70, 48);
        for k in 0..6 {
            let (s, c) = (k as f32 * std::f32::consts::PI / 3.0).sin_cos();
            let turn = Mat3::from_rotation_y(-(k as f32) * std::f32::consts::PI / 3.0);
            turned(m, "paint", V(0.42 * c, 0.32, 0.42 * s), V(0.17, 0.24, 0.05), 0.02, turn);
        }
        tube(m, "paint", V(0.0, 0.08, 0.0), V(0.0, 0.95, 0.0), 0.34, 0.24, 40);
        ring(m, "lit", V(0.0, 0.96, 0.0), Vec3::Y, 0.25, 0.018, 48);
    })
}
/// Kopf dazu, dreht sich um die Hochachse und schießt nach −z
pub fn turret_head() -> RawMesh {
    mesh(|m| {
        slab(m, "paint", V(0.0, 0.18, 0.05), V(0.28, 0.17, 0.36), 0.05);
        slab(m, "steel", V(0.0, 0.36, 0.10), V(0.18, 0.03, 0.22), 0.015);
        for x in [-0.12, 0.12] {
            tube(m, "steel", V(x, 0.18, -0.28), V(x, 0.18, -0.95), 0.045, 0.040, 24);
            tube(m, "iron", V(x, 0.18, -0.88), V(x, 0.18, -1.06), 0.062, 0.060, 24);
        }
        slab(m, "lit", V(0.0, 0.24, -0.315), V(0.06, 0.018, 0.008), 0.005);
    })
}
/// Flacher Ring auf dem Boden, Halbmesser 0,6: zeigt, wer gewählt ist
pub fn mark() -> RawMesh {
    mesh(|m| ring(m, "lit", V(0.0, 0.02, 0.0), Vec3::Y, 0.60, 0.018, 64))
}
