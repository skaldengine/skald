//! Eine andere Szene oder ein geladener Spielstand: Was dort niemand mehr nennt, verklingt.
use super::{
    Audio,
    item::{Owner, Place},
    voice,
};

/// So lange hat ein Skript Zeit, einen Dauerklang wieder zu nennen (s)
const AGAIN: f32 = 1.0;
/// Und die Szene selbst mit ihren Quellen und Grundgeräuschen
const SOON: f32 = 0.5;

impl Audio {
    /// Was zu Dingen und Orten der alten Szene gehörte, bleibt nur, wenn die neue es auch hat
    pub(super) fn leave_scene(&mut self) {
        self.emit.clear();
        self.beds.clear();
        self.bodies.clear();
        let local = |o: &Owner| matches!(o, Owner::Spot(..) | Owner::Bed(..) | Owner::Body(_));
        self.items.iter_mut().filter(|i| local(&i.owner)).for_each(|i| i.left = Some(SOON));
    }
    /// Dauerklänge aus Skripten, die nicht bald wieder jemand nennt, blenden aus
    pub(super) fn pass(&mut self) {
        self.items.iter_mut().filter(|i| i.is_keyed()).for_each(|i| i.left = Some(AGAIN));
    }
    /// Ein Schnitt. Nach dem Laden gilt auch von Musik, Mischpult und Werten nichts mehr
    pub(super) fn cut(&mut self, loaded: bool) {
        self.leave_scene();
        self.pass();
        for i in &mut self.items {
            // Unter dieser Nummer steht jetzt vielleicht etwas anderes
            if let Place::On(..) = i.place {
                i.place = i.at.map_or(Place::Flat, Place::At);
            }
        }
        if loaded {
            self.stop(&Owner::Voice, voice::CUT);
            self.values.clear();
            self.blend.rest(&self.book);
            self.music.rest(&mut self.board, 0.5);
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

    fn world(name: &str, scene: &str) -> World {
        let d: SceneDesc = toml::from_str(scene).unwrap();
        let mut w = World::new(&Assets::bare(), name, d, 1).unwrap();
        w.input.dt = 1.0 / 60.0;
        w
    }
    fn run(a: &mut Audio, w: &mut World, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            a.update(w);
            a.record(1.0 / 60.0);
        }
    }
    #[test]
    fn a_new_scene_does_not_sound_like_the_last_one() {
        let bed = "[[sound.ambience]]\nsound = \"synth:wind\"\n";
        let (mut wood, mut cellar) = (world("wood", bed), world("cellar", ""));
        let mut a = Audio::tape(&[]).unwrap();
        let hum = |key: &str| AudioCmd::Loop {
            key: key.into(),
            name: "synth:wind".into(),
            vol: 1.0,
            fade: 0.1,
            how: Ring::default(),
        };
        wood.audio.extend([hum("fire"), hum("clock")]);
        run(&mut a, &mut wood, 0.5);
        assert_eq!(a.items.len(), 3);
        cellar.audio.extend([AudioCmd::Cut { loaded: false }, hum("clock")]);
        run(&mut a, &mut cellar, 4.0);
        assert_eq!(a.items.len(), 1);
        assert!(a.items[0].is_key("clock"));
    }
}
