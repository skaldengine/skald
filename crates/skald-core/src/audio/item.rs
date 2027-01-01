use super::{
    book::{Book, SoundRule},
    play::{SLOWEST, reach, span},
    shape::Shape,
};
use crate::acoustics::{Heard, Route};
use glam::Vec3;
use skald_sound::{
    mixer::{ECHOES, Params, Tap},
    synth,
};
use std::sync::{Arc, atomic::AtomicU64};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Owner {
    Nobody,
    Key(String),
    Spot(u32, u32, i8),
    Bed(usize, bool),
    Air(String, bool),
    Voice,
    Caller(usize),
    Body(u32),
    Film(String),
}
#[derive(Clone, Debug)]
pub(super) enum Clip {
    File { name: String, version: usize },
    Synth { kind: String, seed: u32 },
    Live(usize),
}
#[derive(Clone, Debug)]
pub(super) enum Place {
    Flat,
    At(Vec3),
    On(u32, Vec3),
    Along(Arc<Shape>, i8),
    Outside,
}
pub(super) struct Item {
    pub owner: Owner,
    pub name: String,
    pub clip: Clip,
    pub rule: Arc<SoundRule>,
    pub bus: usize,
    pub bus_name: String,
    pub place: Place,
    pub gain: f32,
    pub pitch: f32,
    pub values: [f32; 4],
    pub size: Option<f32>,
    pub range: f32,
    pub least: f32,
    pub priority: f32,
    pub sky: bool,
    pub level: f32,
    pub goal: f32,
    pub rate: f32,
    pub looped: bool,
    pub clock: f32,
    pub fresh: bool,
    pub held: f32,
    pub wait: f32,
    pub length: f32,
    pub leaving: bool,
    pub left: Option<f32>,
    pub voice: Option<u32>,
    pub sent: Params,
    pub shaped: [f32; 4],
    pub route: Route,
    pub heard: Heard,
    pub taps: [Tap; ECHOES],
    pub at: Option<Vec3>,
    pub doppler: f32,
    pub followed: [f32; 2],
    pub loud: f32,
    pub turn: u32,
    pub told: Option<Arc<AtomicU64>>,
}
impl Item {
    pub fn is_key(&self, key: &str) -> bool {
        matches!(&self.owner, Owner::Key(k) | Owner::Air(k, _) if k == key)
    }
    pub fn is_struck(&self) -> bool {
        !self.looped && matches!(&self.clip, Clip::Synth { kind, .. } if synth::ends(kind))
    }
    pub fn leave(&mut self, fade: f32) {
        self.leaving = true;
        self.fade_to(0.0, fade);
        self.goal = 0.0;
    }
    pub fn fade_to(&mut self, goal: f32, secs: f32) {
        if (goal - self.goal).abs() > 1e-4 || self.rate == 0.0 {
            self.goal = goal;
            self.rate = (goal - self.level).abs() / secs.max(0.005);
        }
    }
    pub fn adopt(&mut self, b: &Book) {
        self.bus = b.desk.bus(&self.bus_name).unwrap_or(0);
        let mut new = b.sound.get(&self.name).cloned().unwrap_or_default();
        if matches!(self.owner, Owner::Caller(_)) {
            new.doppler = 0.0;
        }
        if new == *self.rule {
            return;
        }
        let old = std::mem::replace(&mut self.rule, Arc::new(new.clone()));
        let far = self.range == reach(&self.owner, &old, self.size);
        if self.size == span(old.size) {
            self.size = span(new.size);
        }
        if far {
            self.range = reach(&self.owner, &new, self.size);
        }
        if self.priority == old.priority {
            self.priority = new.priority;
        }
        if self.values == old.values {
            self.values = new.values;
        }
        self.gain = match self.gain {
            0.0 => skald_sound::gain(new.volume),
            g => g * skald_sound::gain(new.volume - old.volume),
        };
        self.pitch = (self.pitch * new.pitch / old.pitch).max(SLOWEST);
    }
    pub fn own(&self) -> f32 {
        self.gain * self.level * self.followed[0]
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        assets::Assets,
        audio::{
            Audio,
            book::{Book, SoundRule},
        },
        scene::SceneDesc,
        world::{AudioCmd, Ring, World},
    };
    use std::sync::Arc;
    #[test]
    fn a_loop_that_runs_follows_the_changed_file() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.input.dt = 0.02;
        let mut a = Audio::tape(&[]).unwrap();
        let book = |print: u64, r: SoundRule| {
            let r = SoundRule { files: vec!["synth:wind".into()], ..r };
            Arc::new(Book { sound: [("hum".to_string(), r)].into(), print, ..Default::default() })
        };
        w.book = book(1, SoundRule { range: Some(30.0), ..Default::default() });
        for (key, range) in [("a", None), ("b", Some(7.0))] {
            let how = Ring { pos: Some(glam::Vec3::X), range, ..Default::default() };
            w.audio.push(AudioCmd::Loop { key: key.into(), name: "hum".into(), vol: 1.0, fade: 0.0, how });
        }
        a.update(&mut w);
        let of = |a: &Audio| a.items.iter().map(|i| (i.range, i.gain, i.priority)).collect::<Vec<_>>();
        assert_eq!(of(&a), [(30.0, 1.0, 50.0), (7.0, 1.0, 50.0)]);
        w.book = book(2, SoundRule { range: Some(80.0), volume: -20.0, priority: 90.0, ..Default::default() });
        a.update(&mut w);
        let now = of(&a);
        assert_eq!(now.iter().map(|x| x.0).collect::<Vec<_>>(), [80.0, 7.0], "what the script says itself stays");
        assert!(now.iter().all(|x| (x.1 - 0.1).abs() < 1e-3 && x.2 == 90.0), "{now:?}");
    }
}
