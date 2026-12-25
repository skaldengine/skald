//! Haltung nach dem Weg: Der Körper federt Stufen ab, die Füße ertasten, worauf sie stehen. Keine Figur braucht dafür
//! die Haltung einer anderen, deshalb rechnen alle gleichzeitig.
use super::far::Sight;
use crate::{
    anim::{
        Input, Probe, Stand,
        motion::{Crowd, Go},
    },
    assets::Height,
    phys::{Ground, Phys},
    traverse::{afar, pivot},
    world::{Entity, World},
};
use glam::{Quat, Vec3};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering::Relaxed},
};

/// Weiter weg von der Kamera genügt den Füßen die Ebene, auf der die Figur steht. Meter bei Größe 1
pub(super) const FINE: f32 = 45.0;

/// Eine Figur, die gegangen ist und jetzt ihre Haltung braucht
pub(super) struct Job {
    /// Stelle in `World::entities`
    pub i: usize,
    /// Es liegen feste Körper in Reichweite
    pub near: bool,
    /// Wirkliche Geschwindigkeit
    pub real: Vec3,
    pub look: Option<Vec3>,
}
/// Was alle gemeinsam ansehen
struct Around<'a> {
    dt: f32,
    /// Niemand sieht hin: ohne Stoff
    bare: bool,
    wind: Vec3,
    sight: Sight,
    crowd: Option<Arc<Crowd>>,
    phys: &'a Phys,
    height: Option<&'a Height>,
}

impl World {
    /// Alle Haltungen. `jobs` aufsteigend nach ihrer Stelle. Gibt zurück, wie viele neu gerechnet wurden
    pub(super) fn pose_all(&mut self, jobs: &[Job], wind: Vec3) -> u32 {
        let sight = Sight::of_world(self);
        let a = Around {
            dt: self.dt,
            bare: self.blind && !self.seen,
            wind,
            crowd: sight.measures().then(|| self.crowd.clone()),
            sight,
            phys: &self.phys,
            height: self.height.as_deref(),
        };
        let mut all: Vec<_> = self.entities.pick(jobs.iter().map(|j| j.i)).into_iter().zip(jobs).collect();
        // Dieser Kern rechnet mit, statt zu warten, bis ein anderer aufwacht
        let new = AtomicU32::new(0);
        skald_work::each_with(&mut all, 2, |_, (e, j)| {
            new.fetch_add(a.pose(e, j) as u32, Relaxed);
        });
        let shares = a.crowd.is_some();
        drop(a);
        if shares && let Some(c) = Arc::get_mut(&mut self.crowd) {
            c.add(all.iter_mut().filter_map(|(e, _)| e.char.as_mut()?.anim.gift()), self.time as f32);
        }
        new.into_inner()
    }
    /// Nur diese eine, sofort
    pub(crate) fn pose(&mut self, i: usize, near: bool, real: Vec3, look: Option<Vec3>, wind: Vec3) {
        self.pose_all(&[Job { i, near, real, look }], wind);
    }
}
impl Around<'_> {
    fn pose(&self, e: &mut Entity, j: &Job) -> bool {
        let Self { wind, phys, height, .. } = *self;
        let Job { near, real, look, .. } = *j;
        let (pos, s) = (e.pos, e.scale.x);
        let (far, id, visible) = (self.sight.of(e), e.id, e.visible);
        let c = e.char.as_mut().unwrap();
        let place = Stand { pos, yaw: c.yaw, scale: s };
        let Some(dt) = c.anim.due(far.every, id, self.dt, place) else { return false };
        if far.share
            && let Some(crowd) = &self.crowd
        {
            c.anim.join(crowd);
        }
        // Füße sinken fast so tief ein, wie ihr Abdruck ist
        let sink = c.desc.print[2] * 0.8 * s;
        let st = c.stance.clone();
        let step = c.step(s);
        let mut foot = phys.footing(height, id);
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
        let most = 0.4 * s.abs();
        let plane = |x: f32, z: f32| {
            let n = st.normal;
            let y = pos.y - ((n.x * (x - pos.x) + n.z * (z - pos.z)) / n.y.max(0.3)).clamp(-most, most);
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
        let fine = near && visible && c.solid && far.away < FINE;
        let lean = c.marks.lean.map(|q| afar(q, c.yaw, c.anim.running().map(|r| r.name)));
        let input = Input {
            pos: pos + Vec3::Y * st.ease + c.slip + lean.map_or(Vec3::ZERO, |(h, _)| pivot(h.body, s)),
            yaw: c.yaw,
            scale: s,
            vel: Vec3::new(real.x, 0.0, real.z),
            look,
            wind,
            airborne: lean.is_some() || !c.grounded && !st.sliding,
            second: c.desc.weapon.as_ref().map_or(0.115, |w| w.second),
            on: st.on,
            go: Go { want: c.wish(), accel: c.grip(), face: c.heading.take(), up: real.y },
            narrow: c.travel.as_ref().map_or(0.0, |t| t.narrow),
            hold: lean.map(|l| l.0).or(c.marks.hands),
            afloat: if st.float { 1.0 } else { lean.map_or(0.0, |l| l.1) },
            flies: st.fly,
            coarse: far.coarse,
            bare: self.bare,
            ..Default::default()
        };
        let probe: Option<Probe> = if fine { Some(&probe) } else { None };
        if st.on != 0 {
            c.anim.solve(&input, dt, &plane, probe)
        } else {
            c.anim.solve(&input, dt, &soil, probe)
        }
        c.anim.rested(place, far.coarse >= 1.0);
        true
    }
}
