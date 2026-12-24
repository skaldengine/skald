//! Seile: eine Kette aus Punkten, die schwingt, auf Dingen aufliegt und Figuren trägt. Wo jemand hängt, ist das
//! Seil darüber gespannt, von einem zum nächsten auch, unter dem letzten baumelt der Rest.
use crate::phys::Touch;
use glam::{Quat, Vec3};
use skald_scene::RopeDesc;

/// Wer daran hängt: Hände bei `s` Metern vom Anfang, Füße etwas tiefer
#[derive(Clone, Copy, Debug)]
pub struct Load {
    pub who: u32,
    pub s: f32,
    pub hand: Vec3,
    /// Klemmt das Seil zwischen den Füßen
    pub foot: Option<Vec3>,
    /// Wurf: Das Ende fliegt noch von der Hand zum Haken, 0..1
    pub throw: Option<f32>,
}
const NODE: f32 = 0.2;
const PARTS: usize = 6;
const GRAVITY: f32 = 14.0;

#[derive(Clone, Debug)]
pub struct Cord {
    pub desc: RopeDesc,
    pub len: f32,
    pub p: Vec<Vec3>,
    v: Vec<Vec3>,
    /// Sekunden ohne Bewegung
    still: f32,
    held: bool,
    /// Hing jemand daran, seit es zuletzt stillstand?
    used: bool,
    /// Alle, die gerade daran hängen
    pub on: Vec<Load>,
}
impl Cord {
    pub fn new(desc: RopeDesc, at: Vec3, model: f32) -> Self {
        let len = if desc.length > 0.0 { desc.length } else { model }.max(0.4);
        let n = ((len / NODE).ceil() as usize).clamp(4, 80) + 1;
        let d = desc.end.map_or(Vec3::NEG_Y * len, |e| e - at);
        let p = (0..n).map(|k| at + d * k as f32 / (n - 1) as f32).collect();
        Self { desc, len, p, v: vec![Vec3::ZERO; n], still: 0.0, held: false, used: false, on: vec![] }
    }
    /// Seitliche Richtung an jedem Punkt, ohne dass sich das Seil um sich selbst verdreht
    pub fn sides(&self) -> Vec<Vec3> {
        let mut last = Vec3::NEG_Y;
        let mut side = Vec3::NEG_Z;
        let n = self.p.len();
        (0..n)
            .map(|k| {
                let k = k.min(n - 2);
                let d = (self.p[k + 1] - self.p[k]).normalize_or(last);
                side = Quat::from_rotation_arc(last, d) * side;
                last = d;
                side
            })
            .collect()
    }
    fn seg(&self) -> f32 {
        self.len / (self.p.len() - 1) as f32
    }
    /// Punkt `s` Meter vom Anfang
    pub fn at(&self, s: f32) -> Vec3 {
        let x = (s / self.seg()).clamp(0.0, (self.p.len() - 1) as f32);
        let k = (x as usize).min(self.p.len() - 2);
        self.p[k].lerp(self.p[k + 1], x - k as f32)
    }
    /// Nächste Stelle zu `q`: Abstand und Meter vom Anfang
    pub fn nearest(&self, q: Vec3) -> (f32, f32) {
        let seg = self.seg();
        let mut best = (f32::MAX, 0.0);
        for (k, w) in self.p.windows(2).enumerate() {
            let d = w[1] - w[0];
            let t = ((q - w[0]).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let far = (w[0] + d * t).distance(q);
            if far < best.0 {
                best = (far, (k as f32 + t) * seg);
            }
        }
        best
    }
    /// Wer hier hängt, hängt jetzt so
    pub fn hang(&mut self, l: Load) {
        match self.on.iter_mut().find(|o| o.who == l.who) {
            Some(o) => *o = l,
            None => self.on.push(l),
        }
    }
    /// Die Nächsten über und unter `who`, der bei `s` hängt
    pub fn beside(&self, who: u32, s: f32) -> [Option<Load>; 2] {
        let mut out: [Option<Load>; 2] = [None; 2];
        for l in self.on.iter().filter(|l| l.who != who && l.throw.is_none()) {
            let under = (l.s, l.who) > (s, who);
            let o = &mut out[usize::from(under)];
            if o.is_none_or(|o| if under { l.s < o.s } else { l.s > o.s }) {
                *o = Some(*l);
            }
        }
        out
    }
    /// Hing noch nie jemand daran, seit es zuletzt stillstand?
    pub fn is_new(&self) -> bool {
        !self.used
    }
    pub fn asleep(&self) -> bool {
        self.still > 1.5
    }
    /// Ein Bild. `at`: wo der Anfang fest ist
    pub fn step(&mut self, at: Vec3, wind: Vec3, dt: f32, feel: &Touch) {
        let (moved, load) = (self.p[0].distance(at) > 1e-4, !self.on.is_empty());
        if load || moved || self.held {
            self.still = 0.0;
        }
        self.held = load;
        self.used = (self.used || self.held) && !self.asleep();
        if self.asleep() || dt <= 0.0 {
            return;
        }
        if let Some(l) = self.on.iter().find(|l| l.throw.is_some()).copied() {
            return self.fly(at, l);
        }
        let (n, seg, h) = (self.p.len(), self.seg(), dt / PARTS as f32);
        let fixed = self.pins(at);
        // Punkte, die gehalten werden, wandern in Stücken an ihren neuen Ort
        let from = self.p.clone();
        let old = self.p.clone();
        for part in 1..=PARTS {
            let k = part as f32 / PARTS as f32;
            let was = self.p.clone();
            for i in 0..n {
                match fixed[i] {
                    Some(to) => self.p[i] = from[i].lerp(to, k),
                    None => {
                        let drag = (wind * 0.35 - self.v[i]) * 0.35;
                        self.v[i] += (Vec3::NEG_Y * GRAVITY + drag) * h;
                        self.p[i] += self.v[i] * h;
                    }
                }
            }
            for _ in 0..3 {
                for i in 0..n - 1 {
                    let d = self.p[i + 1] - self.p[i];
                    let len = d.length();
                    if len <= seg {
                        continue;
                    }
                    let c = d * (1.0 - seg / len);
                    match (fixed[i].is_some(), fixed[i + 1].is_some()) {
                        (true, true) => {}
                        (true, false) => self.p[i + 1] -= c,
                        (false, true) => self.p[i] += c,
                        _ => (self.p[i], self.p[i + 1]) = (self.p[i] + c * 0.5, self.p[i + 1] - c * 0.5),
                    }
                }
            }
            let calm = (-0.5 * h).exp();
            for i in 0..n {
                self.v[i] = ((self.p[i] - was[i]) / h * calm).clamp_length_max(30.0);
            }
        }
        for i in 0..n {
            if fixed[i].is_none()
                && let Some((to, normal)) = feel.outside(self.p[i], self.desc.radius + 0.004)
            {
                self.p[i] = to;
                let into = self.v[i].dot(normal).min(0.0);
                self.v[i] = (self.v[i] - normal * into) * (-9.0 * dt).exp();
            }
        }
        let most = self.p.iter().zip(&old).map(|(a, b)| a.distance_squared(*b)).fold(0.0, f32::max).sqrt();
        self.still = if most < 0.02 * dt { self.still + dt } else { 0.0 };
    }
    /// Ein Bild weit weg von jedem Blick. Nur wer losgelassen wurde, schwingt noch aus, sonst zieht es mit seinem Anfang um
    pub fn far(&mut self, at: Vec3, dt: f32, feel: &Touch) {
        if self.used {
            return self.step(at, Vec3::ZERO, dt, feel);
        }
        let by = at - self.p[0];
        if by != Vec3::ZERO && self.desc.end.is_none() {
            self.p.iter_mut().for_each(|p| *p += by);
            self.still = 0.0;
        }
    }
    /// Welche Punkte nicht frei sind und wohin sie gehören
    fn pins(&self, at: Vec3) -> Vec<Option<Vec3>> {
        let (n, seg) = (self.p.len(), self.seg());
        let mut out = vec![None; n];
        out[0] = Some(at);
        if let Some(e) = self.desc.end {
            out[n - 1] = Some(e);
        }
        // Von Halt zu Halt ist es gespannt
        let mut on = self.on.clone();
        on.sort_by(|a, b| a.s.total_cmp(&b.s).then(a.who.cmp(&b.who)));
        let mut knots = vec![(0.0, at)];
        for (k, l) in on.iter().enumerate() {
            knots.push((l.s, l.hand));
            let low = l.foot.map(|f| (l.s + l.hand.distance(f), f));
            knots.extend(low.filter(|f| on.get(k + 1).is_none_or(|n| n.s > f.0)));
        }
        for (i, o) in out.iter_mut().enumerate().skip(1) {
            let s = i as f32 * seg;
            let Some(w) = knots.windows(2).find(|w| s <= w[1].0) else { break };
            *o = Some(w[0].1.lerp(w[1].1, (s - w[0].0) / (w[1].0 - w[0].0).max(1e-3)));
        }
        // Der letzte gehaltene Punkt liegt selten genau auf einem Knoten, der nächste hängt an ihm
        out
    }
    /// Der Haken fliegt: Das Seil spannt sich in Wellen von der Hand zu ihm, der Rest hängt unter der Hand
    fn fly(&mut self, at: Vec3, l: Load) {
        let t = l.throw.unwrap_or(1.0).clamp(0.0, 1.0);
        let tip = l.hand.lerp(at, t) + Vec3::Y * (t * (1.0 - t) * 1.2);
        let d = tip - l.hand;
        let (long, seg) = (d.length(), self.seg());
        let side = d.cross(Vec3::Y).normalize_or(Vec3::X);
        for i in 0..self.p.len() {
            let s = i as f32 * seg;
            let new = if s <= long {
                let x = s / long.max(1e-3);
                let wave = (x * 19.0 + t * 9.0).sin() * x * (1.0 - x) * (1.0 - t) * 0.9;
                tip - d * x + side * wave + Vec3::NEG_Y * x * (1.0 - x) * 0.3 * (1.0 - t)
            } else {
                l.hand - Vec3::Y * (s - long)
            };
            (self.p[i], self.v[i]) = (new, Vec3::ZERO);
        }
    }
    pub fn shift(&mut self, by: Vec3) {
        self.p.iter_mut().for_each(|p| *p += by);
        self.desc.end = self.desc.end.map(|e| e + by);
        self.on.clear();
    }
}

#[cfg(test)]
mod tests;
