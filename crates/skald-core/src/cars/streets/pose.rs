//! Wo ein Auto auf seiner Spur steht: Beide Achsen folgen der Spur, und in der Nähe stehen sie auf dem, was wirklich da ist.
use super::Streets;
use crate::world::World;
use glam::{Mat3, Quat, Vec3};

/// Weiter weg von der Spur ist es nicht die Straße, m
const NEAR: f32 = 0.7;

impl Streets {
    pub(super) fn pose(&self, w: &World, i: usize, fine: bool) -> (Vec3, Quat) {
        let a = &self.flow.agents[i];
        let half = self.sorts[a.kind as usize].make.desc.wheelbase * 0.5;
        let axle = |by: f32| a.spot(&self.flow.net, by).0;
        let (mut front, mut rear) = (axle(half), axle(-half));
        let mut up = Vec3::Y;
        if fine {
            let stand = |p: &mut Vec3| {
                let g = w.below(p.x, p.z, p.y + NEAR);
                let fits = (g.y - p.y).abs() < NEAR;
                if fits {
                    p.y = g.y;
                }
                if fits { g.normal } else { Vec3::Y }
            };
            let tilt = stand(&mut front) + stand(&mut rear);
            up = tilt.normalize_or(Vec3::Y);
        }
        ((front + rear) * 0.5, facing(front - rear, up))
    }
}
/// Nach vorn schauen, oben so gut es geht in diese Richtung
pub(super) fn facing(ahead: Vec3, up: Vec3) -> Quat {
    let back = -ahead.normalize_or(Vec3::NEG_Z);
    let right = up.cross(back).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(right, back.cross(right), back))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_faces_ahead_and_leans_with_the_road() {
        let q = facing(Vec3::new(3.0, 1.0, -4.0), Vec3::Y);
        assert!((q * Vec3::NEG_Z).distance(Vec3::new(3.0, 1.0, -4.0).normalize()) < 1e-5);
        assert!((q * Vec3::X).y.abs() < 1e-5, "it leans on a level road");
        let bank = facing(Vec3::NEG_Z, Vec3::new(-0.1, 1.0, 0.0).normalize());
        assert!((bank * Vec3::X).y > 0.05);
    }
}
