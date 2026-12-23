//! Lage eines Aufklebers. Im Text stehen Wurfrichtung und Drehung um sie, die Griffe brauchen eine Drehung: Ihre Achsen
//! sind rechts und oben im Bild und die Richtung, aus der er kam.
use super::{round, vec3};
use anyhow::Result;
use glam::{Quat, Vec3};
use skald_edit::{Item, Project, json};
use skald_render::Decal;

/// Dieselben Achsen wie im Renderer
fn axes(dir: Vec3, spin: f32) -> Quat {
    Quat::from_mat4(&Decal::place(Vec3::ZERO, dir, spin, Vec3::splat(2.0)))
}
pub fn turn(p: &Project, i: Item) -> Quat {
    let dir = p.value(i, "dir").as_ref().and_then(vec3).unwrap_or(Vec3::NEG_Y);
    axes(dir, p.value(i, "spin").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32)
}
/// Drehung um die Wurfrichtung in Grad
fn spin(q: Quat) -> f32 {
    let (x, own) = (q * Vec3::X, axes(q * Vec3::NEG_Z, 0.0));
    x.dot(own * Vec3::Y).atan2(x.dot(own * Vec3::X)).to_degrees()
}
pub fn write(p: &mut Project, i: Item, q: Quat) -> Result<()> {
    p.set(i, "dir", round(q * Vec3::NEG_Z, 1000.0))?;
    p.set(i, "spin", json!((spin(q) as f64 * 10.0).round() / 10.0))
}
/// Auf eine Fläche mit dieser Normalen gelegt, um sich selbst gedreht wie bisher
pub fn onto(q: Quat, normal: Vec3) -> Quat {
    axes(-normal, spin(q))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_turn_survives_the_text() {
        for (dir, by) in [(Vec3::NEG_Y, 30.0), (Vec3::NEG_Z, -120.0), (Vec3::new(0.3, -0.5, 0.8), 75.0)] {
            let q = axes(dir, by);
            assert!((spin(q) - by).abs() < 0.01 && (q * Vec3::NEG_Z).distance(dir.normalize()) < 1e-4);
        }
    }
    #[test]
    fn it_lies_on_a_wall_as_it_lay_on_the_ground() {
        let q = onto(axes(Vec3::NEG_Y, 40.0), Vec3::X);
        assert!((q * Vec3::Z).distance(Vec3::X) < 1e-4 && (spin(q) - 40.0).abs() < 0.01);
    }
}
