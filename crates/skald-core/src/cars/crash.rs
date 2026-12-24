//! Stöße: Was die Physik der Engine am Tempo geändert hat, geht zurück ins Auto. Harte Stöße hinterlassen Schäden.
use super::{Garage, Vehicle, tick::SOFT};
use crate::{
    fx::FxDesc,
    phys::Crash,
    world::{Event, World, is_plant},
};
use glam::Vec3;
use skald_drive::desc::Side;

/// So lange liegt es auf etwas Losem, bis es darüber rutscht, s, und so schwer darf das sein, gemessen am Auto
const AGROUND: (f32, f32) = (1.0, 0.3);

impl Vehicle {
    /// Räder spüren nur Festes. Liegt es mit dem Bauch auf einem abgerissenen Teil oder einem umgefahrenen Stamm, drehen
    /// sie in der Luft, und von allein käme es nie weg. Will es fort, gibt das Ding nach einer Sekunde nach
    fn slide_off(&mut self, w: &mut World, all: &[Crash], cars: &[u32]) {
        let p = &self.car.pedals;
        let tries = !self.held && p.throttle.max(p.brake) > 0.2 && self.car.speed().abs() < 1.5;
        let hangs = self.car.out.wheels.iter().filter(|o| !o.touching).count() >= 2;
        let under = |c: &&Crash| c.normal.y > 0.5 && !cars.contains(&c.with);
        if !tries || !hangs || !all.iter().any(|c| under(&c)) {
            // Es schaukelt darauf: Ein Augenblick ohne Berührung zählt noch nicht als frei
            self.aground = (self.aground - w.dt * 0.25).max(0.0);
            return;
        }
        self.aground += w.dt;
        if self.aground > AGROUND.0 {
            self.aground = 0.0;
            let most = self.make.desc.mass * AGROUND.1;
            all.iter().filter(under).for_each(|c| w.phys.let_cars_over(c.with, most));
        }
    }
    /// Ein Stoß ändert Tempo und Drehung. Mit Hilfen kippt er den Wagen weniger: Rennen enden selten auf dem Dach
    pub(super) fn knock(&mut self, dv: Vec3, dw: Vec3, help: f32) {
        let up = self.car.s.rot * Vec3::Y;
        let yaw = up * dw.dot(up);
        let lift = up * dv.dot(up).max(0.0);
        self.car.bump(dv - lift * help * 0.6, yaw + (dw - yaw) * (1.0 - help * 0.7));
    }
}
impl Garage {
    pub(super) fn crashes(&mut self, w: &mut World) {
        let ids: Vec<u32> = self.cars.keys().copied().collect();
        for &id in &ids {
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
            let mut all = w.phys.crashes(id);
            v.slide_off(w, &all, &ids);
            let mut lost = 0.0;
            if !all.is_empty() || dv.length_squared() >= 1e-6 {
                // Ein dünner Baum bricht und nimmt nur so viel Schwung mit, wie sein Stamm hielt
                let push = dv.length() * v.make.desc.mass;
                let held = all.iter().find_map(|c| w.break_plant(c.with, was, push)).unwrap_or(1.0);
                v.knock(dv * held, dw * held, self.help);
                lost = dv.length() * held;
                let Some(e) = w.get(id) else { continue };
                // Ort nach dem Stoß, wie ihn die Engine sieht
                v.car.shift_to(e.pos, e.rot);
            }
            // Wände, die es bei einzelnen Eingaben traf, hat es schon hinter sich
            if let Some(a) = &mut v.ahead {
                all.append(&mut a.knocks);
                all.sort_by(|a, b| b.impulse.total_cmp(&a.impulse));
                lost = std::mem::take(&mut a.lost).max(lost);
            }
            let rot = v.car.s.rot;
            let Some(c) = all.first().copied() else { continue };
            // Was nachgab, etwa ein Zaun, tut weniger weh als eine Mauer: Es zählt, was das Auto an Tempo verlor
            let hard = (c.impulse / v.make.desc.mass).min(lost * 1.5 + 0.05);
            let at = rot.inverse() * (c.pos - v.car.s.pos.as_vec3());
            let side = Side::of(at, v.make.desc.half());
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
            if v.make.desc.lean.is_some_and(|l| l.throws > 0.0 && hard >= l.throws) && self.help < 1.0 {
                v.car.s.down = true;
            }
            v.bang = (hard / 6.0).min(1.0).max(v.bang);
            v.damage = (v.damage + ((hard - 1.5).max(0.0) / 22.0).powf(1.3)).min(1.0);
            v.scars.hit(side, ((hard - 0.4) * 0.09).clamp(0.02, 0.8));
            v.wounds.hit(side, hard, at / v.make.desc.half());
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
        (v.damage, v.scars, v.wounds) = (0.0, Default::default(), Default::default());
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
