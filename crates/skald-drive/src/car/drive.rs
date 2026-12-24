//! Antriebsstrang als Reihe von Bindungen: Kupplung, Differenziale, Sperren, Bremsen. Jede gleicht zwei Drehzahlen so
//! weit an, wie ihr Moment reicht, aber nie darüber hinaus. So bleibt er auch bei großen Schritten ruhig.
use super::{Car, wheel::Roll};
use crate::desc::LockDesc;

impl Car {
    /// Neue Drehzahlen der Räder. `extra`: Bremsmoment der Stabilitätshilfe
    pub(super) fn driveline(&mut self, rolls: &mut [Roll; 4], extra: [f32; 4], h: f32) {
        let (foot, brake) = self.feet();
        let gas = foot * self.s.traction;
        let [torque, full, drag] = self.torque(gas, h);
        self.out.load += torque / self.fixed.peak;
        let d = self.desc.clone();
        let share = d.drive.share();
        let ratio = d.gearbox.ratio(self.s.gear);
        // Räder frei: Der Reifen wehrt sich gegen jede Änderung
        let mut spin = [0.0; 4];
        let mut ease = [0.0; 4];
        for i in 0..4 {
            let r = &rolls[i];
            ease[i] = h / (self.fixed.wheel_inertia[i / 2] + h * r.grab * r.radius);
            spin[i] = self.s.wheels[i].spin - ease[i] * r.f.x * r.radius;
        }
        let part = [share * 0.5, share * 0.5, (1.0 - share) * 0.5, (1.0 - share) * 0.5];
        // Motor und Kupplung
        let motor = h / d.engine.inertia;
        let mut engine = self.s.engine + torque * motor;
        let mut through = 0.0;
        if ratio != 0.0 {
            let input: f32 = (0..4).map(|i| part[i] * spin[i]).sum::<f32>() * ratio;
            let give: f32 = (0..4).map(|i| (part[i] * ratio).powi(2) * ease[i]).sum();
            let most = self.clutch(foot).max(0.0);
            // Ein Motorrad hat eine Kupplung, die rutscht, bevor der Motor beim Bremsen das leichte Hinterrad blockiert
            let back = if d.lean.is_some() {
                let driven = (0..4).filter(|i| part[*i] > 0.0).map(|i| rolls[i].most * rolls[i].radius);
                (driven.sum::<f32>() * 0.4 * d.gearbox.efficiency / ratio.abs()).clamp(0.0, most)
            } else {
                most
            };
            let hold = ((engine - input) / (motor + give)).clamp(-back, most);
            engine -= hold * motor;
            // Was die Zahnräder fressen, fehlt auf dem Weg in beide Richtungen
            let e = d.gearbox.efficiency;
            through = hold * ratio * if hold > 0.0 { e } else { 1.0 / e };
            (0..4).for_each(|i| spin[i] += through * part[i] * ease[i]);
        }
        self.s.engine = engine.clamp(if d.engine.electric { -9.0e3 } else { 0.0 }, 3.0e3);
        // Sperren
        let front = [0, 1];
        let rear = [2, 3];
        let pull = through * ratio.signum();
        lock(&mut spin, &ease, &front, &[], &d.drive.front, pull * share);
        lock(&mut spin, &ease, &rear, &[], &d.drive.rear, pull * (1.0 - share));
        if share > 0.0 && share < 1.0 {
            lock(&mut spin, &ease, &front, &rear, &d.drive.centre, pull);
        }
        let belts = d.belts.is_some();
        if belts {
            self.tie(&mut spin, &ease);
            self.twist(&mut spin, &ease, rolls);
        }
        // Bremsen
        let hand = self.pedals.hand.clamp(0.0, 1.0) * d.brakes.hand;
        let assist = if d.brakes.abs { 1.0 } else { self.help.abs };
        for i in 0..4 {
            let r = &rolls[i];
            let bias = if i < 2 { d.brakes.balance } else { 1.0 - d.brakes.balance };
            let want = brake * d.brakes.torque * bias * 0.5;
            let mut press = want;
            if assist > 0.0 && r.flow.x.abs() > 1.6 && want > 0.0 {
                // So viel verträgt der Reifen mit Reserve: Eine echte Regelung erreicht gut neun Zehntel
                let best = r.most * r.radius * (1.0 + 2.5 * (0.63 - r.rho)).max(0.0);
                press += (want.min(best) - want) * assist;
            }
            let w = &mut self.s.wheels[i];
            w.abs = if want > 1.0 { press / want } else { 1.0 };
            self.out.abs = self.out.abs.max(if want > 1.0 { 1.0 - w.abs } else { 0.0 });
            // `max` macht aus dem, was keine Zahl ist, eine 0, und `clamp` verlangt eine
            let stop = (press + if i >= 2 { hand * 0.5 } else { 0.0 } + extra[i] + r.load * r.radius * r.drag).max(0.0);
            let need = spin[i] / ease[i];
            spin[i] -= need.clamp(-stop, stop) * ease[i];
        }
        if belts {
            self.tie(&mut spin, &ease);
        }
        for i in 0..4 {
            let (r, w) = (&mut rolls[i], &mut self.s.wheels[i]);
            let more = spin[i] - w.spin;
            r.f.x += r.grab * more;
            w.bend.x += r.store * more;
            let l = r.f.length();
            if l > r.most {
                r.f *= r.most / l.max(1e-6);
            }
        }
        self.grip_control(rolls, &part, ratio, [foot, full, drag], h);
        (0..4).for_each(|i| self.s.wheels[i].spin = spin[i]);
    }
    /// Schlupfregelung: nur so viel Gas, wie die Reifen auf die Straße bringen
    fn grip_control(&mut self, rolls: &[Roll; 4], part: &[f32; 4], ratio: f32, now: [f32; 3], h: f32) {
        let [foot, full, drag] = now;
        let k = self.help.traction;
        let mut want = 1.0;
        if k > 0.0 && foot > 0.05 && ratio != 0.0 {
            let hold: f32 = (0..4)
                .filter(|i| part[*i] > 0.0)
                .map(|i| rolls[i].most * rolls[i].radius * (1.0 + 2.2 * (0.95 - rolls[i].rho)).clamp(0.0, 1.6))
                .sum();
            // Moment am Motor, das dazu gehört, und das Gas, das es gerade gibt
            let need = hold / (ratio.abs() * self.desc.gearbox.efficiency);
            want = ((need + drag) / ((full + drag).max(1.0) * foot)).clamp(0.04, 1.0);
            want = 1.0 + (want - 1.0) * k;
        }
        let t = &mut self.s.traction;
        *t += (want - *t) * (1.0 - (-h / 0.025f32).exp());
        self.out.traction = self.out.traction.max(1.0 - *t);
    }
}

/// Zwei Seiten aneinander binden, höchstens mit dem Moment der Sperre
pub(super) fn lock(spin: &mut [f32; 4], ease: &[f32; 4], a: &[usize; 2], b: &[usize], l: &LockDesc, torque: f32) {
    let most = (l.preload + torque.abs() * if torque >= 0.0 { l.power } else { l.coast }).max(0.0);
    if most <= 0.0 {
        return;
    }
    if b.is_empty() {
        let [i, j] = *a;
        let t = ((spin[i] - spin[j]) / (ease[i] + ease[j])).clamp(-most, most);
        spin[i] -= t * ease[i];
        spin[j] += t * ease[j];
    } else {
        let mean = |s: &[f32; 4], w: &[usize]| w.iter().map(|i| s[*i]).sum::<f32>() / w.len() as f32;
        let give = |w: &[usize]| w.iter().map(|i| ease[*i]).sum::<f32>() * 0.25;
        let t = ((mean(spin, a) - mean(spin, b)) / (give(a) + give(b))).clamp(-most, most) * 0.5;
        a.iter().for_each(|i| spin[*i] -= t * ease[*i]);
        b.iter().for_each(|i| spin[*i] += t * ease[*i]);
    }
}
