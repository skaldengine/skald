//! Motor und Getriebe: Moment, Ladedruck, Begrenzer, wann geschaltet wird und wie weit die Kupplung greift.
use super::{Car, RPM};
use crate::{
    along,
    desc::{CarDesc, Shift},
    smooth,
};

/// Drehzahl zum Hochschalten bei Vollgas je Gang: wo der nächste mehr zieht
pub(super) fn points(d: &CarDesc) -> Vec<f32> {
    let g = &d.gearbox;
    let top = d.engine.limit * 0.985;
    let last = g.gears.len() - 1;
    (0..g.gears.len())
        .map(|k| {
            if k == last {
                return f32::MAX;
            }
            let drop = g.gears[k + 1] / g.gears[k];
            let mut r = d.engine.limit * 0.5;
            let step = (d.engine.limit * 0.02).min(25.0);
            while r < top && along(&d.engine.torque, r) > along(&d.engine.torque, r * drop) * drop {
                r += step;
            }
            r.min(top) * RPM
        })
        .collect()
}

impl Car {
    fn driven_radius(&self) -> f32 {
        let s = self.desc.drive.share();
        self.desc.front.radius * s + self.desc.rear.radius * (1.0 - s)
    }
    /// So schnell dreht der Eingang des Getriebes
    pub(super) fn gearbox_speed(&self) -> f32 {
        let (s, w) = (self.desc.drive.share(), &self.s.wheels);
        let axles = (w[0].spin + w[1].spin) * 0.5 * s + (w[2].spin + w[3].spin) * 0.5 * (1.0 - s);
        axles * self.desc.gearbox.ratio(self.s.gear)
    }
    /// Kleinster Gang, in dem der Motor bei diesem Tempo nicht überdreht
    pub(super) fn gear_for(&self, speed: f32) -> i32 {
        let g = &self.desc.gearbox;
        let turn = speed / self.driven_radius();
        let n = g.gears.len() as i32;
        (1..n).find(|k| turn * g.ratio(*k) < self.fixed.up[*k as usize - 1] * 0.88).unwrap_or(n)
    }
    /// Schalten, höchstens bis zum letzten Gang
    pub fn shift_to_gear(&mut self, gear: i32) {
        let gear = gear.clamp(-1, self.desc.gearbox.gears.len() as i32);
        // Kein Gang, der den Motor zerreißt
        let turn = self.s.vel.dot(self.forward()) / self.driven_radius();
        let wild = (turn * self.desc.gearbox.ratio(gear)).abs() > self.desc.engine.limit * RPM * 1.12;
        if gear == self.s.gear || self.s.shift > 0.0 || (wild && gear < self.s.gear) {
            return;
        }
        (self.s.next, self.s.shift) = (gear, self.desc.gearbox.shift.max(0.01));
        self.out.shifted = true;
    }
    pub(super) fn gearbox(&mut self, h: f32) {
        self.s.since += h;
        if self.s.shift > 0.0 {
            self.s.shift -= h;
            let swap = if self.desc.gearbox.kind == Shift::Dual { 0.5 } else { 0.4 };
            if self.s.shift <= self.desc.gearbox.shift * swap {
                self.s.gear = self.s.next;
            }
            self.s.since = 0.0;
            return;
        }
        if self.auto {
            self.choose(h);
        }
    }
    fn choose(&mut self, h: f32) {
        let (speed, p) = (self.speed(), self.pedals);
        let slow = self.s.vel.length() < 0.9;
        // Bremse im Stand gehalten: rückwärts. Gas: wieder vorwärts
        let back = slow && p.brake > 0.1 && p.throttle < 0.05 && self.s.gear > 0;
        self.s.hold = if back { self.s.hold + h } else { 0.0 };
        if self.s.hold > 0.22 {
            return self.shift_to_gear(-1);
        }
        if self.s.gear <= 0 {
            if p.throttle > 0.05 && speed > -0.9 {
                self.shift_to_gear(1);
            }
            return;
        }
        if self.s.air > 0.05 || p.hand > 0.3 {
            return;
        }
        let (gear, g) = (self.s.gear, &self.desc.gearbox);
        let k = gear as usize - 1;
        let turn = speed.max(0.0) / self.driven_radius();
        let real = turn * g.ratio(gear);
        // Wenig Gas: früh schalten. Beim Bremsen niedrig bleiben, für den Weg aus der Kurve
        let push = p.throttle.max(p.brake * 0.9);
        // Ohne Gas bleibt er wach: Vor der Kurve wird nicht hochgeschaltet, sondern Gang für Gang herunter
        let foot = p.throttle > 0.05;
        self.s.push = push.max(self.s.push - h * if foot { 0.25 } else { 0.05 });
        let push = self.s.push;
        let idle = self.desc.engine.idle * RPM;
        let up = (idle * 2.1)
            .max(self.fixed.up[k].min(self.desc.engine.limit * RPM) * (0.42 + 0.58 * smooth(0.1, 0.85, push)));
        let up = if k + 1 == g.gears.len() { f32::MAX } else { up };
        let spun = self.s.cut && self.s.since > 0.6 && real > up * 0.55;
        let foot = foot || self.s.engine >= self.fixed.up[k];
        if self.s.since > 0.25 && foot && p.brake < 0.1 && (self.s.engine >= up && real >= up * 0.9 || spun) {
            return self.shift_to_gear(gear + 1);
        }
        if gear > 1 && self.s.since > 0.16 {
            let lower = turn * g.ratio(gear - 1);
            let limit = self.fixed.up[k - 1] * (0.40 + 0.46 * smooth(0.1, 0.9, push));
            if lower < limit.max(idle * 1.5) {
                self.shift_to_gear(gear - 1);
            }
        }
    }
    /// Moment des Motors in Nm, dazu das bei Vollgas und im Schub. `foot`: Gas nach der Schlupfregelung
    pub(super) fn torque(&mut self, foot: f32, h: f32) -> [f32; 3] {
        let e = &self.desc.engine;
        // Die Lenkung eines Kettenfahrzeugs braucht im Stand Leistung
        let busy = if self.pivots() { 1.0 + 0.8 * self.pedals.steer.abs() } else { 1.0 };
        let (idle, limit) = (e.idle * RPM * busy, e.limit * RPM);
        let w = self.s.engine;
        let mut gas = foot;
        if e.electric {
            // Ohne Leerlauf, im Schub bremst der Motor
            let back = -e.drag * (1.0 - gas).powi(2) * (w.abs() / limit).min(1.0).sqrt();
            let end = smooth(1.02, 0.98, w.abs() / limit);
            let full = along(&e.torque, w.abs() / RPM) * end;
            let full = full * (1.0 - self.hurt.power);
            return [full * gas + back, full, 0.0];
        }
        if self.s.shift > 0.0 && self.desc.gearbox.kind != Shift::Dual {
            // Zwischengas zum neuen Gang, beim Hochschalten Gas weg
            let g = self.desc.gearbox.ratio(self.s.next);
            let there = self.speed() / self.driven_radius() * g;
            gas = ((there - w) / (limit * 0.08)).clamp(0.0, 1.0);
        }
        self.s.cut = if self.s.cut { w > limit * 0.985 } else { w > limit };
        if self.s.cut {
            gas = 0.0;
        }
        self.out.cut |= self.s.cut;
        if !self.fed() {
            let drag = e.drag * (0.25 + 0.75 * (w / limit).max(0.0));
            return [-drag, 0.0, drag];
        }
        // Leerlauf halten
        gas = gas.max(((idle * 1.02 - w) / (idle * 0.12)).clamp(0.0, 0.7));
        let mut full = along(&e.torque, w / RPM) * (1.0 - self.hurt.power);
        if let Some(t) = e.turbo {
            let there = gas * smooth(t.from * 0.5, t.from * 1.25, w / RPM);
            let lag = if there > self.s.boost { t.lag } else { 0.12 };
            self.out.blow |= self.s.boost > 0.6 && gas < 0.1;
            self.s.boost += (there - self.s.boost) * (1.0 - (-h / lag.max(0.01)).exp());
            full *= 1.0 - t.share + t.share * self.s.boost;
        }
        let drag = e.drag * (0.25 + 0.75 * (w / limit).max(0.0));
        self.burn(full * gas * w, h);
        [full * gas - drag * (1.0 - gas), full, drag]
    }
    /// So viel Moment hält die Kupplung gerade
    pub(super) fn clutch(&self, foot: f32) -> f32 {
        let (e, g) = (&self.desc.engine, &self.desc.gearbox);
        let most = self.fixed.peak * 1.9;
        if self.s.gear == 0 || self.pivots() {
            return 0.0;
        }
        if e.electric {
            return most * 2.0;
        }
        if self.s.shift > 0.0 {
            return if g.kind == Shift::Dual { self.fixed.peak * 1.35 } else { 0.0 };
        }
        // Beim Anfahren schleift sie so, dass der Motor bei gutem Moment bleibt
        let idle = e.idle * RPM;
        let limit = e.limit * RPM;
        let start = idle + (limit * 0.52 - idle).max(idle * 0.3) * (0.25 + 0.75 * foot);
        let w = self.s.engine;
        let slip = self.fixed.peak * ((w - idle * 1.05) / (start - idle)).clamp(0.0, 1.2).powi(2);
        let near = smooth(0.78, 0.96, self.gearbox_speed() / w.max(1.0)) * smooth(idle * 0.8, idle * 1.02, w);
        slip.max(most * near) * (1.0 - self.pedals.clutch.clamp(0.0, 1.0))
    }
}
