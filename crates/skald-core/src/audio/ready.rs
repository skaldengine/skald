//! Klänge, deren Datei noch lädt oder nie laden wird.
use super::{
    Audio,
    item::{Clip, Item, Owner},
};

/// Lädt die Datei so lange, beginnt der Klang trotzdem von vorn. Danach käme er zu spät, und seine Zeit läuft (s)
const PATIENT: f32 = 0.5;
/// Sprache darf später beginnen, denn niemand sonst sagt, was darin steht (s)
const SPEECH: f32 = 10.0;

pub(super) fn unreadable(name: &str) -> String {
    format!("Sound '{name}' stays silent, because its file cannot be read")
}
impl Audio {
    /// Wie lang ein Klang ist, steht erst fest, wenn seine Datei geladen ist. Kommt sie nie, geht er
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
}
impl Item {
    /// Seine Datei fehlt noch: Kommt sie gleich, beginnt er dann von vorn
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
