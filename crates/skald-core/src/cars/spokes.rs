use super::Garage;
use crate::world::World;
use glam::{Mat4, Quat};

const MOST: f32 = std::f32::consts::PI / 6.0;

fn behind(now: Quat, over: bool, turned: f32) -> Option<Quat> {
    let way = if over { -1.0 } else { 1.0 };
    (turned.abs() > MOST).then(|| now * Quat::from_rotation_x(way * MOST.copysign(turned)))
}
impl Garage {
    pub(super) fn passed(&self, dt: f32) -> f32 {
        self.tape.as_ref().and_then(|t| t.passed()).unwrap_or(dt)
    }
}
impl World {
    pub(crate) fn calm_wheels(&mut self, dt: f32) {
        let Some(g) = &self.garage else { return };
        let dt = g.passed(dt);
        let over = |v: &super::Vehicle, i: usize| i.is_multiple_of(2) && v.make.desc.axle(i).turns_over(true);
        let turning = |v: &super::Vehicle, i: usize| (v.wheels[i], over(v, i), v.car.s.wheels[i].spin * dt);
        let fast = g.cars.values().flat_map(|v| (0..4).map(move |i| turning(v, i)));
        let fast: Vec<_> = fast.filter(|(id, _, turned)| *id > 0 && turned.abs() > MOST).collect();
        for (id, over, turned) in fast {
            let Some(e) = self.get_mut(id).filter(|e| e.prev != e.xform()) else { continue };
            if let Some(q) = behind(e.rot, over, turned) {
                e.prev = Mat4::from_scale_rotation_translation(e.scale, q, e.prev.w_axis.truncate());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn a_fast_wheel_was_a_twelfth_of_a_turn_back_on_the_side_it_comes_from() {
        let aim = Quat::from_rotation_y(0.4);
        for over in [true, false] {
            let side = if over { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
            let pose = |turn: f32| aim * Quat::from_rotation_x(-turn) * side;
            for turned in [0.6, 2.5, 4.0, 9.0, -0.6, -4.0] {
                let was = behind(pose(turned), over, turned).unwrap();
                let wanted = pose(turned - MOST.copysign(turned));
                assert!(was.dot(wanted).abs() > 0.99999, "turned over {over}, turned by {turned}");
                let rim = |q: Quat| q * Vec3::new(0.0, 0.3, 0.0);
                assert!(rim(pose(turned)).distance(rim(was)) < 0.16);
            }
            assert!(behind(pose(0.5), over, 0.5).is_none() && behind(pose(-0.5), over, -0.5).is_none());
        }
    }
}
