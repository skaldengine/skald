use super::{Dev, photos::Before};
use crate::session::Session;
use anyhow::Result;
use skald_core::world::Former;

const TRIED: &str = "'skald set' has tried a value, and the saved file wins over it";

fn is_of(scene: &str, file: &str) -> bool {
    let rest = file.strip_prefix("scenes/").and_then(|f| f.strip_prefix(scene));
    rest.is_some_and(|r| r == ".toml" || r.starts_with('/') && r.ends_with(".toml"))
}
impl Dev {
    pub(super) fn quick(&mut self, s: &mut Session, saved: &[String]) -> Result<bool> {
        let bound = self.still || s.error.is_some() || s.e.game.is_online() || !s.e.game.script.faults().is_empty();
        let scene = s.e.game.world.borrow().scene_name.clone();
        let (own, rest): (Vec<&str>, Vec<&str>) = saved.iter().map(|f| &f[..]).partition(|f| is_of(&scene, f));
        let (lands, plants): (Vec<&str>, Vec<&str>) = rest.into_iter().partition(|f| f.starts_with("lands/"));
        let of_biomes = |f: &&str| f.starts_with("biomes/") && f.ends_with(".toml");
        if bound || saved.is_empty() || !plants.iter().all(of_biomes) {
            return Ok(false);
        }
        if !own.is_empty() {
            let Some(former) = self.looks(s, own.iter().all(|f| !f[7..].contains('/')))? else { return Ok(false) };
            s.e.game.replay.drop_tried();
            self.former = Some(Before::Looks(Box::new(former))).filter(|_| self.keeps);
            self.steps.done("new values");
        }
        s.e.release();
        if !lands.is_empty() {
            if !s.e.game.world.borrow().stands_on(&s.e.a, &lands)? {
                return Ok(false);
            }
            self.grounds(s)?;
            s.e.game.world.borrow_mut().know_shaders(&s.e.a)?;
        }
        let done = plants.is_empty() || s.e.replant(&plants)?;
        self.steps.done("plants");
        Ok(done)
    }
    fn looks(&mut self, s: &mut Session, head: bool) -> Result<Option<Former>> {
        let tried = |s: &Session, what: fn(&str) -> bool| s.e.game.replay.has_tried(what);
        if tried(s, |code| !code.starts_with("world:env_pin(")) {
            self.anew = Some(TRIED.into());
            return Ok(None);
        }
        s.e.release();
        let g = &s.e.game;
        let env = g.world.borrow().scene.env.clone();
        if head && g.world.borrow_mut().renew_env(&s.e.a)? {
            return Ok(Some(Former::of_env(env)));
        }
        let why = g.world.borrow_mut().why_anew();
        if tried(s, |_| true) {
            self.anew = Some(TRIED.into());
            return Ok(None);
        }
        let new = g.world.borrow_mut().renew_things(&s.e.a, &|id| g.script.has_given(id))?;
        if new.is_none() {
            self.anew = why.or(g.world.borrow_mut().why_anew());
        }
        Ok(new)
    }
}

#[test]
fn a_scene_is_its_file_and_the_folder_beside_it() {
    assert!(is_of("mill", "scenes/mill.toml") && is_of("mill", "scenes/mill/yard/carts.toml"));
    assert!(!is_of("mill", "scenes/millpond.toml") && !is_of("mill", "scenes/mill/notes.txt"));
    assert!(!is_of("mill", "scripts/mill.luau"));
}
