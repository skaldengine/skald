use super::{Audio, item::Owner};
use crate::world::{Ring, World};
use std::sync::Arc;

const SOFT: f32 = 0.05;
const GONE: f32 = 0.3;

fn known(film: &str) -> String {
    format!("film:{film}")
}
impl Audio {
    pub(super) fn stop_film(&mut self, film: &str, fade: f32) {
        self.stop(&Owner::Film(film.into()), fade.max(0.0));
        self.lib.forget(&known(film));
    }
    pub(super) fn run_films(&mut self, w: &mut World) {
        let mut films = std::mem::take(&mut w.films);
        let mut gone = vec![];
        for i in self.items.iter_mut().filter(|i| !i.leaving) {
            let Owner::Film(name) = &i.owner else { continue };
            match films.sounds().find(|f| f.0 == name) {
                Some((_, s, _, true)) => {
                    s.begun = false;
                    i.leave(SOFT);
                }
                Some((_, s, at, _)) => {
                    i.fade_to(s.vol, SOFT);
                    if i.voice.is_none() {
                        (i.clock, i.fresh) = (at as f32, true);
                    }
                }
                None => gone.push(name.clone()),
            }
        }
        gone.iter().for_each(|name| self.stop_film(name, GONE));
        for (film, s, at, _) in films.sounds().filter(|f| !f.3 && !f.1.begun) {
            s.begun = true;
            let name = known(film);
            self.lib.add(&name, &s.file);
            let how = Ring { vol: Some(s.vol), bus: Some(s.bus.clone()), priority: Some(100.0), ..Default::default() };
            let Some(mut i) = self.make(Owner::Film(film.clone()), &name, &how, w) else { continue };
            (i.level, i.goal, i.clock) = (s.vol, s.vol, at as f32);
            if !self.tape {
                s.heard = Arc::default();
                i.told = Some(s.heard.clone());
            }
            self.items.push(i);
        }
        w.films = films;
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        assets::Assets,
        audio::Audio,
        scene::SceneDesc,
        world::{AudioCmd, Films, How, World, films::tests::*},
    };
    const TICK: f32 = 1.0 / 60.0;

    fn stage(name: &str) -> (World, Audio) {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.input.dt = TICK;
        w.films = Films::new(game(name, true));
        (w, Audio::tape(&[]).unwrap())
    }
    fn tick(w: &mut World, a: &mut Audio, how: Option<How>) -> f32 {
        w.films.begin();
        w.films.step(TICK);
        if let Some(h) = how {
            w.films.draw("three", h);
        }
        a.update(w);
        a.record(TICK).iter().fold(0.0, |m, x| x.abs().max(m))
    }
    #[test]
    fn the_sound_of_a_film_starts_with_it_rests_with_it_and_goes_with_it() {
        let (mut w, mut a) = stage("audio");
        let loud = (0..6).map(|_| tick(&mut w, &mut a, Some(plain()))).fold(0.0, f32::max);
        assert!(loud > 0.05, "{loud}");
        for _ in 0..12 {
            tick(&mut w, &mut a, Some(How { paused: true, ..plain() }));
        }
        assert!(a.items.is_empty());
        tick(&mut w, &mut a, Some(plain()));
        let clock = a.items[0].clock;
        assert!((clock - 6.0 * TICK).abs() < TICK * 1.5, "it goes on where it was: {clock}");
        for _ in 0..30 {
            tick(&mut w, &mut a, None);
        }
        assert!(a.items.is_empty() && w.films.get("three").is_none());
    }
    #[test]
    fn a_stopped_film_fades_over_the_time_it_is_given_even_into_another_scene() {
        let (mut w, mut a) = stage("fade");
        for _ in 0..3 {
            tick(&mut w, &mut a, Some(plain()));
        }
        w.films.stop("three");
        w.audio.push(AudioCmd::FilmStop { name: "three".into(), fade: 0.2 });
        w.films = Films::default();
        w.scene_name = "menu".into();
        for _ in 0..6 {
            tick(&mut w, &mut a, None);
        }
        assert!(a.items.len() == 1 && a.items[0].level > 0.3 && a.items[0].level < 0.7);
        for _ in 0..8 {
            tick(&mut w, &mut a, None);
        }
        assert!(a.items.is_empty());
    }
    #[test]
    fn a_sound_that_is_over_does_not_start_again() {
        let (mut w, mut a) = stage("over");
        for _ in 0..90 {
            tick(&mut w, &mut a, Some(plain()));
        }
        assert!(a.items.is_empty() && w.films.get("three").is_some_and(|f| f.ended));
    }
}
