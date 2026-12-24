//! Motorräder: Aus der Lenkung wird eine Schräglage, aus der Schräglage der Bogen. Der Fahrer hält das Gleichgewicht mit
//! einem Moment um die Längsachse, das begrenzt ist. Reicht es nicht, weil ein Reifen rutscht, liegt er.
use super::{Car, body::Push, wheel::Roll};
use crate::{G, smooth, surface::Surfaces};
use glam::{Mat3, Vec3};

impl Car {
    /// Schräglage gegen das Lot, nach rechts positiv
    pub fn slant(&self) -> f32 {
        let (right, up) = (self.s.rot * Vec3::X, self.s.rot * Vec3::Y);
        (-right.y).atan2(up.y)
    }
    /// So weit darf er es gerade legen: bis zu den Rasten, mit Hilfe nur so weit, wie die Reifen halten
    fn deepest(&self) -> f32 {
        let Some(l) = &self.desc.lean else { return 0.0 };
        // Was sein Gewicht hilft, kommt zur Schräglage der Maschine dazu
        let most = l.most.to_radians() + self.full_hang();
        let hold = (self.grip.iter().sum::<f32>() / (self.desc.mass * G)).clamp(0.15, 2.0);
        // Wer bremst, hat weniger für die Kurve übrig
        let safe = (hold * 0.9 * (1.0 - 0.4 * self.pedals.brake)).atan().min(most);
        most + (safe - most) * if self.pedals.pilot { 1.0 } else { self.help.steer }
    }
    /// Engster Bogen bei diesem Tempo, 1/m: langsam durch den Einschlag, schnell durch die Schräglage
    fn tightest(&self) -> f32 {
        let v = self.speed();
        let lock = self.desc.steering.lock.to_radians().tan() / self.desc.wheelbase;
        lock.min(G * self.deepest().tan() / (v * v).max(0.5))
    }
    /// Stellung der Lenkung, mit der es diesen Bogen fährt. `bend`: 1/m, rechts positiv
    pub fn ask(&self, bend: f32) -> f32 {
        if self.desc.belts.is_some() {
            return self.ask_belts(bend);
        }
        if self.desc.lean.is_none() {
            return ((self.desc.wheelbase * bend).atan() / self.desc.steering.lock.to_radians()).clamp(-1.0, 1.0);
        }
        (bend / self.tightest().max(1e-4)).clamp(-1.0, 1.0)
    }
    /// Winkel des Vorderrads zur Fahrtrichtung auf dem Boden, mit dem es genau die Querkraft bringt, die zur Schräglage
    /// `now` gehört. Er geht von dort aus, wohin sich das Vorderrad wirklich bewegt: Beim Beschleunigen ist es leicht
    /// und braucht mehr Winkel, beim Bremsen weniger, und wenn das Heck kommt, lenkt es von selbst dagegen
    fn hold_on(&self, now: f32, all: &Surfaces) -> f32 {
        let d = &self.desc;
        let nose = self.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
        // Dort, wo das Rad steht: Oben am Schwerpunkt käme das Hineinlegen dazu
        let foot = self.s.rot * Vec3::new(0.0, -d.centre, self.fixed.hub[0].z);
        let v = self.s.vel + self.s.spin.cross(foot);
        let course = (v.dot(nose.cross(Vec3::Y)) / v.dot(nose).max(3.0)).atan();
        let (front, sum) = (self.grip[0] + self.grip[1], self.grip.iter().sum::<f32>());
        if self.s.air > 0.0 || sum <= 1.0 {
            return course;
        }
        // Eine leere Gabel im Schlagloch ist kein Grund, den Lenker herumzureißen
        let need = d.mass * G * now.tan() * d.balance / front.max(sum * d.balance * 0.5);
        let need = need.clamp(-1.0, 1.0);
        let best = self.tyres[0].best(all.get(self.out.wheels[0].surface)).y;
        // Umkehrung des Verlaufs der Haftung über den Schräglauf
        course + (best * need * (0.53 + 0.47 * need.powi(4))).atan()
    }
    /// Lenkung eines Motorrads: `s.lean` ist die Neigung von Maschine und Fahrer zusammen, die er will, der Lenker folgt
    /// der wirklichen
    pub(super) fn lean_in(&mut self, all: &Surfaces, h: f32) {
        let Some(l) = self.desc.lean else { return };
        let v = self.speed().max(0.0);
        let bend = self.pedals.steer.clamp(-1.0, 1.0) * self.tightest();
        if self.s.air == 0.0 {
            let quick = l.quick.to_radians() * h;
            self.s.lean += ((v * v * bend / G).atan() - self.s.lean).clamp(-quick, quick);
        }
        self.shift_weight(h);
        let slant = self.slant();
        let now = (slant + self.hang()).clamp(-1.2, 1.2);
        let k = bend + (G * now.tan() / (v * v).max(1.0) - bend) * smooth(3.0, 9.0, v);
        // Dreht es schon so schnell, wie es zu diesem Bogen gehört? Sonst etwas mehr oder weniger
        let turns = if v > 3.0 { -self.s.spin.y / v } else { k };
        let l = self.desc.wheelbase;
        let lock = self.desc.steering.lock.to_radians();
        let more = l * (k - turns) * 0.5;
        let still = (l * k + more).atan();
        // In Fahrt zählt die Kraft am Rad: Nur mit dem Einschlag allein trüge es beim Gasgeben weit nach außen, und wenn
        // ein Rad rutscht, stellte es sich quer und würfe ab
        let sure = if self.pedals.pilot { 1.0 } else { self.help.steer };
        let ground = still + (self.hold_on(now, all) + more - still) * sure * smooth(4.0, 10.0, v);
        let want = (ground.clamp(-1.2, 1.2).tan() * slant.clamp(-1.2, 1.2).cos()).atan().clamp(-lock, lock);
        let most = 6.0 * h;
        self.s.steer += (want - self.s.steer).clamp(-most, most);
        for i in 0..4 {
            self.s.wheels[i].steer = if i < 2 { self.s.steer } else { 0.0 };
        }
    }
    /// Der Fahrer hält es in der Schräglage, die er will
    pub(super) fn balance(&mut self, p: &mut Push, b: &Mat3, rolls: &[Roll; 4]) {
        let Some(l) = self.desc.lean else { return };
        let now = self.slant();
        let sure = self.help.stability;
        if now.abs() > (l.most + 14.0).to_radians() && sure < 0.99 || b.y_axis.y < 0.25 {
            self.s.down = true;
        }
        if self.s.down {
            return;
        }
        let d = &self.desc;
        let ahead = -b.z_axis;
        let on = rolls.iter().any(|r| r.touch.is_some());
        let quick = l.quick.to_radians();
        // In der Luft bleibt nur, was der Körper hergibt
        let goal = self.s.lean - self.hang();
        let (want, share) = if on { (goal, 1.0) } else { (goal * 0.5, 0.25) };
        let rate = ((want - now) * 5.0).clamp(-quick, quick);
        let inertia = self.fixed.inertia.z + if on { d.mass * d.centre * d.centre } else { 0.0 };
        let most = d.mass
            * G
            * d.centre
            * (0.28 + 0.3 * self.help.steer + 1.4 * sure + if self.pedals.pilot { 0.3 } else { 0.0 })
            * share;
        let push = inertia * 10.0 * (rate - self.s.spin.dot(ahead));
        p.t += ahead * push.clamp(-most, most);
        if on {
            self.weigh(p, ahead);
        } else {
            self.level(p, b);
        }
    }
    /// Im Sprung: Das Hinterrad verlässt die Kante später und wirft die Nase nach unten. Gewicht, Gas und Bremse des
    /// Fahrers fangen das ab, damit beide Räder fast zugleich landen
    fn level(&self, p: &mut Push, b: &Mat3) {
        let v = self.s.vel;
        let nose = (-b.z_axis.y).clamp(-1.0, 1.0).asin();
        let path = v.y.atan2(v.with_y(0.0).length().max(1.0));
        let rate = ((path * 0.25 - nose) * 4.0).clamp(-1.5, 1.5);
        let push = self.fixed.inertia.x * 10.0 * (rate - self.s.spin.dot(b.x_axis));
        let most = self.desc.mass * G * 0.15;
        p.t += b.x_axis * push.clamp(-most, most);
    }
    /// Gas und Bremse so, dass kein Rad die Straße verlässt, und in Schräglage so, dass auf jedem genug Last für seinen
    /// Teil der Kurve bleibt. Ohne Hilfen steigt es
    pub(super) fn both_wheels(&self, gas: f32, brake: f32) -> (f32, f32) {
        let front = self.grip[0] + self.grip[1];
        let all = front + self.grip[2] + self.grip[3];
        if all <= 1.0 {
            return (gas, brake);
        }
        let d = &self.desc;
        let mu = (all / (d.mass * G)).max(0.2);
        let bend = self.slant().tan().abs() / mu * 0.8;
        // `part`: Anteil der Querkraft, der auf dieses Rad fällt, egal wie leicht es gerade ist
        let light = |share: f32, part: f32| {
            let need = (bend * part).min(0.32);
            1.0 - smooth(0.05 + need, 0.16 + need * 0.9, share)
        };
        let abs = if d.brakes.abs { 1.0 } else { self.help.abs };
        let (up, over) =
            (light(front / all, d.balance) * self.help.traction, light(1.0 - front / all, 1.0 - d.balance) * abs);
        (gas * (1.0 - up), brake * (1.0 - over))
    }
}

#[cfg(test)]
mod tests {
    use crate::{Air, Car, CarDesc, Pedals, Surfaces, car::Help, surface::Flat};
    use glam::{Quat, Vec3};
    use std::sync::Arc;

    fn ride(help: f32, surface: &str, kmh: f32, seconds: f32, p: Pedals) -> Car {
        let (d, t) = CarDesc::preset("bike").unwrap();
        let mut c = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
        let all = Surfaces::default();
        let flat = Flat { surface: all.find(surface).unwrap(), wet: 0.0 };
        c.help = Help::level(help);
        c.place(Vec3::ZERO, Quat::IDENTITY, kmh / 3.6);
        for _ in 0..(seconds * 60.0) as usize {
            c.pedals = p;
            c.step(1.0 / 60.0, &flat, &all, &Air::default());
        }
        c
    }
    #[test]
    fn it_stands_and_rides_straight() {
        for kmh in [0.0, 60.0, 180.0] {
            let gas = if kmh > 0.0 { 0.3 } else { 0.0 };
            let c = ride(0.5, "asphalt", kmh, 5.0, Pedals { throttle: gas, ..Default::default() });
            assert!(c.slant().abs() < 0.02 && !c.s.down && c.origin().x.abs() < 0.5, "{kmh}: {}", c.slant());
        }
    }
    #[test]
    fn it_leans_into_the_bend_it_rides() {
        let c = ride(0.5, "asphalt", 80.0, 2.5, Pedals { steer: 0.6, throttle: 0.25, ..Default::default() });
        let (lean, v) = (c.slant(), c.speed());
        assert!((0.3..0.85).contains(&lean), "{}", lean.to_degrees());
        // Im Gleichgewicht gehört zu jeder Schräglage ein Bogen
        let should = crate::G * (lean + c.hang()).tan() / v;
        assert!((-c.s.spin.y / should - 1.0).abs() < 0.2, "{} instead of {should}", -c.s.spin.y);
        let left = ride(0.5, "asphalt", 80.0, 2.5, Pedals { steer: -0.6, throttle: 0.25, ..Default::default() });
        assert!((left.slant() + lean).abs() < 0.05);
    }
    #[test]
    fn too_much_on_grass_ends_on_the_side() {
        let p = Pedals { steer: 1.0, ..Default::default() };
        assert!(ride(0.0, "grass", 90.0, 4.0, p).s.down);
        assert!(!ride(0.5, "grass", 90.0, 4.0, p).s.down, "the help knows how much holds");
    }
}
