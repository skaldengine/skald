//! Übergänge mit Trägheit: Statt zwei Bewegungen zu mischen, läuft sofort nur die neue. Was sie im Moment des Wechsels
//! von der alten trennt, klingt samt Schwung aus (nach Bollo, „Inertialization“, GDC 2018).
use glam::{Quat, Vec3};
use skald_asset::motion::BonePose;

/// Abweichung und ihr Tempo
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Off {
    pub x: Vec3,
    pub v: Vec3,
}
impl Off {
    /// Kritisch gedämpft gegen null. `half`: Sekunden, bis die Hälfte weg ist
    pub fn decay(&mut self, half: f32, dt: f32) {
        let y = std::f32::consts::LN_2 * 2.0 / half.max(1e-4);
        let j = self.v + self.x * y;
        let e = (-y * dt).exp();
        self.x = e * (self.x + j * dt);
        self.v = e * (self.v - j * y * dt);
    }
}
fn log(q: Quat) -> Vec3 {
    let q = if q.w < 0.0 { -q } else { q };
    q.to_scaled_axis()
}

#[derive(Clone, Default)]
pub(super) struct Inertia {
    root: Off,
    rot: Vec<Off>,
    half: f32,
    /// Letzte gezeigte Haltung und ihr Tempo
    last: BonePose,
    speed: Vec<Vec3>,
    root_speed: Vec3,
    /// Vorige Haltung der Quelle: Ihr Tempo ist erst ein Bild nach dem Wechsel bekannt
    raw: BonePose,
    late: bool,
}
impl Inertia {
    /// Ungefähr so viele Sekunden, bis vom letzten Wechsel nichts mehr zu sehen ist
    pub fn left(&self) -> f32 {
        let far = self.rot.iter().map(|o| o.x.length()).fold(self.root.x.length(), f32::max);
        if self.half > 0.0 && far > 0.02 { self.half * (far / 0.02).log2() } else { 0.0 }
    }
    /// Haltung vorgeben, von der es weitergeht, etwa nach einem Sturz
    pub fn adopt(&mut self, p: &BonePose) {
        self.last.copy(p);
        self.speed.clear();
        self.root_speed = Vec3::ZERO;
    }
    /// Die zuletzt gezeigte Haltung und die `dt` Sekunden davor
    pub fn recent(&self, dt: f32) -> Option<[BonePose; 2]> {
        let n = self.last.rot.len();
        if n == 0 || self.speed.len() != n {
            return None;
        }
        let back = |(q, v): (&Quat, &Vec3)| (Quat::from_scaled_axis(*v * -dt) * *q).normalize();
        let rot = self.last.rot.iter().zip(&self.speed).map(back).collect();
        let root = self.last.root - self.root_speed * dt;
        Some([BonePose { root, rot, ..BonePose::default() }, self.last.clone()])
    }
    /// `cut`: Die Quelle hat gewechselt, in so vielen Sekunden ist davon nichts mehr zu sehen
    pub fn smooth(&mut self, p: &mut BonePose, cut: Option<f32>, dt: f32) {
        let n = p.rot.len();
        self.speed.resize(n, Vec3::ZERO);
        self.rot.resize(n, Off::default());
        let known = self.last.rot.len() == n;
        if known && let Some(fade) = cut {
            self.half = (fade * 0.42).max(0.012);
            // Wo die alte Bewegung jetzt wäre
            self.root = Off { x: self.last.root + self.root_speed * dt - p.root, v: self.root_speed };
            for i in 0..n {
                let was = Quat::from_scaled_axis(self.speed[i] * dt) * self.last.rot[i];
                self.rot[i] = Off { x: log(was * p.rot[i].inverse()), v: self.speed[i] };
            }
            self.late = true;
        } else if known && self.half > 0.0 {
            if std::mem::take(&mut self.late) && dt > 1e-5 {
                self.root.v -= (p.root - self.raw.root) / dt;
                for i in 0..n {
                    self.rot[i].v -= log(p.rot[i] * self.raw.rot[i].inverse()) / dt;
                }
            }
            self.root.decay(self.half, dt);
            self.rot.iter_mut().for_each(|o| o.decay(self.half, dt));
        }
        self.raw.copy(p);
        if self.half > 0.0 {
            p.root += self.root.x;
            for (q, o) in p.rot.iter_mut().zip(&self.rot) {
                *q = (Quat::from_scaled_axis(o.x) * *q).normalize();
            }
            if !self.late && self.rot.iter().all(|o| o.x.length_squared() < 1e-9) && self.root.x.length() < 1e-5 {
                self.half = 0.0;
            }
        }
        if known && dt > 1e-5 {
            self.root_speed = ((p.root - self.last.root) / dt).clamp_length_max(6.0);
            for i in 0..n {
                self.speed[i] = (log(p.rot[i] * self.last.rot[i].inverse()) / dt).clamp_length_max(24.0);
            }
        }
        self.last.copy(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::motion::Skeleton;
    #[test]
    fn a_cut_neither_jumps_nor_stays() {
        let s = Skeleton::human();
        let pose = |a: f32| {
            let mut p = BonePose::rest(&s);
            p.rot.iter_mut().for_each(|q| *q = Quat::from_rotation_x(a));
            p
        };
        let (mut i, dt) = (Inertia::default(), 1.0 / 60.0);
        let mut last = 0.0;
        for k in 0..60 {
            // Erst dreht es sich gleichmäßig, dann springt die Quelle um ein Radiant weiter
            let a = k as f32 * dt + if k >= 20 { 1.0 } else { 0.0 };
            let mut p = pose(a);
            i.smooth(&mut p, (k == 20).then_some(0.2), dt);
            let now = p.rot[3].to_scaled_axis().x;
            assert!((now - last).abs() < 0.13, "{k}: {last} {now}");
            last = now;
        }
        assert!((last - 59.0 * dt - 1.0).abs() < 0.01, "{last}");
    }
}
