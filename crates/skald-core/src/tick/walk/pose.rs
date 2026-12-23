//! Haltung nach dem Weg: Der Körper federt Stufen ab, die Füße ertasten, worauf sie stehen.
use crate::{
    anim::{Input, Probe, motion::Go},
    phys::Ground,
    world::World,
};
use glam::{Quat, Vec3};

/// Weiter weg von der Kamera genügt den Füßen die Ebene, auf der die Figur steht. Meter bei Größe 1
pub(super) const FINE: f32 = 45.0;

impl World {
    /// `near`: es liegen feste Körper in Reichweite. `real`: wirkliche Geschwindigkeit
    pub(crate) fn pose(&mut self, i: usize, near: bool, real: Vec3, look: Option<Vec3>, wind: Vec3) {
        let (dt, eye, bare) = (self.dt, self.eye(self.entities[i].pos), self.blind && !self.seen);
        let Self { entities, phys, height, .. } = self;
        let e = &mut entities[i];
        let (pos, s) = (e.pos, e.scale.x);
        let c = e.char.as_mut().unwrap();
        // Füße sinken fast so tief ein, wie ihr Abdruck ist
        let sink = c.desc.print[2] * 0.8 * s;
        let st = c.stance.clone();
        let step = c.step(s);
        let mut foot = phys.footing(height.as_deref(), e.id);
        foot.near = near;
        // In einer Höhle liegt das Gelände über ihr
        let cave = foot.inside(pos);
        let soil = |x: f32, z: f32| {
            let g = foot.terrain(x, z);
            if cave && g.y > pos.y {
                return (pos.y - sink, st.normal);
            }
            (g.y - sink, g.normal)
        };
        // Auf einem Körper: die Ebene unter ihr, für den Umhang und für ferne Figuren
        let plane = |x: f32, z: f32| {
            let n = st.normal;
            let y = pos.y - ((n.x * (x - pos.x) + n.z * (z - pos.z)) / n.y.max(0.3)).clamp(-0.4 * s, 0.4 * s);
            let g = soil(x, z);
            if g.0 > y { g } else { (y, n) }
        };
        // Tiere setzen keinen Fuß durch eine Wand: vom Bauch über ihm schräg hinab bis kurz über den Boden
        let (ahead, hip) = (Quat::from_rotation_y(c.yaw.to_radians()) * Vec3::NEG_Z, c.anim.rig.unit() * s);
        let beast = c.anim.rig.beast.is_some();
        let wall = |x: f32, z: f32, g: Ground| {
            if !beast {
                return g;
            }
            let along = (Vec3::new(x, pos.y, z) - pos).dot(ahead);
            let belly = pos.lerp(Vec3::new(x, g.y, z), 0.5).y + hip * 0.55;
            Ground { free: foot.clear((pos + ahead * along).with_y(belly), Vec3::new(x, g.y + 0.1 * hip, z)), ..g }
        };
        let probe = |x: f32, z: f32, away: f32| {
            // In kurzen Stücken dorthin, so findet er die Stufe weiter oben, aber nie die Brücke über ihm
            let (up, far) = (step * 1.25 + 0.02, (away * 0.8).min(1.2 * s));
            let n = (away / (0.35 * s)).ceil().max(1.0);
            let mut y = pos.y;
            for k in 1..n as usize {
                let at = pos.lerp(Vec3::new(x, 0.0, z), k as f32 / n);
                let g = foot.top(at.x, at.z, y + up, up * 2.0);
                y = if (g.y - y).abs() <= up { g.y } else { y };
            }
            let g = foot.top(x, z, y + up, step * 2.4 + 2.0 * far);
            let g = wall(x, z, g);
            match g.entity {
                0 if st.on != 0 && g.y < pos.y - step * 1.4 - far => {
                    Ground { y: pos.y, normal: Vec3::Y, entity: st.on, free: 1.0 }
                }
                0 => Ground { y: g.y - sink, ..g },
                _ => g,
            }
        };
        let fine = near && e.visible && c.solid && eye.distance(pos) < FINE * s;
        let input = Input {
            pos: pos + Vec3::Y * st.ease + c.slip,
            yaw: c.yaw,
            scale: s,
            vel: Vec3::new(real.x, 0.0, real.z),
            look,
            wind,
            airborne: !c.grounded && !st.sliding,
            second: c.desc.weapon.as_ref().map_or(0.115, |w| w.second),
            on: st.on,
            go: Go { want: c.want, accel: c.desc.accel, face: c.heading.take() },
            narrow: c.travel.as_ref().map_or(0.0, |t| t.narrow),
            hold: c.marks.hands,
            bare,
            ..Default::default()
        };
        let probe: Option<Probe> = if fine { Some(&probe) } else { None };
        if st.on != 0 { c.anim.solve(&input, dt, &plane, probe) } else { c.anim.solve(&input, dt, &soil, probe) }
    }
}
