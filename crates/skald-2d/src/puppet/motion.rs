//! Werte über die Zeit und die Bewegung, die aus ihnen besteht.
use super::{Ease, Local, MotionDesc};
use crate::Clip;
use anyhow::{Context, Result, ensure};
use glam::Vec2;

/// Verlauf eines Wertes: Zeiten und Werte
#[derive(Clone, Debug, Default)]
pub struct Track(Vec<(f32, Vec2)>);

impl Track {
    fn new(keys: Vec<(f32, Vec2)>, secs: f32) -> Result<Self> {
        ensure!(!keys.is_empty(), "there are no values");
        ensure!(keys.windows(2).all(|k| k[0].0 < k[1].0), "the seconds have to rise from value to value");
        ensure!(keys[0].0 >= 0.0 && keys[keys.len() - 1].0 <= secs + 1e-4, "the seconds go from 0 to {secs}");
        Ok(Self(keys))
    }
    /// Schlüssel Nummer `i`, bei einer Schleife auch vor dem ersten und nach dem letzten
    fn key(&self, i: i32, round: Option<f32>) -> (f32, Vec2) {
        let n = self.0.len() as i32;
        match round {
            None => self.0[i.clamp(0, n - 1) as usize],
            Some(secs) => {
                let k = self.0[i.rem_euclid(n) as usize];
                (k.0 + i.div_euclid(n) as f32 * secs, k.1)
            }
        }
    }
    /// `round`: Länge der Schleife
    pub fn at(&self, t: f32, ease: Ease, round: Option<f32>) -> Vec2 {
        let i = self.0.partition_point(|k| k.0 <= t) as i32 - 1;
        let k = [i - 1, i, i + 1, i + 2].map(|i| self.key(i, round));
        let (a, b) = (k[1], k[2]);
        let len = b.0 - a.0;
        if len <= 1e-6 || ease == Ease::Step {
            return a.1;
        }
        let x = ((t - a.0) / len).clamp(0.0, 1.0);
        if ease == Ease::Linear {
            return a.1.lerp(b.1, x);
        }
        let (p, q) = (slope(k[0], a, b) * len, slope(a, b, k[3]) * len);
        let (x2, x3) = (x * x, x * x * x);
        a.1 * (2.0 * x3 - 3.0 * x2 + 1.0) + p * (x3 - 2.0 * x2 + x) + b.1 * (3.0 * x2 - 2.0 * x3) + q * (x3 - x2)
    }
}
/// Steigung am mittleren von drei Schlüsseln. An Umkehrpunkten 0, sonst so flach, dass nichts überschießt
fn slope(a: (f32, Vec2), b: (f32, Vec2), c: (f32, Vec2)) -> Vec2 {
    let (l, r) = (b.0 - a.0, c.0 - b.0);
    if l <= 1e-6 || r <= 1e-6 {
        return Vec2::ZERO;
    }
    let (p, q) = ((b.1 - a.1) / l, (c.1 - b.1) / r);
    let one = |p: f32, q: f32| {
        if p * q <= 0.0 {
            return 0.0;
        }
        let mid = (p * r + q * l) / (l + r);
        mid.abs().min(3.0 * p.abs().min(q.abs())) * p.signum()
    };
    Vec2::new(one(p.x, q.x), one(p.y, q.y))
}

/// Was ein Knochen tut
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Turn,
    Shift,
    Grow,
}
#[derive(Clone, Debug)]
pub struct Motion {
    pub secs: f32,
    pub blend: f32,
    pub over: bool,
    round: bool,
    ease: Ease,
    tracks: Vec<(usize, Kind, Track)>,
    /// Teil, Zeiten und was es dann zeigt, `None` = nichts
    pub show: Vec<(usize, Vec<(f32, Option<usize>)>)>,
}
impl Motion {
    pub fn new(
        d: &MotionDesc,
        bone: &dyn Fn(&str) -> Result<usize>,
        part: &dyn Fn(&str) -> Result<usize>,
    ) -> Result<Self> {
        ensure!(d.secs > 0.0, "secs is missing, the length in seconds");
        let mut tracks = vec![];
        for (n, k) in &d.turn {
            let keys = k.iter().map(|k| (k.0, Vec2::new(k.1.to_radians(), 0.0))).collect();
            tracks.push((bone(n)?, Kind::Turn, Track::new(keys, d.secs).with_context(|| format!("turn.{n}"))?));
        }
        for (all, kind, what) in [(&d.shift, Kind::Shift, "move"), (&d.grow, Kind::Grow, "grow")] {
            for (n, k) in all {
                let keys = k.iter().map(|k| (k.0, Vec2::new(k.1, k.2))).collect();
                tracks.push((bone(n)?, kind, Track::new(keys, d.secs).with_context(|| format!("{what}.{n}"))?));
            }
        }
        let mut show = vec![];
        for (n, k) in &d.show {
            let rises = k.windows(2).all(|k| k[0].0 < k[1].0);
            ensure!(rises, "show.{n}: the seconds have to rise from value to value");
            let one = |k: &(f32, String)| -> Result<(f32, Option<usize>)> {
                Ok((k.0, if k.1.is_empty() { None } else { Some(part(&k.1)?) }))
            };
            show.push((part(n)?, k.iter().map(one).collect::<Result<Vec<_>>>()?));
        }
        let round = !d.once && d.next.is_none();
        let blend = d.blend.unwrap_or(0.1).max(0.0);
        Ok(Self { secs: d.secs, blend, over: d.over, round, ease: d.ease, tracks, show })
    }
    /// Alle Knochen, die sie bewegt, auf ihre Werte zur Zeit `t` ziehen, mit dem Gewicht `w`
    pub fn apply(&self, t: f32, w: f32, all: &mut [Local]) {
        let round = self.round.then_some(self.secs);
        for (bone, kind, track) in &self.tracks {
            let (v, l) = (track.at(t.clamp(0.0, self.secs), self.ease, round), &mut all[*bone]);
            match kind {
                Kind::Turn => l.turn += (v.x - l.turn) * w,
                Kind::Shift => l.shift = l.shift.lerp(v, w),
                Kind::Grow => l.grow = l.grow.lerp(v, w),
            }
        }
    }
    /// Dieselbe Bewegung als Folge von Abschnitten, an deren Anfang je ein Ereignis liegt: So spielt sie jeder ab, der
    /// Bilderfolgen kennt
    pub fn clip(name: &str, d: &MotionDesc) -> Result<Clip> {
        let mut events = d.events.clone();
        events.sort_by(|a, b| a.0.total_cmp(&b.0));
        ensure!(events.iter().all(|e| (0.0..=d.secs).contains(&e.0)), "events: the seconds go from 0 to {}", d.secs);
        let mut starts = vec![0.0];
        let mut out = vec![];
        for (t, what) in events {
            // Ganz am Ende hieße: am Anfang der nächsten Runde
            let t = t.min(d.secs - 1e-3).max(0.0);
            if t > starts[starts.len() - 1] + 1e-4 {
                starts.push(t);
            }
            out.push((starts.len() as u32 - 1, what));
        }
        let ends = starts.iter().skip(1).copied().chain([d.secs]);
        let frames = starts.iter().zip(ends).map(|(a, b)| (0, (b - a).max(1e-4))).collect();
        let once = d.once || d.next.is_some();
        Ok(Clip { name: name.into(), frames, once, next: d.next.clone(), events: out })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn track(k: &[(f32, f32)]) -> Track {
        Track(k.iter().map(|k| (k.0, Vec2::new(k.1, 0.0))).collect())
    }
    #[test]
    fn smooth_values_meet_their_keys_and_never_overshoot() {
        let t = track(&[(0.0, 0.0), (0.1, 10.0), (0.8, 12.0)]);
        let at = |x: f32| t.at(x, Ease::Smooth, Some(1.0)).x;
        assert!((at(0.1) - 10.0).abs() < 1e-4 && (at(0.8) - 12.0).abs() < 1e-4);
        assert!((0..100).all(|i| (-1e-3..=12.001).contains(&at(i as f32 / 100.0))));
        // Die Schleife schließt sich ohne Sprung
        assert!((at(0.9999) - at(0.0)).abs() < 0.05);
    }
    #[test]
    fn a_single_run_holds_its_last_value() {
        let t = track(&[(0.2, 1.0), (0.4, 3.0)]);
        let at = |x: f32, e| t.at(x, e, None).x;
        assert_eq!([at(0.0, Ease::Smooth), at(1.0, Ease::Smooth)], [1.0, 3.0]);
        assert!((at(0.3, Ease::Linear) - 2.0).abs() < 1e-5 && at(0.3, Ease::Step) == 1.0);
    }
    #[test]
    fn events_split_the_clip() {
        let d = MotionDesc {
            secs: 1.0,
            events: vec![(0.75, "b".into()), (0.25, "a".into()), (0.0, "z".into())],
            ..Default::default()
        };
        let c = Motion::clip("walk", &d).unwrap();
        assert_eq!(c.frames.iter().map(|f| f.1).collect::<Vec<_>>(), [0.25, 0.5, 0.25]);
        assert_eq!(c.events.iter().map(|e| (e.0, e.1.as_str())).collect::<Vec<_>>(), [(0, "z"), (1, "a"), (2, "b")]);
    }
}
