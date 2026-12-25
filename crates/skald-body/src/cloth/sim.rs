//! Ein Bild Stoff: mit dem Körper mitgehen, fallen, Fäden spannen, aus dem Körper heraus.
use super::{
    ClothDesc, Cone, Net, air,
    body::Part,
    net::{Feel, Tie},
    quad::pull,
};
use glam::{Quat, Vec3, Vec3A};

/// Länge eines Teilschritts, Sekunden
const STEP: f32 = 1.0 / 240.0;
/// Weiter als so kommt ein Körperteil in einem Bild nicht heran, Meter bei 1,80 m
const NEAR: f32 = 0.22;
/// So viel Luft bleibt dabei auch, wenn sich nichts bewegt
const SPARE: f32 = 0.04;

/// Nur was tiefer hängt als so weit über dem Boden unter dem Knochen, kann ihn berühren. Meter bei 1,80 m
const LOW: f32 = 0.6;
/// So weit schiebt ein Arm den Rock in einem Teilschritt höchstens unter sich, Meter bei 1,80 m
const PRESS: f32 = 0.012;
/// Windschatten: So viel der Luft hinter und neben einem Körper läuft mit ihm mit
const WAKE: f32 = 0.32;
/// Bis zu dieser Genauigkeit spüren nur die Punkte selbst den Körper, nicht auch die Fäden und Flächen dazwischen
const PLAIN: f32 = 0.45;

/// Was in diesem Bild rundherum ist
pub struct Env<'a> {
    pub dt: f32,
    /// Knochen, an dem der Stoff hängt: Drehung und Ort in der Welt
    pub at: (Quat, Vec3),
    /// Größe des Modells in der Welt
    pub scale: f32,
    /// Meter in der Welt je Meter bei 1,80 m
    pub unit: f32,
    /// Mitte des erlaubten Bereichs: Drehung, mit der die Ruhelage unter der Naht hängt
    pub drape: Quat,
    /// Um so viel verschieben Arme, auf denen er liegt, die Ruhelage jedes Punkts. Leer, wenn keine ihn tragen
    pub lifted: &'a [Vec3A],
    pub body: &'a [Cone],
    pub wind: Vec3,
    pub gravity: Vec3,
    /// Zusätzliche Bremse, etwa unter Wasser, je Sekunde
    pub drag: f32,
    /// Höhe und Normale des Bodens
    pub ground: &'a dyn Fn(f32, f32) -> (f32, Vec3),
    /// 1 = alles, kleiner = gröber für ferne Figuren
    pub detail: f32,
}

/// Der bewegte Stoff
#[derive(Clone, Debug, Default)]
pub struct Cloth {
    pub p: Vec<Vec3A>,
    v: Vec<Vec3A>,
    /// Wie sich die Luft um den Stoff bewegt: Wind und was der Körper mitreißt
    air: Vec3A,
    /// Wie weit die Wirbel an ihm hinabgelaufen sind
    flap: f32,
    /// Ihr Druck auf jede Fläche in diesem Bild
    wave: Vec<f32>,
    was: Vec<Vec3A>,
    at: (Quat, Vec3),
    /// `Env::lifted` im letzten Bild und jetzt gerade
    raised: Vec<Vec3A>,
    lift: Vec<Vec3A>,
    /// Körper im letzten Bild
    body: Vec<Cone>,
    now: Vec<Part>,
    /// Welche Körperteile eine Stelle in diesem Bild erreichen kann
    near: Vec<u32>,
    /// Dasselbe je Punkt
    close: Vec<u32>,
}
impl Cloth {
    fn goal(net: &Net, e: &Env, at: (Quat, Vec3), i: usize) -> Vec3A {
        (at.1 + at.0 * (net.rest[i] * e.scale)).into()
    }
    /// In die Ruhelage hängen, ohne Schwung
    pub fn reset(&mut self) {
        self.p.clear();
    }
    /// Alles um `by` versetzen, ohne Schwung daraus zu machen
    pub fn shift(&mut self, by: Vec3) {
        self.p.iter_mut().for_each(|p| *p += Vec3A::from(by));
        self.at.1 += by;
        self.body.iter_mut().for_each(|c| (c.a, c.b) = (c.a + by, c.b + by));
    }
    pub fn step(&mut self, net: &Net, d: &ClothDesc, e: &Env) {
        let n = net.rest.len();
        if self.p.len() != n {
            let up = |i: usize| e.lifted.get(i).copied().unwrap_or_default();
            self.p = (0..n).map(|i| Self::goal(net, e, e.at, i) + up(i)).collect();
            self.raised = e.lifted.to_vec();
            self.v = vec![Vec3A::ZERO; n];
            self.was = self.p.clone();
            self.at = e.at;
            self.body = e.body.to_vec();
        }
        if self.body.len() != e.body.len() {
            self.body = e.body.to_vec();
        }
        if e.dt > 1e-5 {
            self.follow(e, d.follow);
            self.look_around(net, e, d.thick * e.unit);
            let own = (e.at.1 - self.at.1) / e.dt;
            self.air = (e.wind + own.clamp_length_max(20.0) * WAKE).into();
            let flow = (Vec3::from(self.air) - own).length().min(15.0);
            self.flap = (self.flap + e.dt * (1.5 + 1.6 * flow)) % std::f32::consts::TAU;
            air::waves(self.flap, net.patches.len(), &mut self.wave);
            let want = (e.dt / STEP * e.detail.clamp(0.08, 1.0)).ceil().clamp(1.0, 16.0) as u32;
            let h = e.dt / want as f32;
            for k in 0..want {
                self.small_step(net, d, e, h, k as f32 / want as f32, (k + 1) as f32 / want as f32);
            }
            self.calm(net, e.dt);
        }
        self.at = e.at;
        self.raised.clear();
        self.raised.extend_from_slice(e.lifted);
        self.body.copy_from_slice(e.body);
    }
    /// Ein Teil der Körperbewegung nimmt den Stoff mit, nur der Rest wird Schwung
    fn follow(&mut self, e: &Env, share: f32) {
        let turn = Quat::IDENTITY.slerp(e.at.0 * self.at.0.inverse(), share);
        let (from, by) = (Vec3A::from(self.at.1), Vec3A::from((e.at.1 - self.at.1) * share));
        for (p, v) in self.p.iter_mut().zip(&mut self.v) {
            *p = from + turn * (*p - from) + by;
            *v = turn * *v;
        }
    }
    /// Was die Punkte erreichen können, gilt auch für die Stellen zwischen ihnen
    fn look_around(&mut self, net: &Net, e: &Env, thick: f32) {
        let quick = self.v.iter().map(|v| v.length_squared()).fold(0.0, f32::max).sqrt() * e.dt;
        self.close.clear();
        self.close.resize(self.p.len(), 0);
        for (k, (a, b)) in e.body.iter().zip(&self.body).take(32).enumerate() {
            let moved = a.a.distance_squared(b.a).max(a.b.distance_squared(b.b)).sqrt();
            let far = (moved + quick + SPARE * e.unit).min(NEAR * e.unit) + thick;
            let (a, b) = (Part::new(a, a, 1.0, 1.0, far), Part::new(b, b, 1.0, 1.0, far));
            for (bits, p) in self.close.iter_mut().zip(&self.p) {
                *bits |= u32::from(a.reaches(*p) | b.reaches(*p)) << k;
            }
        }
        let fine = e.detail > PLAIN;
        self.near.clear();
        self.near.extend(net.feels.iter().map(|f| {
            let bits = f.at.iter().fold(0, |m, i| m | self.close[*i as usize]);
            if fine || f.n == 1 { bits } else { 0 }
        }));
    }
    /// `from`, `to`: Anteil des Bildes am Anfang und Ende dieses Schritts
    fn small_step(&mut self, net: &Net, d: &ClothDesc, e: &Env, h: f32, from: f32, to: f32) {
        air::blow(net, &self.p, &mut self.v, (self.air, &self.wave), (d.weight, d.air), h);
        let slow = (-(0.25 + e.drag) * h).exp();
        let bone = (self.at.0.slerp(e.at.0, to), self.at.1.lerp(e.at.1, to));
        let fall = Vec3A::from(e.gravity) * h;
        self.was.copy_from_slice(&self.p);
        self.lift.clear();
        let both = e.lifted.iter().zip(&self.raised);
        self.lift.extend(both.map(|(now, was)| was.lerp(*now, to)));
        self.lift.resize(net.rest.len(), Vec3A::ZERO);
        for c in 0..net.cols {
            let top = c * net.rows;
            self.p[top] = Self::goal(net, e, bone, top) + self.lift[top];
            for i in top + 1..top + net.rows {
                self.v[i] = (self.v[i] + fall) * slow;
                self.p[i] += self.v[i] * h;
            }
        }
        let long = (net.drop.last().copied().unwrap_or(1.0) * e.scale).max(0.05);
        let soft = d.stretch / long / 9.81 / (h * h);
        let bend = 1.0 / (8.0 * 600f32.powf(d.stiff.clamp(0.0, 1.0))) / (h * h);
        let wide = d.wide.clamp(0.0, 1.0);
        for q in &net.quads {
            pull(&mut self.p, q, e.scale, if q.tie == Tie::Bend { bend } else { soft }, wide);
        }
        self.hold_back(net, d, e, bone);
        self.touch(net, d, e, (from, to));
        let (most, per) = (60.0 * e.unit, 1.0 / h);
        for ((v, p), was) in self.v.iter_mut().zip(&self.p).zip(&self.was) {
            *v = ((*p - *was) * per).clamp_length_max(most);
        }
    }
    /// Kein Punkt weiter von der Naht weg, als der Stoff lang ist, und keiner weit aus seinem Bereich
    fn hold_back(&mut self, net: &Net, d: &ClothDesc, e: &Env, bone: (Quat, Vec3)) {
        for c in 0..net.cols {
            let top = c * net.rows;
            let seam = Self::goal(net, e, bone, top) + self.lift[top];
            for i in top + 1..top + net.rows {
                let long = net.drop[i] * e.scale;
                let p = seam + (self.p[i] - seam).clamp_length_max(long * (1.0 + d.stretch));
                let mid = seam + Vec3A::from(e.drape * ((net.rest[i] - net.rest[top]) * e.scale));
                let mid = mid + self.lift[i] - self.lift[top];
                self.p[i] = mid + (p - mid).clamp_length_max(long * d.room);
            }
        }
    }
    /// Körper und Boden: hinausschieben, dabei reibt er
    fn touch(&mut self, net: &Net, d: &ClothDesc, e: &Env, (from, to): (f32, f32)) {
        let thick = d.thick * e.unit;
        self.now.clear();
        self.now.extend(self.body.iter().zip(e.body).map(|(a, b)| Part::new(a, b, from, to, thick)));
        for (f, near) in net.feels.iter().zip(&self.near).filter(|n| *n.1 != 0) {
            let mut left = *near;
            let mut p = middle(&self.p, f);
            while left != 0 {
                let k = left.trailing_zeros() as usize;
                left &= left - 1;
                if self.now[k].is_outside() {
                    let Some(by) = self.now[k].inward(p, e.at.1.into()) else { continue };
                    push(&mut self.p, f, by.clamp_length_max(PRESS * e.unit));
                    p = middle(&self.p, f);
                    continue;
                }
                let Some((deep, n, skin)) = self.now[k].inside(p) else { continue };
                let slip = p - middle(&self.was, f) - skin;
                let slip = slip - n * slip.dot(n);
                push(&mut self.p, f, n * deep - slip.clamp_length_max(d.rub * deep));
                p = middle(&self.p, f);
            }
        }
        // Der Boden ist teurer zu fragen und selten nah: am Ende des Bildes genügt
        if to < 1.0 {
            return;
        }
        let low = (e.ground)(e.at.1.x, e.at.1.z).0 + LOW * e.unit;
        for (i, p) in self.p.iter_mut().enumerate().filter(|(_, p)| p.y < low) {
            let (y, n) = (e.ground)(p.x, p.z);
            let deep = (y + thick - p.y) * n.y;
            if deep > 0.0 && !i.is_multiple_of(net.rows) {
                let n = Vec3A::from(n);
                let slip = *p - self.was[i];
                let slip = slip - n * slip.dot(n);
                *p += n * deep - slip.clamp_length_max(d.rub.max(0.2) * deep);
            }
        }
    }
    /// Reibung im Stoff: Nachbarn bewegen sich ähnlich. Das Schwingen des Ganzen bremst sie nicht.
    fn calm(&mut self, net: &Net, dt: f32) {
        let k = (3.0 * dt).min(0.25);
        for t in net.threads.iter().filter(|t| t.tie != Tie::Bend) {
            let (a, b) = (t.a as usize, t.b as usize);
            let d = (self.v[b] - self.v[a]) * k;
            self.v[a] += d * t.free[0];
            self.v[b] -= d * t.free[1];
        }
    }
}
fn middle(p: &[Vec3A], f: &Feel) -> Vec3A {
    let at = |k: usize| p[f.at[k] as usize];
    match f.n {
        1 => at(0),
        2 => (at(0) + at(1)) * 0.5,
        _ => (at(0) + at(1) + at(2) + at(3)) * 0.25,
    }
}
/// Die Stelle um `by` verschieben, verteilt auf ihre losen Punkte
fn push(p: &mut [Vec3A], f: &Feel, by: Vec3A) {
    let by = by * f.share;
    (0..f.n).filter(|k| f.free >> k & 1 == 1).for_each(|k| p[f.at[k as usize] as usize] += by);
}
