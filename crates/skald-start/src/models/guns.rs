//! Waffen für Partien mit `skald/shooter`: Der Lauf zeigt nach −z, oben ist y, die Hand greift knapp unter 0.
use super::parts::{ring, slab, tube, turned};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
/// Griff, Abzug und Bügel. `long` = halbe Länge
fn handle(m: &mut RawMesh, long: f32) {
    let lean = Mat3::from_rotation_x(-0.26);
    turned(m, "grip", V(0.0, -0.012 - long, 0.014), V(0.015, long, 0.021), 0.009, lean);
    tube(m, "iron", V(0.0, 0.018, -0.030), V(0.0, -0.012, -0.036), 0.0035, 0.003, 10);
    ring(m, "iron", V(0.0, -0.002, -0.036), Vec3::X, 0.026, 0.003, 24);
}
/// Ringvisier mit Leuchtpunkt, Mitte bei `y`
fn sight(m: &mut RawMesh, y: f32, z: f32) {
    slab(m, "iron", V(0.0, y - 0.026, z), V(0.012, 0.009, 0.020), 0.003);
    ring(m, "iron", V(0.0, y, z), Vec3::Z, 0.019, 0.003, 32);
    slab(m, "lit", V(0.0, y - 0.0145, z + 0.004), V(0.002, 0.002, 0.002), 0.0005);
}
/// Karabiner, 0,87 m: Gehäuse, Schiene, Handschutz mit Schlitzen, Magazin, Schaft
pub fn carbine() -> RawMesh {
    mesh(|m| {
        slab(m, "iron", V(0.0, 0.050, -0.080), V(0.022, 0.032, 0.130), 0.006);
        slab(m, "iron", V(0.0, 0.086, -0.130), V(0.011, 0.005, 0.180), 0.002);
        for k in 0..11 {
            slab(m, "iron", V(0.0, 0.093, 0.020 - k as f32 * 0.030), V(0.011, 0.003, 0.007), 0.001);
        }
        slab(m, "grip", V(0.0, 0.050, -0.315), V(0.023, 0.026, 0.108), 0.010);
        for s in [-1.0, 1.0] {
            for k in 0..4 {
                slab(m, "iron", V(0.0225 * s, 0.058, -0.245 - k as f32 * 0.046), V(0.002, 0.007, 0.015), 0.001);
            }
            slab(m, "lit", V(0.0222 * s, 0.050, -0.105), V(0.0012, 0.003, 0.050), 0.0005);
            tube(m, "iron", V(0.021 * s, 0.066, 0.020), V(0.026 * s, 0.066, 0.020), 0.006, 0.005, 12);
        }
        tube(m, "iron", V(0.0, 0.058, -0.200), V(0.0, 0.058, -0.520), 0.010, 0.009, 20);
        tube(m, "iron", V(0.0, 0.058, -0.500), V(0.0, 0.058, -0.575), 0.016, 0.015, 20);
        for k in 0..3 {
            slab(m, "seam", V(0.0, 0.058, -0.518 - k as f32 * 0.018), V(0.0166, 0.003, 0.005), 0.001);
        }
        turned(m, "iron", V(0.0, -0.050, -0.128), V(0.012, 0.075, 0.029), 0.005, Mat3::from_rotation_x(0.16));
        tube(m, "iron", V(0.0, 0.055, 0.045), V(0.0, 0.055, 0.210), 0.013, 0.013, 18);
        slab(m, "grip", V(0.0, 0.036, 0.200), V(0.017, 0.036, 0.078), 0.012);
        slab(m, "iron", V(0.0, 0.024, 0.283), V(0.018, 0.058, 0.008), 0.004);
        handle(m, 0.050);
        sight(m, 0.122, -0.070);
        slab(m, "iron", V(0.0, 0.092, -0.395), V(0.003, 0.018, 0.004), 0.001);
    })
}
/// Schrotflinte, 0,95 m: zwei Rohre übereinander, Vorderschaft zum Durchladen, Kolben aus Holz
pub fn breaker() -> RawMesh {
    mesh(|m| {
        slab(m, "iron", V(0.0, 0.045, -0.060), V(0.021, 0.034, 0.110), 0.008);
        tube(m, "iron", V(0.0, 0.064, -0.160), V(0.0, 0.064, -0.640), 0.0135, 0.0125, 24);
        tube(m, "iron", V(0.0, 0.034, -0.160), V(0.0, 0.034, -0.560), 0.0125, 0.0125, 24);
        ring(m, "iron", V(0.0, 0.050, -0.545), Vec3::Z, 0.030, 0.0035, 28);
        tube(m, "grip", V(0.0, 0.034, -0.290), V(0.0, 0.034, -0.450), 0.026, 0.024, 24);
        for k in 0..6 {
            ring(m, "seam", V(0.0, 0.034, -0.312 - k as f32 * 0.023), Vec3::Z, 0.0255, 0.0018, 24);
        }
        for k in 0..4 {
            let z = -0.115 + k as f32 * 0.024;
            tube(m, "lit", V(0.0215, 0.040, z), V(0.0320, 0.040, z), 0.008, 0.008, 14);
        }
        turned(m, "grip", V(0.0, 0.010, 0.120), V(0.017, 0.030, 0.090), 0.013, Mat3::from_rotation_x(0.22));
        turned(m, "grip", V(0.0, -0.012, 0.240), V(0.019, 0.052, 0.070), 0.014, Mat3::from_rotation_x(0.12));
        slab(m, "iron", V(0.0, -0.022, 0.312), V(0.019, 0.062, 0.008), 0.005);
        handle(m, 0.042);
        tube(m, "lit", V(0.0, 0.076, -0.630), V(0.0, 0.084, -0.630), 0.0035, 0.003, 10);
        sight(m, 0.108, -0.020);
    })
}
/// Pistole, 0,21 m
pub fn sidearm() -> RawMesh {
    mesh(|m| {
        slab(m, "iron", V(0.0, 0.052, -0.070), V(0.0125, 0.016, 0.098), 0.005);
        slab(m, "grip", V(0.0, 0.028, -0.066), V(0.0115, 0.010, 0.080), 0.004);
        for s in [-1.0, 1.0] {
            for k in 0..5 {
                slab(m, "seam", V(0.0126 * s, 0.054, 0.018 - k as f32 * 0.008), V(0.0008, 0.011, 0.0018), 0.0004);
            }
        }
        tube(m, "seam", V(0.0, 0.054, -0.160), V(0.0, 0.054, -0.173), 0.0075, 0.0070, 16);
        for s in [-1.0, 1.0] {
            slab(m, "iron", V(0.006 * s, 0.071, 0.018), V(0.003, 0.004, 0.004), 0.001);
        }
        slab(m, "lit", V(0.0, 0.071, -0.155), V(0.0015, 0.004, 0.003), 0.0005);
        handle(m, 0.048);
    })
}
/// Granate, 11 cm hoch, mit Bügel und Ring. Die Mitte liegt bei 0, um sie dreht sie sich im Flug
pub fn grenade() -> RawMesh {
    mesh(|m| {
        tube(m, "paint", V(0.0, -0.035, 0.0), V(0.0, 0.035, 0.0), 0.030, 0.030, 28);
        for y in [-0.022, 0.0, 0.022] {
            ring(m, "iron", V(0.0, y, 0.0), Vec3::Y, 0.0300, 0.0025, 32);
        }
        tube(m, "lit", V(0.0, 0.006, 0.0), V(0.0, 0.016, 0.0), 0.0306, 0.0306, 28);
        tube(m, "iron", V(0.0, 0.034, 0.0), V(0.0, 0.060, 0.0), 0.014, 0.010, 18);
        turned(m, "iron", V(0.020, 0.040, 0.0), V(0.003, 0.028, 0.007), 0.001, Mat3::from_rotation_z(0.42));
        ring(m, "iron", V(-0.018, 0.054, 0.0), Vec3::Z, 0.011, 0.0014, 24);
    })
}
