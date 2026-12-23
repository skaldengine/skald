//! Mischräume: Aufnahmen stehen an Punkten eines Raums aus Zahlen (Tempo, Richtung, Drehung, eigene). Gemischt werden
//! die nächsten, im Gleichschritt: Bei allen setzt der linke Fuß im selben Augenblick auf.
use super::{
    round::Round,
    when::{Facts, Names, Slot},
};
use crate::anim::motion::{BoneClip, Drive, Libs, Playing, PoseSource, Report, SoleState};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_asset::motion::{BonePose, Spot};
use std::sync::Arc;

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
    steps: Round,
}
impl Point {
    fn time(&self, phase: f32) -> f32 {
        self.steps.time(phase)
    }
}
pub struct Space {
    axes: Vec<Slot>,
    points: Vec<Point>,
    /// Bereich jeder Achse, damit Grad und Meter gleich viel zählen
    size: Vec<f32>,
    follow: f32,
}
impl Space {
    /// `add`: Alle Aufnahmen als Unterschied zu der, die dem Ursprung am nächsten steht
    pub fn load(libs: &Libs, d: &BlendDesc, own: &Names, add: bool) -> Result<Self> {
        let axes = d.axes.iter().map(|a| Slot::parse(a, own).context("blend: axes")).collect::<Result<Vec<_>>>()?;
        ensure!(!d.axes.is_empty() && !d.motions.is_empty(), "blend needs axes and motions");
        let mut points = vec![];
        for p in &d.motions {
            ensure!(p.at.len() == d.axes.len(), "'{}': at needs {} numbers, one per axis", p.motion, d.axes.len());
            let mut clip = libs.clip(&p.motion)?;
            clip.mirror = p.mirror.then(|| Arc::new(clip.skel.mirror()));
            points.push(Point { steps: Round::of(&clip), clip, at: p.at.clone() });
        }
        if add {
            let far = |p: &Point| p.at.iter().map(|x| x * x).sum::<f32>();
            let mid = points.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
            let mut base = BonePose::default();
            mid.iter().for_each(|p| p.clip.sample(0.0, &mut base));
            let base = Arc::new(base);
            points.iter_mut().for_each(|p| p.clip.base = Some(base.clone()));
        }
        Ok(Self::new(axes, points, d.follow))
    }
    fn new(axes: Vec<Slot>, points: Vec<Point>, follow: f32) -> Self {
        let size = (0..axes.len())
            .map(|k| {
                let v = || points.iter().map(|p| p.at[k]);
                (v().fold(f32::MIN, f32::max) - v().fold(f32::MAX, f32::min)).max(1e-3)
            })
            .collect();
        Self { axes, points, size, follow }
    }
    /// Achsen und Punkte, für den Editor
    pub fn describe(&self, own: &Names) -> serde_json::Value {
        let points = self.points.iter().map(|p| serde_json::json!({ "motion": p.clip.take.name, "at": p.at }));
        serde_json::json!({
            "axes": self.axes.iter().map(|a| a.name(own)).collect::<Vec<_>>(),
            "motions": points.collect::<Vec<_>>(),
        })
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

#[derive(Clone)]
pub struct Blend {
    space: Arc<Space>,
    /// Punkt im Raum, beim ersten Bild unbekannt
    x: Vec<f32>,
    w: Vec<f32>,
    phase: f32,
    was: f32,
}
impl Blend {
    pub fn new(space: Arc<Space>) -> Self {
        let w = vec![0.0; space.points.len()];
        Self { space, x: vec![], w, phase: 0.0, was: 0.0 }
    }
    /// Der Punkt, der am meisten zählt
    fn lead(&self) -> usize {
        (0..self.w.len()).max_by(|a, b| self.w[*a].total_cmp(&self.w[*b])).unwrap_or(0)
    }
    pub fn aim(&mut self, f: &Facts) {
        let k = 1.0 - (-self.space.follow * f.drive.dt).exp();
        let want = self.space.axes.iter().map(|a| f.get(*a));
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
            self.aim(&Facts { drive: d, time: 0.0, done: false, own: &[] });
        }
        let mut w = std::mem::take(&mut self.w);
        self.space.weights(&self.x, &mut w);
        self.w = w;
        let all = || self.space.points.iter().zip(&self.w).filter(|p| *p.1 > 0.0);
        let len: f32 = all().map(|(p, w)| p.clip.len() * w).sum();
        // Tempo der Schritte an das der Figur angleichen
        let own: f32 = all().map(|(p, w)| p.clip.travel(0.0, p.clip.len()).pos.length() / p.clip.len() * w).sum();
        let go = d.vel.length();
        let rate = if own > 0.4 && go > 0.2 { (go / own).clamp(0.6, 1.5) } else { 1.0 } * (1.0 + d.brisk);
        let next = self.phase + d.dt * rate / len.max(1e-3);
        let (mut pos, mut yaw) = (Vec3::ZERO, 0.0);
        for (p, w) in all() {
            let (a, mut b) = (p.time(self.phase), p.time(next));
            b += if b < a - 1e-4 { p.clip.len() } else { 0.0 };
            let s = p.clip.travel(a, b);
            (pos, yaw) = (pos + s.pos * *w, yaw + s.yaw * w);
        }
        (self.was, self.phase) = (self.phase, next.fract());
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
    fn phase(&self) -> Option<f32> {
        Some(self.phase)
    }
    fn set_phase(&mut self, p: f32) {
        self.phase = p.rem_euclid(1.0);
    }
    fn playing(&self) -> Option<Playing<'_>> {
        let p = &self.space.points[self.lead()];
        let at = |phase: f32| p.time(phase).rem_euclid(p.clip.len().max(1e-3));
        Some(Playing { clip: &p.clip, from: at(self.was), to: at(self.phase) })
    }
    fn alone(&self) -> bool {
        true
    }
    fn explain(&self) -> serde_json::Value {
        let round = |x: f32| (f64::from(x) * 100.0).round() / 100.0;
        let used = self.space.points.iter().zip(&self.w).filter(|p| *p.1 > 1e-3);
        let mix: Vec<_> = used.map(|(p, w)| serde_json::json!([p.clip.take.name, round(*w)])).collect();
        let at: Vec<f64> = self.x.iter().map(|x| round(*x)).collect();
        serde_json::json!({ "blend": mix, "at": at, "step": round(self.phase) })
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
        let points = at.map(|a| Point { steps: Round::of(&c), clip: c.clone(), at: a.into() });
        let s = Space::new(vec![Slot::Ahead, Slot::Side], points.into(), 8.0);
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
