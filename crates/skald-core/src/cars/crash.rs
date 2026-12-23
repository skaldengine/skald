//! Stöße: Was die Physik der Engine am Tempo geändert hat, geht zurück ins Auto. Harte Stöße hinterlassen Schäden.
use super::{Garage, tick::SOFT};
use crate::{
    fx::FxDesc,
    world::{Event, World, is_plant},
};
use glam::Vec3;
use skald_drive::desc::Side;

impl Garage {
    pub(super) fn crashes(&mut self, w: &mut World) {
        let ids: Vec<u32> = self.cars.keys().copied().collect();
        for id in ids {
            let dice = (self.dice() % 1000) as f32 / 1000.0;
            let Some(v) = self.cars.get_mut(&id) else { continue };
            v.since_crash += w.dt;
            v.bang = (v.bang - w.dt * 3.0).max(0.0);
            if v.led {
                continue;
            }
            let Some((vel, spin)) = w.phys.velocity(id) else { continue };
            let (_, _, was, turned) = v.sent;
            let (dv, dw) = (vel - was, spin - turned);
            let all = w.phys.crashes(id);
            if all.is_empty() && dv.length_squared() < 1e-6 {
                continue;
            }
            // Ein dünner Baum bricht und nimmt nur so viel Schwung mit, wie sein Stamm hielt
            let push = dv.length() * v.make.desc.mass;
            let held = all.iter().find_map(|c| w.break_plant(c.with, was, push)).unwrap_or(1.0);
            let (dv, dw) = (dv * held, dw * held);
            // Mit Hilfen kippt ein Stoß den Wagen weniger: Rennen enden selten auf dem Dach
            let up = v.car.s.rot * Vec3::Y;
            let yaw = up * dw.dot(up);
            let lift = up * dv.dot(up).max(0.0);
            v.car.bump(dv - lift * self.help * 0.6, yaw + (dw - yaw) * (1.0 - self.help * 0.7));
            let Some(e) = w.get(id) else { continue };
            // Ort nach dem Stoß, wie ihn die Engine sieht
            let (pos, rot) = (e.pos, e.rot);
            v.car.shift_to(pos, rot);
            let Some(c) = all.first().copied() else { continue };
            // Was nachgab, etwa ein Zaun, tut weniger weh als eine Mauer: Es zählt, was das Auto an Tempo verlor
            let hard = (c.impulse / v.make.desc.mass).min(dv.length() * 1.5 + 0.05);
            let side = Side::of(rot.inverse() * (c.pos - v.car.s.pos.as_vec3()), v.make.desc.half());
            // Schleifen sprüht Funken. Es zählt nur, wie schnell beide aneinander vorbei gleiten
            let past = was - w.phys.velocity(c.with).map_or(Vec3::ZERO, |v| v.0);
            let flat = past - c.normal * past.dot(c.normal);
            let rub = flat.length();
            if rub > 6.0 && hard > SOFT * w.dt {
                if !is_plant(c.with) {
                    sparks(w, c.pos, c.normal, flat, (rub / 30.0).min(1.0));
                }
                v.scars.hit(side, (rub / 30.0).min(1.5) * w.dt * 0.35);
            }
            if hard < 0.7 || v.since_crash < 0.12 {
                continue;
            }
            v.since_crash = 0.0;
            v.bang = (hard / 6.0).min(1.0).max(v.bang);
            v.damage = (v.damage + ((hard - 1.5).max(0.0) / 22.0).powf(1.3)).min(1.0);
            v.scars.hit(side, ((hard - 0.4) * 0.09).clamp(0.02, 0.8));
            let out = -(c.normal - Vec3::Y * c.normal.y).normalize_or(Vec3::X);
            let mut gone: Vec<(String, u32)> = vec![];
            if let Some((name, thing)) = v.cabin.strike(&v.make.desc, hard, side) {
                splinters(w, c.pos, was);
                gone.push((name.into(), thing));
            }
            for (k, p) in v.parts.iter_mut().enumerate() {
                if p.desc.side == side
                    && p.strike(w, hard, -out, v.car.s.vel, v.car.s.spin, (dice + k as f32 * 0.37).fract())
                {
                    gone.push((p.desc.name.clone(), p.thing));
                }
            }
            let holds = v.make.desc.cabin.glass_holds;
            if holds > 0.0 && hard >= holds && v.cabin.burst(w, id, &v.car, was) {
                gone.push(("glass".into(), v.cabin.glass));
            }
            for (name, thing) in gone {
                w.events.push(Event::Note { kind: "part", who: id, by: thing, pos: c.pos, name, value: hard });
            }
            let name = [c.normal.x, c.normal.y, c.normal.z].map(|x| format!("{x:.3}")).join(" ");
            // Ein Baum ist kein Ding, das ein Skript anfassen könnte
            let by = if is_plant(c.with) { 0 } else { c.with };
            w.events.push(Event::Note { kind: "crash", who: id, by, pos: c.pos, name, value: hard });
            sparks(w, c.pos, c.normal, flat * 0.5, (hard / 8.0).min(1.0));
        }
    }
    pub fn repair(&mut self, id: u32, w: &mut World) {
        let Some(v) = self.cars.get_mut(&id) else { return };
        (v.damage, v.scars) = (0.0, Default::default());
        v.car.renew();
        v.parts.iter_mut().for_each(|p| p.mend(w));
        v.cabin.mend(w);
    }
}
/// Splitter der Lampen, die mit dem Auto weiterfliegen
fn splinters(w: &mut World, at: Vec3, flow: Vec3) {
    let d = FxDesc {
        kind: "brocken".into(),
        pos: at,
        area: Vec3::new(0.3, 0.15, 0.3),
        vel: flow * 0.8 + Vec3::Y * 1.5,
        spread: 2.2,
        size: 0.008,
        life: 1.4,
        gravity: 9.8,
        drag: 0.3,
        color: [0.75, 0.86, 0.84, 1.0],
        ..Default::default()
    };
    w.puff(&d, 40);
}
pub(super) fn sparks(w: &mut World, at: Vec3, n: Vec3, flow: Vec3, much: f32) {
    let d = FxDesc {
        kind: "funke".into(),
        pos: at,
        area: Vec3::splat(0.05),
        vel: flow * 0.55 + n * 1.5 + Vec3::Y * 1.2,
        spread: 1.6 + 2.0 * much,
        size: 0.012,
        life: 0.45 + 0.3 * much,
        gravity: 9.8,
        drag: 0.4,
        color: [1.0, 0.72, 0.38, 1.0],
        ..Default::default()
    };
    w.puff(&d, (3.0 + much * 14.0) as u32);
}
