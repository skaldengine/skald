//! Sprachaufnahmen der Geschichte: immer nur eine, im Raum und mit seinem Hall. Gelesen wird im Hintergrund.
use super::{Audio, item::Owner, play::senseless};
use crate::world::{Ring, World};
use glam::Vec3;
use std::path::Path;

/// So schnell bricht eine Zeile ab (s)
pub(super) const CUT: f32 = 0.12;

impl Audio {
    pub(super) fn speak(&mut self, file: &Path, pos: Option<Vec3>, vol: f32, w: &World) {
        self.stop(&Owner::Voice, CUT);
        let name = file.to_string_lossy().into_owned();
        // Auch eine Zeile, die längst zu Ende ist, liegt noch im Speicher
        if let Some(old) = self.spoken.replace(name.clone()).filter(|n| *n != name) {
            self.lib.forget(&old);
        }
        self.lib.add(&name, file);
        // Auch aus der Ferne zu verstehen
        let how =
            Ring { pos, vol: Some(vol), range: Some(40.0), least: Some(0.3), priority: Some(100.0), ..Ring::default() };
        if !how.is_whole() {
            return self.tell(senseless(&name));
        }
        let Some(mut i) = self.make(Owner::Voice, &name, &how, w) else { return };
        (i.level, i.goal) = (vol, vol);
        self.items.push(i);
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        assets::Assets,
        audio::Audio,
        scene::SceneDesc,
        world::{AudioCmd, World},
    };
    #[test]
    fn only_one_line_is_spoken_at_a_time() {
        let dir = std::env::temp_dir().join(format!("skald-voice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tone = |hz: f32| (0..48000).map(|i| 0.3 * (i as f32 * hz * 1.3e-4).sin()).collect::<Vec<f32>>();
        let files = [("a", 440.0), ("b", 660.0)].map(|(n, hz)| {
            let f = dir.join(format!("{n}.wav"));
            skald_sound::clip::save(&f, &tone(hz), 1).unwrap();
            f
        });
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.input.dt = 1.0 / 60.0;
        let mut a = Audio::tape(&[]).unwrap();
        for f in files {
            w.audio.push(AudioCmd::Voice { file: f, pos: None, vol: 1.0 });
            for _ in 0..20 {
                a.update(&mut w);
                assert!(a.record(1.0 / 60.0).iter().all(|x| x.abs() < 0.9));
            }
        }
        assert_eq!(a.items.len(), 1);
        assert_eq!(a.lib.stock().1, 1, "the line before is still in memory");
        assert!(a.record(0.1).iter().any(|x| x.abs() > 0.05));
        w.audio.push(AudioCmd::VoiceStop);
        for _ in 0..20 {
            a.update(&mut w);
            a.record(1.0 / 60.0);
        }
        assert!(a.items.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
