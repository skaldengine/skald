//! Eine Bewegung mitschreiben und die Augenblicke heraussuchen, auf die es ankommt.
use glam::Vec3;
use skald_core::world::{Entity, World};

/// Ein Bild der Bewegung, 1/60 s
#[derive(Clone, Default, Debug)]
pub struct Beat {
    pub t: f32,
    /// Weg der Figur über dem Boden, m/s
    pub speed: f32,
    /// Mittleres Tempo der Gelenke gegenüber dem Körper, m/s
    pub motion: f32,
    /// Fuß am Boden, in der Reihenfolge von `Track::feet`
    pub feet: [bool; 4],
    pub clip: String,
    pub striking: bool,
    pub air: bool,
    /// Zeit angehalten, weil etwas getroffen hat
    pub hit: bool,
}
#[derive(Default)]
pub struct Track {
    pub beats: Vec<Beat>,
    last: Option<(Vec3, Vec<Vec3>)>,
    /// Wie die Füße heißen: zwei bei Menschen, bis zu vier bei Tieren
    pub feet: Vec<&'static str>,
    /// Ruhehöhe der Füße
    rest: [f32; 2],
}
/// Ein gewählter Augenblick und warum
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub frame: u32,
    pub why: String,
}

impl Track {
    pub fn note(&mut self, w: &World, e: &Entity) {
        const DT: f32 = 1.0 / 60.0;
        let mut b = Beat { t: (self.beats.len() + 1) as f32 * DT, hit: w.hitstop > 0.0, ..Default::default() };
        let mut joints = vec![];
        if let Some(c) = &e.char {
            joints = c.anim.global.iter().map(|g| g.1 - e.pos).collect();
            b.clip = c.anim.current().map_or(String::new(), |c| c.0.to_string());
            (b.striking, b.air) = (c.attack.is_some(), !c.grounded);
            if let Some(plan) = &c.anim.rig.beast {
                self.feet = plan.legs.iter().take(4).map(|l| paw(l.row, l.right)).collect();
                let down = c.anim.soles(e.scale.x).into_iter().map(|s| s.1 && c.grounded);
                b.feet.iter_mut().zip(down).for_each(|(f, d)| *f = d);
            } else {
                self.feet = vec!["left", "right"];
            }
            for (k, n) in ["foot_l", "foot_r"].iter().enumerate() {
                let Some(p) = c.anim.bone_pos(n) else { continue };
                let high = (p.y - w.below(p.x, p.z, p.y + 0.1).y).max(0.0);
                let rest = if self.beats.is_empty() { high } else { self.rest[k].min(high) };
                self.rest[k] = rest;
                b.feet[k] = c.grounded && high < rest + 0.025 * e.scale.y;
            }
        }
        if let Some((pos, old)) = &self.last {
            b.speed = (e.pos - *pos).with_y(0.0).length() / DT;
            let n = joints.len().min(old.len());
            b.motion = joints.iter().zip(old).map(|(a, b)| a.distance(*b)).sum::<f32>() / n.max(1) as f32 / DT;
        }
        self.last = Some((e.pos, joints));
        self.beats.push(b);
    }
    /// Höchstens `n` Augenblicke, der Reihe nach. Ereignisse zuerst, dann Wendepunkte der Bewegung.
    pub fn moments(&self, n: usize) -> Vec<Moment> {
        let b = &self.beats;
        let mut all: Vec<(f32, Moment)> = vec![];
        let mut add = |rank: f32, i: usize, why: String| all.push((rank, Moment { frame: i as u32 + 1, why }));
        if !b.is_empty() {
            add(50.0, 0, "start".into());
            add(20.0, b.len() - 1, "end".into());
        }
        for i in 1..b.len() {
            let (a, c) = (&b[i - 1], &b[i]);
            if c.hit && !a.hit {
                add(100.0, i, "hit".into());
            }
            if c.striking != a.striking {
                let (rank, what) = if c.striking { (90.0, "strike begins") } else { (70.0, "strike ends") };
                add(rank, i, what.into());
            }
            if c.clip != a.clip {
                let what = if c.clip.is_empty() { format!("{} ends", a.clip) } else { format!("{} begins", c.clip) };
                add(60.0, i, what);
            }
            if c.air != a.air {
                add(80.0, i, if c.air { "takes off" } else { "lands" }.into());
            }
            for (k, side) in self.feet.iter().enumerate() {
                if c.feet[k] && !a.feet[k] {
                    add(10.0, i, format!("{side} foot down"));
                }
            }
        }
        self.turns(&mut all);
        choose(all, n, b.len())
    }
    /// Schnellste und ruhigste Stellen: Schwung und Haltung einer Bewegung
    fn turns(&self, all: &mut Vec<(f32, Moment)>) {
        const REACH: usize = 6;
        // Drei Bilder gemittelt, sonst zählt jedes Zittern
        let m: Vec<f32> = self.beats.windows(3).map(|w| w.iter().map(|b| b.motion).sum::<f32>() / 3.0).collect();
        let top = m.iter().copied().fold(0.0, f32::max);
        for i in REACH..m.len().saturating_sub(REACH) {
            let near = &m[i - REACH..=i + REACH];
            let (lo, hi) = near.iter().fold((f32::MAX, 0.0f32), |s, v| (s.0.min(*v), s.1.max(*v)));
            let frame = i as u32 + 2;
            if m[i] == hi && hi > top * 0.25 && hi > lo * 1.3 {
                all.push((40.0 + 20.0 * hi / top, Moment { frame, why: format!("fastest, {hi:.1} m/s") }));
            } else if m[i] == lo && hi > top * 0.25 && lo < hi * 0.6 {
                all.push((30.0, Moment { frame, why: "pose, at its slowest".into() }));
            }
        }
    }
}
fn paw(row: usize, right: bool) -> &'static str {
    match (row, right) {
        (0, false) => "front left",
        (0, true) => "front right",
        (_, false) => "back left",
        (_, true) => "back right",
    }
}
/// Wichtigste zuerst nehmen, zu nahe beieinander liegende verschmelzen, dann nach der Zeit ordnen
fn choose(mut all: Vec<(f32, Moment)>, n: usize, frames: usize) -> Vec<Moment> {
    let gap = (frames / (n.max(1) * 3)).clamp(2, 12) as u32;
    all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.frame.cmp(&b.1.frame)));
    let mut out: Vec<Moment> = vec![];
    for (_, m) in all {
        if let Some(o) = out.iter_mut().find(|o| o.frame.abs_diff(m.frame) < gap) {
            if o.frame.abs_diff(m.frame) <= 1 && !o.why.contains(&m.why) && o.why.len() < 40 {
                o.why += &format!(", {}", m.why);
            }
        } else if out.len() < n {
            out.push(m);
        }
    }
    out.sort_by_key(|m| m.frame);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn events_come_before_mere_motion() {
        let beat = |i: usize| Beat {
            t: i as f32 / 60.0,
            motion: if (20..30).contains(&i) { 6.0 - (i as f32 - 25.0).abs() } else { 0.4 },
            striking: (24..28).contains(&i),
            hit: i == 26,
            ..Default::default()
        };
        let t = Track { beats: (0..90).map(beat).collect(), ..Default::default() };
        let m = t.moments(6);
        let why: Vec<_> = m.iter().map(|m| m.why.as_str()).collect();
        assert!(why.iter().any(|w| w.contains("hit")) && why[0] == "start" && m.len() <= 6, "{why:?}");
        assert!(m.windows(2).all(|p| p[0].frame < p[1].frame));
        assert!(m.iter().any(|m| m.frame == 27 && m.why.starts_with("hit")), "{why:?}");
    }
}
