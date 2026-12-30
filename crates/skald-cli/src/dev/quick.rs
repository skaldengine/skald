use super::Dev;
use crate::session::Session;
use anyhow::Result;

impl Dev {
    pub(super) fn quick(&mut self, s: &mut Session, saved: &[String]) -> Result<bool> {
        let bound = self.still || s.error.is_some() || s.e.game.is_online() || !s.e.game.script.faults().is_empty();
        let head = format!("scenes/{}.toml", s.e.game.world.borrow().scene_name);
        let (heads, rest): (Vec<&str>, Vec<&str>) = saved.iter().map(|f| &f[..]).partition(|f| *f == head);
        let (lands, plants): (Vec<&str>, Vec<&str>) = rest.into_iter().partition(|f| f.starts_with("lands/"));
        let of_biomes = |f: &&str| f.starts_with("biomes/") && f.ends_with(".toml");
        if bound || saved.is_empty() || !plants.iter().all(of_biomes) {
            return Ok(false);
        }
        if !heads.is_empty() && s.e.game.replay.has_tried(|code| !code.starts_with("world:env_pin(")) {
            return Ok(false);
        }
        s.e.release();
        if !heads.is_empty() && !s.e.game.world.borrow_mut().renew_env(&s.e.a)? {
            return Ok(false);
        }
        if !heads.is_empty() {
            s.e.game.replay.drop_tried();
        }
        if !lands.is_empty() {
            if !s.e.game.world.borrow().stands_on(&s.e.a, &lands)? {
                return Ok(false);
            }
            self.grounds(s)?;
            s.e.game.world.borrow_mut().know_shaders(&s.e.a)?;
        }
        Ok(plants.is_empty() || s.e.replant(&plants)?)
    }
}
