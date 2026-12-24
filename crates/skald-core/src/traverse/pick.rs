//! Hat die Figur Aufnahmen fürs Klettern, wird je Hindernis die genommen, die am besten passt: eine für die Mauer bis zum
//! Bauch, eine andere für die Kante über dem Kopf. Den Weg und die Griffe bestimmt weiter die ertastete Geometrie.
use super::{clips, ctx::wrap, way::Way};
use crate::anim::{Acts, Clip, ClipSet, Want, beat, beat_at, choose};
use glam::{Quat, Vec3};
use std::sync::Arc;

/// Passt keine besser als so, bleibt es bei den eingebauten Haltungen
const WORST: f32 = 6.0;

/// Welche Aufnahmen zur Wahl stehen
#[derive(Clone, Debug)]
pub struct Choice {
    acts: Arc<Acts>,
    /// Zuletzt genommen
    last: Option<String>,
}
/// Aufnahme eines Wegs
#[derive(Clone, Debug)]
pub struct Take {
    pub clip: Arc<Clip>,
    /// Sekunden in ihr zu jedem Anteil des Wegs
    beat: Vec<f32>,
}
impl Take {
    /// Stelle in der Aufnahme, wenn der Anteil `x` des Wegs hinter ihr liegt
    pub fn at(&self, x: f32) -> f32 {
        beat_at(&self.beat, x)
    }
    /// Stelle nach `t` von `len` Sekunden, und wie schnell sie laufen muss, um im nächsten Bild an der nächsten zu sein.
    /// So kommt jedes ihrer Ereignisse genau einmal
    pub fn now(&self, t: f32, len: f32, dt: f32) -> (f32, f32) {
        let at = self.at(t / len);
        (at, (self.at((t + dt) / len) - at) / dt.max(1e-4))
    }
}

impl Choice {
    pub fn new(acts: Arc<Acts>) -> Self {
        Self { acts, last: None }
    }
    /// Dem Weg eine Aufnahme geben, wenn es eine passende gibt
    pub fn dress(&mut self, mut w: Box<Way>, clips: &ClipSet) -> Box<Way> {
        // Zwei Kanten in einem Zug: So eine Aufnahme gibt es nicht
        if w.next.is_some() {
            return w;
        }
        let up = matches!(w.name, "step_up" | "climb_up");
        let name = [Some(w.name), up.then_some("mantle")].into_iter().flatten().find(|n| self.acts.has(n));
        let found = match name {
            Some(n) => self.find(&w, self.acts.pool(clips, n).1),
            // Gleichnamig mit der eingebauten, aber aufgenommen
            None => clips::find(clips, w.clip).filter(|c| c.recorded()),
        };
        let Some(clip) = found else { return w };
        self.last = Some(clip.name.clone());
        // Aufnahmen lassen sich mehr Zeit als ein Spiel. Schwung lässt sich nicht dehnen
        let most = if matches!(w.name, "vault" | "leap" | "catch" | "drop_to" | "reach_up") { 1.15 } else { 1.5 };
        w.stretch((clip.len / w.len()).clamp(1.0, most));
        // Wie weit sie sich beugt, steht schon in der Aufnahme
        w.stops.iter_mut().for_each(|s| s.lean = 0.0);
        let len = w.len();
        let beat = beat(&clip, |x| w.at(x * len).0.y / w.size);
        w.take = Some(Take { clip, beat });
        w
    }
    fn find(&self, w: &Way, all: Vec<Arc<Clip>>) -> Option<Arc<Clip>> {
        let (a, b) = (w.stops.first()?.pos, w.stops.last()?.pos);
        let high = w.stops.iter().map(|s| s.pos.y).fold(b.y, f32::max);
        let want = Want {
            way: Some(Quat::from_rotation_y(-w.yaw[0].to_radians()) * ((b - a) / w.size).with_y(0.0)),
            yaw: Some(wrap(w.yaw[1] - w.yaw[0]).to_radians()),
            rise: Some((b.y - a.y) / w.size),
            top: Some((high - a.y) / w.size),
            last: self.last.as_deref(),
            ..Want::default()
        };
        choose(all, &want, true).into_iter().next().filter(|p| p.cost < WORST).map(|p| p.clip)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        probe::{boxes, with},
        way::Then,
    };
    use super::*;
    use crate::anim::{ActDesc, climber};

    #[test]
    fn the_height_decides_and_the_way_keeps_its_ends() {
        with(&boxes("wahl", &[]), |_, me| {
            let mut me = me.clone();
            me.vel = Vec3::ZERO;
            let me = &me;
            let mut clips =
                ClipSet([("mantle_low", 0.9), ("mantle_high", 2.0)].map(|(n, h)| climber(n, h, 2.4)).into());
            let d = [("mantle".to_string(), ActDesc::default())].into();
            let mut c = Choice::new(Arc::new(Acts::load(&d, &mut clips, true).unwrap()));
            let mut go = |name, high: f32| {
                let end = me.pos + Vec3::Y * high * me.s;
                let w = Way::new(name, "tr_mantle", me, me.yaw, Then::Walk(Vec3::ZERO));
                let w = c.dress(Box::new(w.to(0.4, me.pos, 10.0).to(0.8, end, 0.0)), &clips);
                assert!((w.at(w.len()).0 - end).length() < 1e-3);
                (w.take.as_ref().map(|t| t.clip.name.clone()), w)
            };
            assert_eq!(go("step_up", 0.8).0.as_deref(), Some("mantle_low"));
            assert_eq!(go("let_down", -2.0).0, None, "that way there is no recording");
            assert_eq!(go("mantle", 4.0).0, None, "nothing is that high");
            let (name, w) = go("mantle", 2.1);
            assert_eq!(name.as_deref(), Some("mantle_high"));
            assert!((w.len() - 1.8).abs() < 1e-3 && w.stops.iter().all(|s| s.lean == 0.0), "{}", w.len());
            let t = w.take.unwrap();
            assert!(t.at(0.0) == 0.0 && (t.at(1.0) - 2.4).abs() < 1e-3);
            // Der Weg steigt erst im letzten Teil, die Aufnahme gleichmäßig: Sie wartet auf ihn
            assert!(t.at(1.0 / 3.0) < 0.5 && t.now(0.2, 1.8, 0.1).1 < t.now(1.3, 1.8, 0.1).1, "{}", t.at(1.0 / 3.0));
            let (at, pace) = t.now(0.9, 1.8, 0.1);
            assert!((at + pace * 0.1 - t.at(1.0 / 1.8)).abs() < 1e-4);
        });
    }
}
