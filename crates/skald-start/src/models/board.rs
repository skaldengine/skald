//! Steine für Rätsel auf Feldern von 1,2 m: Fliese, Block, Platte, Spiegel, Lichtquelle, Empfänger, Pfeiler.
use super::{
    parts::{ring, slab, tube, turned},
    solid::block,
};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
/// Fliese, Oberkante bei 0
pub fn tile() -> RawMesh {
    mesh(|m| block(m, "tile", V(0.592, 0.2, 0.592), 0.028, 30, 5, 0.35, |p| p - Vec3::Y * 0.2))
}
/// Pfeiler am Rand, 1,3 m hoch
pub fn bollard() -> RawMesh {
    mesh(|m| {
        block(m, "stone", V(0.585, 0.56, 0.585), 0.05, 34, 21, 0.9, |p| p + Vec3::Y * 0.56);
        block(m, "stone", V(0.55, 0.09, 0.55), 0.05, 30, 23, 0.9, |p| p + Vec3::Y * 1.21);
    })
}
/// Stein zum Schieben, mit Bändern aus Metall und einem Zeichen, das leuchten kann
pub fn stone() -> RawMesh {
    mesh(|m| {
        block(m, "block", V(0.50, 0.47, 0.50), 0.06, 40, 31, 0.5, |p| p + Vec3::Y * 0.49);
        for y in [0.13, 0.85] {
            for s in [-1.0, 1.0] {
                slab(m, "brass", V(0.0, y, 0.50 * s), V(0.515, 0.045, 0.02), 0.008);
                slab(m, "brass", V(0.50 * s, y, 0.0), V(0.02, 0.045, 0.49), 0.008);
            }
        }
        ring(m, "rune", V(0.0, 0.965, 0.0), Vec3::Y, 0.24, 0.016, 48);
        let t = |a: f32| Mat3::from_rotation_y(a);
        for k in 0..2 {
            turned(m, "rune", V(0.0, 0.962, 0.0), V(0.16, 0.012, 0.014), 0.004, t(0.785 + k as f32 * 1.571));
        }
    })
}
/// Platte, auf die ein Stein gehört
pub fn socket() -> RawMesh {
    mesh(|m| {
        slab(m, "brass", V(0.0, 0.006, 0.0), V(0.50, 0.012, 0.50), 0.006);
        slab(m, "tile", V(0.0, 0.010, 0.0), V(0.43, 0.012, 0.43), 0.006);
        ring(m, "rune", V(0.0, 0.022, 0.0), Vec3::Y, 0.24, 0.014, 48);
    })
}
/// Spiegel auf einem Schlitten. Er steht schräg: Licht von −x geht nach −z
pub fn mirror() -> RawMesh {
    mesh(|m| {
        tube(m, "brass", V(0.0, 0.0, 0.0), V(0.0, 0.10, 0.0), 0.50, 0.46, 48);
        let t = Mat3::from_rotation_y(std::f32::consts::FRAC_PI_4);
        turned(m, "brass", V(0.0, 0.56, 0.0), V(0.53, 0.45, 0.035), 0.012, t);
        turned(m, "glass", V(0.0, 0.56, 0.0), V(0.47, 0.39, 0.042), 0.006, t);
        for s in [-1.0, 1.0] {
            let at = t * V(0.54 * s, 0.0, 0.0);
            tube(m, "brass", at + V(0.0, 0.08, 0.0), at + V(0.0, 1.06, 0.0), 0.045, 0.035, 20);
            tube(m, "brass", at + V(0.0, 1.05, 0.0), at + V(0.0, 1.13, 0.0), 0.055, 0.02, 20);
        }
    })
}
/// Lichtquelle, strahlt nach −z
pub fn source() -> RawMesh {
    mesh(|m| {
        block(m, "stone", V(0.44, 0.20, 0.44), 0.04, 26, 41, 0.8, |p| p + Vec3::Y * 0.20);
        tube(m, "brass", V(0.0, 0.40, 0.0), V(0.0, 0.52, 0.0), 0.20, 0.14, 32);
        tube(m, "brass", V(0.0, 0.56, 0.34), V(0.0, 0.56, -0.40), 0.20, 0.24, 40);
        ring(m, "brass", V(0.0, 0.56, -0.40), Vec3::Z, 0.23, 0.03, 40);
        tube(m, "light", V(0.0, 0.56, -0.39), V(0.0, 0.56, -0.415), 0.19, 0.18, 36);
    })
}
/// Sockel, auf dem der Kristall schwebt, der das Licht empfängt
pub fn altar() -> RawMesh {
    mesh(|m| {
        block(m, "stone", V(0.42, 0.10, 0.42), 0.04, 26, 51, 0.8, |p| p + Vec3::Y * 0.10);
        tube(m, "brass", V(0.0, 0.19, 0.0), V(0.0, 0.26, 0.0), 0.30, 0.24, 40);
        ring(m, "brass", V(0.0, 0.27, 0.0), Vec3::Y, 0.21, 0.022, 40);
    })
}
/// Lichtstrahl, 1 m entlang −z, Mitte des Anfangs bei 0
pub fn beam() -> RawMesh {
    mesh(|m| tube(m, "light", Vec3::ZERO, V(0.0, 0.0, -1.0), 0.022, 0.022, 12))
}
