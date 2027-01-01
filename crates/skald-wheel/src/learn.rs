use crate::{AXES, Fit, Profile, Rig, Role, Turn};

const STILL: f64 = 0.7;
const SHAKY: f32 = 0.01;
const FAR: f32 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    Left,
    Right,
    Quarter,
    Force,
    Pedal(Role),
}
impl Goal {
    pub const ALL: [(&str, Self); 8] = [
        ("left", Self::Left),
        ("right", Self::Right),
        ("quarter", Self::Quarter),
        ("force", Self::Force),
        ("throttle", Self::Pedal(Role::Throttle)),
        ("brake", Self::Pedal(Role::Brake)),
        ("clutch", Self::Pedal(Role::Clutch)),
        ("handbrake", Self::Pedal(Role::Handbrake)),
    ];
    pub fn of(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|g| g.0 == name).map(|g| g.1)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Learned {
    pub id: String,
    pub goal: Goal,
    pub axis: usize,
    pub from: f32,
    pub to: f32,
}
impl Learned {
    pub fn apply(&self, p: &mut Profile) -> Option<f32> {
        let plain = Turn::plain(self.axis);
        match self.goal {
            Goal::Left => p.steer = Some(Turn { left: self.to, right: 1.0 - self.to, ..plain }),
            Goal::Right => {
                let left = p.steer.map_or(1.0 - self.to, |t| t.left);
                p.steer = Some(Turn { left, centre: (left + self.to) * 0.5, right: self.to, ..plain });
            }
            Goal::Quarter => {
                let t = p.steer.unwrap_or(plain);
                let part = (self.to - t.centre) / (t.right - t.centre);
                return Some(((180.0 / part) / 10.0).round() * 10.0).filter(|d| (180.0..=2520.0).contains(d));
            }
            Goal::Force => {}
            Goal::Pedal(r) => {
                p.fits.insert(r, Fit { axis: self.axis, rest: self.from, full: self.to });
            }
        }
        None
    }
}

#[derive(Clone, Debug)]
struct Track {
    id: String,
    axis: usize,
    from: f32,
    to: f32,
    at: f32,
    still: f64,
}

#[derive(Clone, Debug)]
pub struct Learn {
    goal: Goal,
    all: Vec<Track>,
}
impl Learn {
    pub fn new(goal: Goal, rig: &Rig, now: f64) -> Self {
        let main = rig.main().map(|p| &p.found.id);
        let steer = |p: &crate::Part| p.profile.steer.map(|t| t.axis);
        let fits = |p: &crate::Part, k: usize| {
            p.found.axes[k]
                && match goal {
                    Goal::Left => Some(&p.found.id) == main,
                    Goal::Right | Goal::Quarter => Some(&p.found.id) == main && steer(p).is_none_or(|a| a == k),
                    Goal::Force => false,
                    Goal::Pedal(_) => Some(&p.found.id) != main || steer(p).unwrap_or(0) != k,
                }
        };
        let track = |p: &crate::Part, k: usize| {
            let v = p.raw.axes[k];
            Track { id: p.found.id.clone(), axis: k, from: v, to: v, at: v, still: now }
        };
        let of = |p| (0..AXES).filter(move |k| fits(p, *k)).map(move |k| track(p, k));
        Self { goal, all: rig.parts().iter().flat_map(of).collect() }
    }
    pub fn goal(&self) -> Goal {
        self.goal
    }
    pub fn step(&mut self, rig: &Rig, now: f64) -> Option<Learned> {
        for t in &mut self.all {
            let Some(p) = rig.parts().iter().find(|p| p.found.id == t.id) else { continue };
            let v = p.raw.axes[t.axis];
            if (v - t.at).abs() > SHAKY {
                (t.at, t.still) = (v, now);
            }
            if (v - t.from).abs() > (t.to - t.from).abs() {
                t.to = v;
            }
        }
        let far = |t: &&Track| (t.to - t.from).abs();
        let t = self.all.iter().max_by(|a, b| far(a).total_cmp(&far(b)))?;
        let (way, now_at) = (far(&t), (t.at - t.from).abs());
        let held = now - t.still >= STILL;
        let centre = || rig.main().and_then(|p| p.profile.steer).map_or(0.5, |s| s.centre);
        let done = match self.goal {
            Goal::Left | Goal::Right => way > FAR && held && now_at > way - 2.0 * SHAKY,
            Goal::Quarter => way > 0.03 && held && (0.03..0.45).contains(&(t.at - centre()).abs()),
            Goal::Force => false,
            Goal::Pedal(_) => way > FAR && now_at < way * 0.25,
        };
        let to = if self.goal == Goal::Quarter { t.at } else { t.to };
        done.then(|| Learned { id: t.id.clone(), goal: self.goal, axis: t.axis, from: t.from, to })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Found, Kind, Raw};
    fn rig(axis: usize, v: f32, p: &Profile) -> Rig {
        let f = Found::new(1, 2, "", Kind::Wheel).with(&[0, 1, 2], 4, true);
        let mut raw = Raw::default();
        (raw.axes[1], raw.axes[2]) = (1.0, 1.0);
        raw.axes[axis] = v;
        let mut g = Rig::default();
        g.see(&[(f, raw)], false, 0.0);
        g.dress(|_| (p.clone(), Default::default()));
        g
    }
    fn run(goal: Goal, axis: usize, p: &Profile, way: &[(f64, f32)]) -> Option<Learned> {
        let mut l = Learn::new(goal, &rig(axis, way[0].1, p), way[0].0);
        way.iter().find_map(|(now, v)| l.step(&rig(axis, *v, p), *now))
    }
    #[test]
    fn a_wheel_is_measured_from_stop_to_stop() {
        let mut p = Profile::default();
        let l = run(Goal::Left, 0, &p, &[(0.0, 0.5), (0.5, 0.2), (1.0, 0.1), (1.4, 0.1), (1.8, 0.1)]).unwrap();
        assert_eq!((l.axis, l.to, l.apply(&mut p)), (0, 0.1, None));
        let r = run(Goal::Right, 0, &p, &[(2.0, 0.1), (3.0, 0.8), (4.0, 0.8)]).unwrap();
        r.apply(&mut p);
        let t = p.steer.unwrap();
        assert!((t.centre - 0.45).abs() < 1e-5 && t.right == 0.8 && t.left == 0.1);
        let q = run(Goal::Quarter, 0, &p, &[(5.0, 0.8), (6.0, 0.45), (7.0, 0.45), (7.1, 0.52), (8.0, 0.52)]).unwrap();
        assert_eq!(q.apply(&mut p), Some(900.0));
    }
    #[test]
    fn a_pedal_counts_when_it_comes_back() {
        let mut p = Profile::default();
        assert_eq!(run(Goal::Pedal(Role::Brake), 2, &p, &[(0.0, 1.0), (1.0, 0.1), (3.0, 0.1)]), None);
        let l = run(Goal::Pedal(Role::Brake), 2, &p, &[(0.0, 1.0), (1.0, 0.1), (3.0, 0.98)]).unwrap();
        l.apply(&mut p);
        assert_eq!(p.fits[&Role::Brake], Fit { axis: 2, rest: 1.0, full: 0.1 });
    }
    #[test]
    fn nothing_is_learned_from_a_twitch() {
        let p = Profile::default();
        assert_eq!(run(Goal::Left, 0, &p, &[(0.0, 0.5), (1.0, 0.45), (3.0, 0.45)]), None);
        assert_eq!(run(Goal::Pedal(Role::Throttle), 0, &p, &[(0.0, 0.5), (1.0, 0.0), (2.0, 0.5)]), None);
    }
}
