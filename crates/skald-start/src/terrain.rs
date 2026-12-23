//! Form des Geländes: Höhe und Steigung an jeder Stelle. Netze und Höhenkarte fragen beide hier.
use glam::{Vec2, Vec3};
use skald_asset::make::{fbm, st};

/// Abstand vom Weg, der von Süden zum Steinkreis führt
pub fn way(x: f32, z: f32) -> f32 {
    let c = 2.2 * (z * 0.16).sin() * st(9.0, 18.0, z);
    (x - c).abs().hypot((z - 40.0).max(0.0)).hypot((2.0 - z).max(0.0))
}
/// Ebener Platz östlich des Wegs für Treppe, Brücke und Steine: 1 = ganz eben
fn yard(x: f32, z: f32) -> f32 {
    st(12.0, 8.5, (x - 13.0).hypot(z - 18.5))
}
pub fn height(x: f32, z: f32) -> f32 {
    let r = x.hypot(z);
    let free = st(10.0, 26.0, r).min(0.25 + 0.75 * st(1.5, 9.0, way(x, z)));
    let hills = free
        * (1.3 * fbm(x * 0.045, z * 0.045, 3, 1)
            + st(20.0, 75.0, r) * (4.5 + 7.0 * fbm(x * 0.017 + 4.0, z * 0.017, 4, 2)));
    let far = st(85.0, 460.0, r);
    let ridge = if far > 0.0 {
        let q = Vec2::new(x, z) * 0.0042
            + 0.35 * Vec2::new(fbm(x * 0.004, z * 0.004, 2, 5), fbm(x * 0.004 + 9.0, z * 0.004, 2, 6));
        far * (28.0
            + 85.0 * (1.0 - 2.0 * (fbm(q.x, q.y, 3, 7).powi(2) + 0.004).sqrt())
            + 11.0 * fbm(x * 0.012, z * 0.012, 2, 8))
    } else {
        0.0
    };
    let y = hills + ridge.max(0.0) + 0.04 * fbm(x * 0.6, z * 0.6, 2, 3) * (0.3 + 0.7 * free) * st(48.0, 22.0, r);
    y + (0.1 - y) * yard(x, z)
}
pub fn slope(x: f32, z: f32, e: f32) -> Vec3 {
    Vec3::new(height(x - e, z) - height(x + e, z), 2.0 * e, height(x, z - e) - height(x, z + e)).normalize()
}
