//! Bolzplatz: Rasen mit Streifen und Linien, Tor mit Netz, Ball, Bande, Zaun, Sitzreihen und Flutlicht.
use super::{
    mesh::{grid, vert},
    parts::{slab, tube, turned},
    solid::cube,
};
use glam::{Mat3, Vec3};
use skald_asset::{
    RawMesh,
    make::{fbm, st},
};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
/// Halbe Länge und Breite des Feldes, halbe Breite und Höhe des Tors. Dieselben Zahlen stehen in `balance.toml` der Art
const LONG: f32 = 18.0;
const WIDE: f32 = 11.0;
const GOAL: f32 = 2.0;
const HIGH: f32 = 2.0;
/// So tief ist das Tor
const DEEP: f32 = 1.1;

fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
/// Rasen, 60 × 44 m, Oberkante bei 0. Lage b ist jeder zweite Streifen, alle drei Meter einer. Darauf die Linien
pub fn pitch() -> RawMesh {
    mesh(|m| {
        grid(m, "turf", 240, 176, false, |u, v| {
            let p = V((u - 0.5) * 60.0, 0.0, (0.5 - v) * 44.0);
            let fine = fbm(p.x * 0.6, p.z * 0.6 + 5.0, 4, 21);
            let stripe = st(-0.06, 0.06, (p.x * TAU / 6.0).sin());
            // Vor den Toren ist er abgetreten
            let worn = st(3.4, 0.6, (V(p.x.abs(), 0.0, p.z) - V(LONG - 1.4, 0.0, 0.0)).length() + 1.6 * fine);
            vert(p, Vec3::Y, [0.95 + 0.05 * fine - 0.12 * worn, 0.0, 0.5 + 0.5 * fine, stripe * (1.0 - 0.7 * worn)])
        });
        let strip = |m: &mut RawMesh, x: f32, z: f32, a: f32, b: f32| {
            slab(m, "chalk", V(x, 0.0, z), V(a, 0.006, b), 0.003);
        };
        for s in [-1.0, 1.0] {
            strip(m, 0.0, s * (WIDE - 0.35), LONG - 0.3, 0.05);
            strip(m, s * LONG, 0.0, 0.05, WIDE - 0.3);
            // Strafraum
            strip(m, s * (LONG - 5.0), 0.0, 0.05, 5.0);
            for t in [-1.0, 1.0] {
                strip(m, s * (LONG - 2.5), t * 5.0, 2.55, 0.05);
            }
        }
        strip(m, 0.0, 0.0, 0.05, WIDE - 0.3);
        // Mittelkreis und Anstoßpunkt
        const N: usize = 72;
        for k in 0..N {
            let a = (k as f32 + 0.5) * TAU / N as f32;
            let half = V(3.0 * TAU / N as f32 * 0.51, 0.006, 0.05);
            turned(m, "chalk", V(3.0 * a.sin(), 0.0, 3.0 * a.cos()), half, 0.003, Mat3::from_rotation_y(a));
        }
        tube(m, "chalk", V(0.0, -0.02, 0.0), V(0.0, 0.007, 0.0), 0.14, 0.14, 28);
    })
}
/// Schnüre von `a` aus: `n` Stück im Abstand `step`, jede reicht bis `along`
fn cords(m: &mut RawMesh, a: Vec3, step: Vec3, n: usize, along: Vec3) {
    for k in 0..=n {
        let from = a + step * k as f32;
        tube(m, "net", from, from + along, 0.007, 0.007, 5);
    }
}
/// Tor, 4 × 2 m. Die Öffnung liegt bei x = 0 und schaut nach −x
pub fn goalposts() -> RawMesh {
    mesh(|m| {
        for s in [-1.0, 1.0] {
            let z = s * GOAL;
            tube(m, "post", V(0.0, 0.0, z), V(0.0, HIGH + 0.05, z), 0.06, 0.06, 28);
            // Stützen nach hinten
            tube(m, "stay", V(0.0, HIGH, z), V(DEEP * 0.55, HIGH, z), 0.025, 0.025, 14);
            tube(m, "stay", V(DEEP * 0.55, HIGH, z), V(DEEP, 0.0, z), 0.025, 0.025, 14);
            tube(m, "stay", V(0.0, 0.03, z), V(DEEP, 0.03, z), 0.025, 0.025, 14);
            // Seitennetz: waagerechte Schnüre bis zur schrägen Stütze, senkrechte darunter
            for k in 1..10 {
                let y = k as f32 * 0.2;
                let back = DEEP * (1.0 - 0.45 * y / HIGH);
                tube(m, "net", V(0.0, y, z), V(back, y, z), 0.007, 0.007, 5);
            }
            for k in 1..6 {
                let x = k as f32 * 0.19;
                let top = HIGH * ((DEEP - x) / (DEEP * 0.45)).min(1.0);
                tube(m, "net", V(x, 0.02, z), V(x, top, z), 0.007, 0.007, 5);
            }
        }
        tube(m, "post", V(0.0, HIGH, -GOAL - 0.05), V(0.0, HIGH, GOAL + 0.05), 0.06, 0.06, 28);
        tube(m, "stay", V(DEEP * 0.55, HIGH, -GOAL), V(DEEP * 0.55, HIGH, GOAL), 0.025, 0.025, 14);
        tube(m, "stay", V(DEEP, 0.03, -GOAL), V(DEEP, 0.03, GOAL), 0.025, 0.025, 14);
        let slope = V(-DEEP * 0.45, HIGH, 0.0);
        // Rückwand, dann das Dach
        cords(m, V(DEEP, 0.0, -GOAL), V(0.0, 0.0, 0.2), 20, slope);
        cords(m, V(DEEP, 0.0, -GOAL) + slope * 0.1, slope * 0.1, 8, V(0.0, 0.0, GOAL * 2.0));
        cords(m, V(0.0, HIGH, -GOAL), V(0.0, 0.0, 0.2), 20, V(DEEP * 0.55, 0.0, 0.0));
        cords(m, V(0.2, HIGH, -GOAL), V(0.2, 0.0, 0.0), 1, V(0.0, 0.0, GOAL * 2.0));
    })
}
/// Ball, Halbmesser 11 cm, Mitte bei 0. Lage b sind die zwölf dunklen Felder
pub fn ball() -> RawMesh {
    let g = (1.0 + 5.0f32.sqrt()) / 2.0;
    let mut dark = vec![];
    for a in [-1.0, 1.0] {
        for b in [-g, g] {
            dark.extend([V(0.0, a, b), V(a, b, 0.0), V(b, 0.0, a)].map(Vec3::normalize));
        }
    }
    mesh(|m| {
        cube(m, "leather", 36, |c| {
            let n = c.normalize();
            let near = dark.iter().map(|d| d.dot(n)).fold(-1.0, f32::max).clamp(-1.0, 1.0).acos();
            // Naht um jedes dunkle Feld
            let seam = st(0.030, 0.008, (near - 0.36).abs());
            vert(n * (0.11 - 0.0012 * seam), n, [1.0 - 0.35 * seam, 0.0, 0.5, st(0.375, 0.345, near)])
        });
    })
}
/// Bande, 3 m entlang x, 1 m hoch
pub fn hoarding() -> RawMesh {
    mesh(|m| {
        for (k, mat) in ["board", "board_b", "board"].into_iter().enumerate() {
            slab(m, mat, V(k as f32 - 1.0, 0.52, 0.0), V(0.494, 0.42, 0.028), 0.012);
        }
        slab(m, "rail", V(0.0, 0.97, 0.0), V(1.5, 0.035, 0.045), 0.014);
        slab(m, "rail", V(0.0, 0.06, 0.0), V(1.5, 0.05, 0.040), 0.014);
        for x in [-1.0, 0.0, 1.0] {
            slab(m, "rail", V(x, 0.45, -0.07), V(0.03, 0.45, 0.045), 0.010);
        }
    })
}
/// Zaun, der auf der Bande steht: 3 m entlang x, von 1 bis 3,4 m
pub fn fence() -> RawMesh {
    mesh(|m| {
        for x in [-1.5, 0.0, 1.5] {
            tube(m, "stay", V(x, 0.9, -0.05), V(x, 3.45, -0.05), 0.026, 0.024, 12);
        }
        tube(m, "stay", V(-1.5, 3.4, -0.05), V(1.5, 3.4, -0.05), 0.022, 0.022, 12);
        cords(m, V(-1.4, 1.0, -0.05), V(0.2, 0.0, 0.0), 14, V(0.0, 2.4, 0.0));
        cords(m, V(-1.5, 1.2, -0.05), V(0.0, 0.2, 0.0), 10, V(3.0, 0.0, 0.0));
    })
}
/// Drei Sitzreihen, 6 m entlang x. Man sitzt nach +z
pub fn stand() -> RawMesh {
    mesh(|m| {
        for k in 0..3 {
            let (y, z) = (k as f32 * 0.42, -0.8 * k as f32);
            slab(m, "concrete", V(0.0, 0.21 + y * 0.5, z), V(3.0, 0.21 + y * 0.5, 0.42), 0.02);
            for i in 0..11 {
                let x = -2.7 + i as f32 * 0.54;
                slab(m, "seat", V(x, 0.62 + y, z - 0.02), V(0.21, 0.025, 0.19), 0.02);
                slab(m, "seat", V(x, 0.80 + y, z - 0.21), V(0.21, 0.17, 0.02), 0.018);
                slab(m, "rail", V(x, 0.51 + y, z - 0.05), V(0.03, 0.10, 0.03), 0.008);
            }
        }
    })
}
/// Flutlichtmast, 9 m. Die Lampen schauen nach +z hinab
pub fn floodlight() -> RawMesh {
    mesh(|m| {
        slab(m, "concrete", V(0.0, 0.2, 0.0), V(0.42, 0.22, 0.42), 0.05);
        tube(m, "rail", V(0.0, 0.4, 0.0), V(0.0, 8.6, 0.0), 0.13, 0.07, 28);
        slab(m, "rail", V(0.0, 8.55, 0.0), V(1.25, 0.05, 0.05), 0.02);
        let tip = Mat3::from_rotation_x(0.72);
        for x in [-0.9, -0.3, 0.3, 0.9] {
            let at = V(x, 8.62, 0.12);
            turned(m, "rail", at, V(0.25, 0.20, 0.09), 0.03, tip);
            turned(m, "lit", at + tip * V(0.0, 0.0, 0.085), V(0.21, 0.16, 0.012), 0.008, tip);
        }
    })
}
