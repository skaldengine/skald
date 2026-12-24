//! In einer anderen Szene oder Zone: was weiterklingt, was ausklingt und wo es jetzt ist.
use super::{
    Audio,
    item::{Item, Owner, Place},
    voice,
};
use glam::Vec3;

/// So lange hat die neue Szene Zeit, einen Dauerklang wieder zu nennen (s)
const WAIT: f32 = 1.0;

impl Audio {
    /// Ihre Quellen und Grundgeräusche gibt es nicht mehr. Hat die nächste die gleichen, klingen sie ohne Lücke weiter
    pub(super) fn leave_scene(&mut self) {
        self.emit.clear();
        self.beds.clear();
        self.bodies.clear();
        self.let_go(|o| matches!(o, Owner::Spot(..) | Owner::Bed(..) | Owner::Body(_)));
    }
    /// Diese klingen aus, wenn sie nicht bald wieder jemand nennt
    pub(super) fn let_go(&mut self, which: impl Fn(&Owner) -> bool) {
        self.items.iter_mut().filter(|i| i.looped && which(&i.owner)).for_each(|i| i.left = Some(WAIT));
    }
    /// Von den Dauerklängen der Skripte darf bleiben, was das neue auch nennt
    fn let_scripts_go(&mut self) {
        self.let_go(|o| matches!(o, Owner::Key(_) | Owner::Air(..)));
    }
    /// Nahtloser Wechsel: Alles steht jetzt um `shift` woanders, und die Figuren haben neue Nummern
    pub(super) fn pass(&mut self, shift: Vec3, ids: &[(u32, u32)]) {
        self.leave_scene();
        self.let_scripts_go();
        for i in &mut self.items {
            i.at = i.at.map(|p| p + shift);
            match &mut i.place {
                Place::At(p) => *p += shift,
                Place::On(id, _) => match ids.iter().find(|x| x.0 == *id) {
                    Some(x) => *id = x.1,
                    None => i.fall_off(),
                },
                Place::Flat | Place::Along(..) | Place::Outside => {}
            }
        }
    }
    /// Schnitt: Hinter jeder Nummer steckt jetzt ein anderes Ding. Nach dem Laden gilt auch von Musik, Mischpult und
    /// Werten nichts mehr
    pub(super) fn cut(&mut self, loaded: bool) {
        self.leave_scene();
        self.let_scripts_go();
        self.items.iter_mut().filter(|i| matches!(i.place, Place::On(..))).for_each(Item::fall_off);
        if loaded {
            self.stop(&Owner::Voice, voice::CUT);
            self.values.clear();
            self.blend.rest(&self.book);
            self.music.rest(&mut self.board, 0.5);
        }
    }
}
impl Item {
    /// Sein Ding ist weg: Er verhallt, wo es war
    pub fn fall_off(&mut self) {
        self.place = self.at.map_or(Place::Flat, Place::At);
        if self.looped {
            self.leave(0.3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::Assets,
        scene::SceneDesc,
        world::{AudioCmd, Ring, World},
    };
    fn hum(key: &str, how: Ring) -> AudioCmd {
        AudioCmd::Loop { key: key.into(), name: "synth:wind".into(), vol: 1.0, fade: 0.1, how }
    }
    #[test]
    fn loops_the_next_scene_does_not_name_fade_out() {
        let sound = toml::from_str("[[ambience]]\nsound = \"synth:wind\"\n").unwrap();
        let mut bed = SceneDesc::default();
        bed.sound = sound;
        let mut wood = World::new(&Assets::bare(), "wood", bed, 1).unwrap();
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        (wood.input.dt, w.input.dt) = (0.1, 0.1);
        let mut a = Audio::tape(&[]).unwrap();
        wood.audio.extend(["old", "both"].map(|k| hum(k, Ring::default())));
        a.update(&mut wood);
        assert_eq!(a.items.len(), 3);
        w.audio.extend([AudioCmd::Cut { loaded: false }, hum("both", Ring::default())]);
        for _ in 0..40 {
            a.update(&mut w);
        }
        assert!(a.items.len() == 1 && a.items[0].is_key("both"));
    }
    #[test]
    fn a_seam_moves_the_sounds_along() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        let mut a = Audio::tape(&[]).unwrap();
        w.audio.push(hum("fall", Ring { pos: Some(Vec3::X), ..Default::default() }));
        a.update(&mut w);
        a.pass(Vec3::Y * 4.0, &[]);
        assert!(matches!(a.items[0].place, Place::At(p) if p == Vec3::new(1.0, 4.0, 0.0)));
        assert!(!a.items[0].leaving);
    }
}
