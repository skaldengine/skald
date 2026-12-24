//! Ein Bild Stoff rechnen: viele kleine Schritte mit je einem Durchlauf sind genauer als wenige mit vielen.
use super::{Air, Cloth, Limb};
use glam::Vec3;
use std::cell::RefCell;

const STEPS: usize = 8;
/// Schneller wird kein Punkt, m/s
const FAST: f32 = 30.0;

/// Listen, die nur während eines Schritts gelten: Wind je Punkt, und welcher Punkt welchen Körperteil treffen könnte
type Room = (Vec<Vec3>, Vec<(u32, u32)>);
thread_local! {
    static ROOM: RefCell<Room> = RefCell::default();
}

impl Cloth {
    pub fn step(&mut self, a: &Air) {
        if a.dt > 0.0 {
            ROOM.with_borrow_mut(|r| self.step_in(a, r));
        }
    }
    fn step_in(&mut self, a: &Air, (push, near): &mut Room) {
        let h = a.dt / STEPS as f32;
        self.gusts(a, push);
        self.near(a.limbs, a.dt, near);
        let (thick, grip) = (self.weave.desc.thick * self.scale, self.weave.desc.grip);
        let calm = (-self.weave.desc.damping * h).exp();
        for s in 0..STEPS {
            let t = (s + 1) as f32 / STEPS as f32;
            self.old.clone_from(&self.p);
            for k in 0..self.p.len() {
                if self.w[k] > 0.0 {
                    let v = (self.v[k] + (a.gravity + push[k]) * h) * calm;
                    self.v[k] = v.clamp_length_max(FAST);
                    self.p[k] += self.v[k] * h;
                }
            }
            for (p, g) in self.pins.iter().zip(&self.goal) {
                self.p[p.knot as usize] = g[0].lerp(g[1], t);
            }
            self.pull(h);
            for &(k, l) in &*near {
                let l = &a.limbs[l as usize];
                let (a0, b0) = (l.a[0].lerp(l.a[1], t), l.b[0].lerp(l.b[1], t));
                let k = k as usize;
                let (d, u) = out_of(self.p[k], a0, b0, l.r + thick);
                if let Some(n) = d {
                    let vel = ((l.a[1] - l.a[0]).lerp(l.b[1] - l.b[0], u)) / a.dt;
                    self.rub(k, n, vel * h, grip);
                }
            }
            for w in a.walls {
                let k = w.knot as usize;
                if self.w[k] > 0.0 {
                    let deep = (self.p[k] - w.at - w.vel * (t * a.dt)).dot(w.normal) - thick;
                    if deep < 0.0 {
                        self.rub(k, -w.normal * deep, w.vel * h, grip);
                    }
                }
            }
            for k in 0..self.p.len() {
                self.v[k] = (self.p[k] - self.old[k]) / h;
            }
        }
        self.rip();
        self.show();
    }
    /// Punkt um `n` aus einem Körper schieben. Reibung nimmt ihn mit
    fn rub(&mut self, k: usize, n: Vec3, with: Vec3, grip: f32) {
        self.p[k] += n;
        let slip = self.p[k] - self.old[k] - with;
        let dir = n.normalize_or_zero();
        let side = slip - dir * slip.dot(dir);
        self.p[k] -= side.clamp_length_max(n.length() * grip + side.length() * grip * 0.35);
    }
    /// Kanten auf Länge halten
    fn pull(&mut self, h: f32) {
        for e in &self.edges {
            let (a, b) = (e.a as usize, e.b as usize);
            let w = self.w[a] + self.w[b];
            let d = self.p[b] - self.p[a];
            let l = d.length();
            if w <= 0.0 || l < 1e-6 {
                continue;
            }
            let c = d * ((l - e.len) / (l * (w + e.soft / (h * h))));
            self.p[a] += c * self.w[a];
            self.p[b] -= c * self.w[b];
        }
        let more = 1.02 + self.weave.desc.stretch + self.tear;
        for k in 0..self.p.len() {
            let (root, far) = self.tether[k];
            if root != u32::MAX && self.w[k] > 0.0 {
                let o = self.p[root as usize];
                self.p[k] = o + (self.p[k] - o).clamp_length_max(far * more);
            }
        }
    }
    /// Wind auf jedes Dreieck: Er drückt quer zur Fläche, und Wirbel laufen mit ihm am Stoff entlang
    fn gusts(&self, a: &Air, out: &mut Vec<Vec3>) {
        out.clear();
        out.resize(self.p.len(), Vec3::ZERO);
        let wind = a.wind * self.wind;
        let speed = wind.length();
        let dir = wind.normalize_or_zero();
        let side = dir.cross(Vec3::Y).normalize_or_zero();
        let sail = 0.6 * self.weave.desc.sail;
        for (i, t) in self.weave.tris.iter().enumerate() {
            if self.is_torn(i) {
                continue;
            }
            let [x, y, z] = t.map(|k| self.p[k as usize]);
            let mid = (x + y + z) / 3.0;
            let v = t.iter().fold(Vec3::ZERO, |s, k| s + self.v[*k as usize]) / 3.0;
            let phase = mid.dot(dir) * 5.5 - a.time * (1.5 + speed * 2.6);
            let swirl = (phase + mid.y * 1.7).sin() + 0.5 * (phase * 2.3 + mid.dot(side) * 3.1 + 1.3).sin();
            let gust = 0.8 + 0.3 * (a.time * 0.9 + mid.dot(dir) * 0.35).sin() + 0.15 * (a.time * 2.7 + mid.x).sin();
            let u = wind * gust + (side + Vec3::Y * 0.3) * (swirl * speed * 0.4) - v;
            let n = (y - x).cross(z - x);
            let area = n.length() * 0.5;
            let n = n.normalize_or_zero();
            let f = n * (u.dot(n) * u.length() * area * sail / 3.0);
            for k in t {
                let k = *k as usize;
                // Nie stärker, als dass er mit der Luft mitginge
                out[k] += (f * self.w[k]).clamp_length_max(u.length() * 0.3 / a.dt);
            }
        }
    }
    /// Punkte und Körperteile, die sich in diesem Bild berühren könnten
    fn near(&self, limbs: &[Limb], dt: f32, out: &mut Vec<(u32, u32)>) {
        out.clear();
        for (k, p) in self.p.iter().enumerate().filter(|(k, _)| self.w[*k] > 0.0) {
            let reach = self.v[k].length() * dt * 1.5 + self.weave.desc.thick * self.scale + 0.03;
            for (i, l) in limbs.iter().enumerate() {
                let moved = l.a[0].distance(l.a[1]).max(l.b[0].distance(l.b[1]));
                if out_of(*p, l.a[1], l.b[1], l.r + reach + moved).0.is_some() {
                    out.push((k as u32, i as u32));
                }
            }
        }
    }
    /// Überdehnte Kanten reißen
    fn rip(&mut self) {
        if self.tear <= 0.0 {
            return;
        }
        let far = |e: &super::Edge| self.p[e.a as usize].distance(self.p[e.b as usize]) > e.len * (1.0 + self.tear);
        let over: Vec<(u32, u32)> = self.edges.iter().filter(|e| !e.bend && far(e)).map(|e| (e.a, e.b)).collect();
        if !over.is_empty() {
            self.kill(|t, _| over.iter().any(|(a, b)| t.contains(a) && t.contains(b)));
        }
    }
    /// Dreiecke auflösen, die `hit` meint, und alle Kanten, die danach zu keinem mehr gehören
    pub(super) fn kill(&mut self, hit: impl Fn(&[u32; 3], [Vec3; 3]) -> bool) {
        let n = self.weave.tris.len();
        self.torn.resize(n.div_ceil(32), 0);
        let mut any = false;
        for i in 0..n {
            let t = self.weave.tris[i];
            let c = t.map(|k| self.p[k as usize]);
            if !self.is_torn(i) && hit(&t, c) {
                self.torn[i / 32] |= 1 << (i % 32);
                self.rips.push((c[0] + c[1] + c[2]) / 3.0);
                any = true;
            }
        }
        if !any {
            return;
        }
        let mut alive = std::collections::HashSet::new();
        for (i, t) in self.weave.tris.iter().enumerate() {
            if !self.is_torn(i) {
                alive.extend((0..3).map(|k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]))));
            }
        }
        // Knicke über einen Riss hinweg halten auch nichts mehr: Sie brauchen eine gemeinsame Kante
        let mut wings = std::collections::HashMap::new();
        for (i, t) in self.weave.tris.iter().enumerate().filter(|(i, _)| !self.is_torn(*i)) {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                wings.entry((a.min(b), a.max(b))).or_insert_with(Vec::new).push((i, t[(k + 2) % 3]));
            }
        }
        let bends: std::collections::HashSet<(u32, u32)> =
            wings.values().filter(|w| w.len() == 2).flat_map(|w| [(w[0].1, w[1].1), (w[1].1, w[0].1)]).collect();
        self.edges.retain(|e| {
            if e.bend { bends.contains(&(e.a, e.b)) } else { alive.contains(&(e.a.min(e.b), e.a.max(e.b))) }
        });
        self.tie();
    }
    /// Mit einer Klinge von `a` nach `b` durchtrennen, `r` dick
    pub fn slash(&mut self, a: Vec3, b: Vec3, r: f32) -> usize {
        let before = self.rips.len();
        self.kill(|_, c| {
            let mid = (c[0] + c[1] + c[2]) / 3.0;
            out_of(mid, a, b, r + c[0].distance(mid) * 0.5).0.is_some()
        });
        self.rips.len() - before
    }
    /// Stoß auf alle Punkte im Umkreis, `dv` in der Mitte in m/s
    pub fn shove(&mut self, at: Vec3, r: f32, dv: impl Fn(Vec3) -> Vec3) {
        for k in (0..self.p.len()).filter(|k| self.w[*k] > 0.0) {
            let d = self.p[k].distance(at) / r;
            if d < 1.0 {
                self.v[k] += dv(self.p[k]) * (1.0 - d);
            }
        }
    }
}
/// Weg aus einer Kapsel heraus, dazu die Stelle auf ihrer Achse
fn out_of(p: Vec3, a: Vec3, b: Vec3, r: f32) -> (Option<Vec3>, f32) {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0);
    let d = p - (a + ab * t);
    let l = d.length();
    (if l < r { Some(d * (r / l.max(1e-5) - 1.0)) } else { None }, t)
}
