//! Mischräume: Aufnahmen stehen an Punkten eines Raums aus Zahlen (Tempo, Richtung, Drehung, eigene). Gemischt werden
//! die nächsten, im Gleichschritt: Bei allen setzt der linke Fuß im selben Augenblick auf.
use super::when::{Facts, KNOWN};
use crate::anim::motion::{BoneClip, Drive, Libs, PoseSource, Report, SoleState};
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_asset::motion::{BonePose, Spot};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct BlendDesc {
    /// Namen der Achsen: "speed", "ahead", "side", "turn" … oder eigene
    axes: Vec<String>,
    motions: Vec<PointDesc>,
    /// So schnell folgt der Punkt im Raum den Zahlen, 1/s
    #[serde(default = "eight")]
    follow: f32,
}
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct PointDesc {
    motion: String,
    at: Vec<f32>,
    #[serde(default)]
    mirror: bool,
}
fn eight() -> f32 {
    8.0
}
struct Point {
    clip: BoneClip,
    at: Vec<f32>,
    /// Wann der linke und der rechte Fuß aufsetzt, Anteil der Runde
    steps: [f32; 2],
}
pub struct Space {
    pub axes: Vec<String>,
    points: Vec<Point>,
    /// Bereich jeder Achse, damit Grad und Meter gleich viel zählen
    size: Vec<f32>,
    follow: f32,
}
impl Space {
    pub fn load(libs: &Libs, d: &BlendDesc, own: &BTreeMap<String, f32>) -> Result<Self> {
        for a in &d.axes {
            ensure!(
                KNOWN.contains(&a.as_str()) || own.contains_key(a),
                "blend: the axis '{a}' is unknown. Allowed: {}, and the names under [param]",
                KNOWN.join(", ")
            );
        }
        ensure!(!d.axes.is_empty() && !d.motions.is_empty(), "blend needs axes and motions");
        let mut points = vec![];
        for p in &d.motions {
            ensure!(p.at.len() == d.axes.len(), "'{}': at needs {} numbers, one per axis", p.motion, d.axes.len());
            let mut clip = libs.clip(&p.motion)?;
            clip.mirror = p.mirror.then(|| Arc::new(clip.skel.mirror()));
            points.push(Point { steps: steps(&clip), clip, at: p.at.clone() });
        }
        Ok(Self::new(d.axes.clone(), points, d.follow))
    }
    fn new(axes: Vec<String>, points: Vec<Point>, follow: f32) -> Self {
        let size = (0..axes.len())
            .map(|k| {
                let v = || points.iter().map(|p| p.at[k]);
                (v().fold(f32::MIN, f32::max) - v().fold(f32::MAX, f32::min)).max(1e-3)
            })
            .collect();
        Self { axes, points, size, follow }
    }
    /// Anteile aller Punkte an der Stelle `x`, Summe 1 (Gradientenband nach Johansen)
    fn weights(&self, x: &[f32], out: &mut Vec<f32>) {
        let dot = |a: &[f32], b: &[f32], c: &[f32]| {
            (0..a.len()).map(|k| (a[k] - c[k]) * (b[k] - c[k]) / (self.size[k] * self.size[k])).sum::<f32>()
        };
        out.clear();
        for p in &self.points {
            let others = self.points.iter().filter(|o| !std::ptr::eq(*o, p));
            let w = others.map(|o| 1.0 - dot(x, &o.at, &p.at) / dot(&o.at, &o.at, &p.at).max(1e-6));
            out.push(w.fold(1.0f32, f32::min).max(0.0));
        }
        let sum: f32 = out.iter().sum();
        out.iter_mut().for_each(|w| *w /= sum.max(1e-6));
    }
}
/// Aufsetzen beider Füße als Anteil der Runde. Ohne Schritte einfach Anfang und Mitte
fn steps(c: &BoneClip) -> [f32; 2] {
    let n = c.take.frames - 1;
    let k = |k: usize| if c.mirror.is_some() { 1 - k } else { k };
    let hit = |f: usize| (0..n).find(|i| c.take.down(*i, f) && !c.take.down((i + n - 1) % n, f));
    match (hit(k(0)), hit(k(1))) {
        (Some(a), Some(b)) if a != b => [a as f32 / n as f32, b as f32 / n as f32],
        _ => [0.0, 0.5],
    }
}
impl Point {
    /// Zeit in der Aufnahme zur gemeinsamen Phase: 0 = links setzt auf, ½ = rechts
    fn time(&self, phase: f32) -> f32 {
        let [l, r] = self.steps;
        let half = (r - l).rem_euclid(1.0);
        let p = phase.rem_euclid(1.0);
        let x = if p < 0.5 { l + p * 2.0 * half } else { l + half + (p - 0.5) * 2.0 * (1.0 - half) };
        x * self.clip.len()
    }
}

#[derive(Clone)]
pub struct Blend {
    space: Arc<Space>,
    /// Punkt im Raum, beim ersten Bild unbekannt
    x: Vec<f32>,
    w: Vec<f32>,
    phase: f32,
}
impl Blend {
    pub fn new(space: Arc<Space>) -> Self {
        let w = vec![0.0; space.points.len()];
        Self { space, x: vec![], w, phase: 0.0 }
    }
    /// Der Punkt, der am meisten zählt
    fn lead(&self) -> usize {
        (0..self.w.len()).max_by(|a, b| self.w[*a].total_cmp(&self.w[*b])).unwrap_or(0)
    }
    pub fn aim(&mut self, f: &Facts) {
        let k = 1.0 - (-self.space.follow * f.drive.dt).exp();
        let want = self.space.axes.iter().map(|a| f.get(a));
        if self.x.is_empty() {
            self.x = want.collect();
        } else {
            self.x.iter_mut().zip(want).for_each(|(x, w)| *x += (w - *x) * k);
        }
    }
}
impl PoseSource for Blend {
    fn step(&mut self, d: &Drive) -> Spot {
        if self.x.is_empty() {
            self.aim(&Facts { drive: d, time: 0.0, done: false, own: &BTreeMap::new() });
        }
        let mut w = std::mem::take(&mut self.w);
        self.space.weights(&self.x, &mut w);
        self.w = w;
        let all = || self.space.points.iter().zip(&self.w).filter(|p| *p.1 > 0.0);
        let len: f32 = all().map(|(p, w)| p.clip.len() * w).sum();
        // Tempo der Schritte an das der Figur angleichen
        let own: f32 = all().map(|(p, w)| p.clip.travel(0.0, p.clip.len()).pos.length() / p.clip.len() * w).sum();
        let go = d.vel.length();
        let rate = if own > 0.4 && go > 0.2 { (go / own).clamp(0.6, 1.5) } else { 1.0 };
        let next = self.phase + d.dt * rate / len.max(1e-3);
        let (mut pos, mut yaw) = (Vec3::ZERO, 0.0);
        for (p, w) in all() {
            let (a, mut b) = (p.time(self.phase), p.time(next));
            b += if b < a - 1e-4 { p.clip.len() } else { 0.0 };
            let s = p.clip.travel(a, b);
            (pos, yaw) = (pos + s.pos * *w, yaw + s.yaw * w);
        }
        self.phase = next.fract();
        Spot { pos, yaw }
    }
    fn pose(&self, out: &mut BonePose) {
        let (mut sum, mut p) = (0.0, BonePose::default());
        for (x, w) in self.space.points.iter().zip(&self.w).filter(|p| *p.1 > 1e-3) {
            sum += w;
            if sum == *w {
                x.clip.sample(x.time(self.phase), out);
            } else {
                x.clip.sample(x.time(self.phase), &mut p);
                out.blend(&p, w / sum, None);
            }
        }
    }
    fn feet(&self) -> Option<[SoleState; 2]> {
        let p = &self.space.points[self.lead()];
        Some(p.clip.soles(p.time(self.phase)))
    }
    fn may_drift(&self) -> bool {
        true
    }
    fn aim_at(&mut self, f: &Facts) {
        self.aim(f);
    }
    fn report(&self) -> Report {
        let p = &self.space.points[self.lead()];
        let all: Vec<String> = self.w.iter().map(|w| format!("{w:.2}")).collect();
        Report {
            take: format!("{} [{}]", p.clip.take.name, all.join(" ")),
            t: p.time(self.phase),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::motion::{RawTake, Skeleton, Take};
    #[test]
    fn weights_meet_their_points() {
        let s = Skeleton::human();
        let r = RawTake {
            name: "a".into(),
            rate: 30.0,
            poses: vec![BonePose::rest(&s); 3],
            way: vec![Spot::default(); 3],
            down: vec![[true; 2]; 3],
            ..Default::default()
        };
        let c = BoneClip::new(Arc::new(Take::pack(&r, &s, 0.001).unwrap()), Arc::new(s));
        let at = [[0.0, 0.0], [2.0, 0.0], [5.0, 0.0], [0.0, 1.0]];
        let points = at.map(|a| Point { clip: c.clone(), at: a.into(), steps: [0.0, 0.5] });
        let s = Space::new(vec!["ahead".into(), "side".into()], points.into(), 8.0);
        let mut w = vec![];
        for (i, a) in at.iter().enumerate() {
            s.weights(a, &mut w);
            assert!((w[i] - 1.0).abs() < 1e-4, "{w:?}");
        }
        s.weights(&[3.5, 0.0], &mut w);
        assert!((w[1] - 0.5).abs() < 0.05 && (w[2] - 0.5).abs() < 0.05, "{w:?}");
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
}
