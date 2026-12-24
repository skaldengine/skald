//! Ein Weg aus dichten Punkten: Ort, Richtung und wie schnell er sich fahren lässt.
use glam::{Vec2, Vec3, Vec3Swizzles};

/// So viel Querbeschleunigung mutet einer seinen Mitfahrern zu, und so bremst er vor einer Kurve, m/s²
const SIDE: f32 = 2.4;
const CALM: f32 = 1.8;

#[derive(Clone, Debug, Default)]
pub struct Path {
    pub points: Vec<Vec3>,
    /// Richtung an jedem Punkt, Meter bis dorthin und das höchste Tempo
    dirs: Vec<Vec3>,
    along: Vec<f32>,
    most: Vec<f32>,
    pub len: f32,
}
impl Path {
    /// `speed`: erlaubtes Tempo, m/s. `tail`: Schneller darf er am Ende nicht sein
    pub fn new(points: Vec<Vec3>, speed: f32, tail: f32) -> Self {
        let mut p: Vec<Vec3> = Vec::with_capacity(points.len());
        for q in points {
            if p.last().is_none_or(|l| l.distance_squared(q) > 1e-4) {
                p.push(q);
            }
        }
        if p.len() < 2 {
            let at = p.first().copied().unwrap_or_default();
            p = vec![at, at - Vec3::Z * 0.1];
        }
        let n = p.len();
        let mut along = vec![0.0; n];
        for i in 1..n {
            along[i] = along[i - 1] + p[i].distance(p[i - 1]);
        }
        let dirs: Vec<Vec3> = (0..n)
            .map(|i| {
                let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
                (b - a).normalize_or(Vec3::NEG_Z)
            })
            .collect();
        let mut most = vec![speed; n];
        for i in 1..n - 1 {
            let (a, b) = (p[i].xz() - p[i - 1].xz(), p[i + 1].xz() - p[i].xz());
            let bend = a.perp_dot(b).atan2(a.dot(b)).abs() / ((a.length() + b.length()) * 0.5).max(0.1);
            most[i] = (SIDE / bend.max(1e-4)).sqrt().clamp(1.8, speed.max(1.8));
        }
        most[n - 1] = most[n - 1].min(tail);
        for i in (0..n - 1).rev() {
            let far = along[i + 1] - along[i];
            most[i] = most[i].min((most[i + 1] * most[i + 1] + 2.0 * CALM * far).sqrt());
        }
        Self { len: along[n - 1], points: p, dirs, along, most }
    }
    fn part(&self, s: f32) -> (usize, f32) {
        let last = self.points.len() - 2;
        let i = (self.along.partition_point(|a| *a <= s).max(1) - 1).min(last);
        let k = (s - self.along[i]) / (self.along[i + 1] - self.along[i]).max(1e-5);
        (i, k)
    }
    /// Ort und Richtung nach `s` Metern. Davor und dahinter geht es gerade weiter
    pub fn at(&self, s: f32) -> (Vec3, Vec3) {
        let (i, k) = self.part(s);
        let pos = self.points[i].lerp(self.points[i + 1], k);
        (pos, self.dirs[i].lerp(self.dirs[i + 1], k.clamp(0.0, 1.0)).normalize_or(Vec3::NEG_Z))
    }
    pub fn most(&self, s: f32) -> f32 {
        let (i, k) = self.part(s);
        self.most[i] + (self.most[i + 1] - self.most[i]) * k.clamp(0.0, 1.0)
    }
    /// Meter vom Anfang und Abstand in der Ebene zur nächsten Stelle
    pub fn nearest(&self, p: Vec2) -> (f32, f32) {
        let mut best = (0.0, f32::MAX);
        for (i, w) in self.points.windows(2).enumerate() {
            let (a, d) = (w[0].xz(), w[1].xz() - w[0].xz());
            let k = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let far = p.distance(a + d * k);
            if far < best.1 {
                best = (self.along[i] + k * (self.along[i + 1] - self.along[i]), far);
            }
        }
        best
    }
    /// Punkte in diesem Abstand, für Vergleiche mit anderen Wegen
    pub fn every(&self, step: f32) -> impl Iterator<Item = (f32, Vec3)> + '_ {
        let n = (self.len / step).ceil().max(1.0) as usize;
        (0..=n).map(move |i| {
            let s = self.len * i as f32 / n as f32;
            (s, self.at(s).0)
        })
    }
}
/// Rechts von einer Richtung, in der Ebene
pub(super) fn right(d: Vec3) -> Vec3 {
    Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::X)
}
