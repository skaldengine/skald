use super::{
    Audio,
    item::{Clip, Item, Owner},
};
use skald_sound::synth;

const PATIENT: f32 = 0.5;
const SPEECH: f32 = 10.0;
const LOST: f32 = 10.0;
const STRUCK: f32 = 1.0;
const AGAIN: f32 = 1.0;

pub(super) fn unreadable(name: &str) -> String {
    format!("Sound '{name}' stays silent, because its file cannot be read")
}
impl Audio {
    pub(super) fn see_files(&mut self) {
        let mut lost = vec![];
        for i in self.items.iter_mut().filter(|i| i.length == f32::INFINITY && !i.leaving) {
            let Clip::File { name, version } = &i.clip else { continue };
            if let Some(s) = self.lib.secs(name, *version) {
                i.length = s;
            } else if self.lib.is_broken(name, *version) {
                lost.push(unreadable(&i.name));
                i.leave(0.0);
            }
        }
        lost.into_iter().for_each(|m| self.tell(m));
    }
    pub(super) fn ended(&mut self, voice: u32) {
        self.items.retain(|i| i.looped || i.voice != Some(voice));
        let once = |i: &Item| matches!(&i.clip, Clip::Synth { kind, .. } if synth::ends(kind));
        for i in self.items.iter_mut().filter(|i| i.voice == Some(voice) && !i.leaving && !once(i)) {
            (i.voice, i.wait) = (None, AGAIN);
        }
    }
}
impl Item {
    pub fn last(&self) -> f32 {
        match self.clip {
            _ if self.length.is_finite() => self.length,
            Clip::File { .. } => LOST,
            _ if self.is_struck() => STRUCK,
            _ => f32::INFINITY,
        }
    }
    pub fn hold(&mut self) {
        self.held += self.clock;
        if !self.looped && self.held < if self.owner == Owner::Voice { SPEECH } else { PATIENT } {
            self.clock = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        assets::Assets,
        audio::Audio,
        scene::SceneDesc,
        world::{AudioCmd, Ring, World},
    };
    #[test]
    fn what_nobody_hears_does_not_pile_up() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.input.dt = 0.1;
        let mut a = Audio::tape(&[]).unwrap();
        let far = Ring { pos: Some(glam::Vec3::X * 500.0), range: Some(20.0), ..Default::default() };
        for _ in 0..5 {
            w.audio.push(AudioCmd::Play { name: "synth:wood".into(), how: far.clone() });
        }
        a.update(&mut w);
        assert_eq!(a.items.len(), 5);
        assert!(a.items.iter().all(|i| i.clock == 0.0), "a click would be over before it began");
        for _ in 0..15 {
            a.update(&mut w);
        }
        assert!(a.items.is_empty());
    }
    #[test]
    fn values_that_are_no_numbers_do_no_harm() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.input.dt = 1.0 / 60.0;
        let mut a = Audio::tape(&[]).unwrap();
        let hum = |vol, pitch| {
            let (key, name) = ("hum".into(), "synth:wind".into());
            AudioCmd::Loop { key, name, vol, fade: 0.1, how: Ring { pitch: Some(pitch), ..Default::default() } }
        };
        let bad = f32::NAN;
        w.audio.push(hum(1.0, 1.0));
        for c in [hum(bad, 1.0), hum(1.0, bad), AudioCmd::Value { name: "x".into(), value: bad }] {
            w.audio.push(c);
            a.update(&mut w);
            a.record(0.1);
        }
        assert_eq!((a.items.len(), a.missing.len()), (1, 2));
        assert!(a.record(0.2).iter().any(|x| x.abs() > 1e-3));
    }
    #[test]
    fn a_loop_that_broke_off_begins_again() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.input.dt = 0.1;
        let mut a = Audio::tape(&[]).unwrap();
        let (key, name) = ("hum".into(), "synth:wind".into());
        w.audio.push(AudioCmd::Loop { key, name, vol: 1.0, fade: 0.1, how: Ring::default() });
        a.update(&mut w);
        a.update(&mut w);
        let old = a.items[0].voice.unwrap();
        a.ended(old);
        a.update(&mut w);
        assert!(a.items.len() == 1 && a.items[0].voice.is_some_and(|v| v != old));
    }
    #[test]
    fn a_file_that_cannot_be_read_takes_no_place() {
        let dir = std::env::temp_dir().join(format!("skald-broken-{}", std::process::id()));
        let sounds = dir.join("sounds");
        std::fs::create_dir_all(&sounds).unwrap();
        std::fs::write(sounds.join("bad.wav"), b"this is no sound").unwrap();
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.input.dt = 1.0 / 60.0;
        let mut a = Audio::tape(&[sounds]).unwrap();
        for _ in 0..20 {
            w.audio.push(AudioCmd::Play { name: "bad".into(), how: Ring::default() });
            let (key, name) = ("hum".into(), "bad".into());
            w.audio.push(AudioCmd::Loop { key, name, vol: 1.0, fade: 0.0, how: Ring::default() });
            a.update(&mut w);
            a.record(1.0 / 60.0);
        }
        assert!(a.items.is_empty(), "{}", a.items.len());
        assert_eq!(a.missing.len(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
