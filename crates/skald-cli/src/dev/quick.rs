use super::Dev;
use crate::session::Session;
use anyhow::Result;

impl Dev {
    pub(super) fn quick(&self, s: &mut Session, saved: &[String]) -> Result<bool> {
        let bound = self.still || s.error.is_some() || s.e.game.is_online() || !s.e.game.script.faults().is_empty();
        let head = format!("scenes/{}.toml", s.e.game.world.borrow().scene_name);
        let (heads, rest): (Vec<&str>, Vec<&str>) = saved.iter().map(|f| &f[..]).partition(|f| *f == head);
        let plants = |f: &&str| f.starts_with("biomes/") && f.ends_with(".toml");
        if bound || saved.is_empty() || !rest.iter().all(plants) {
            return Ok(false);
        }
        s.e.release();
        if !heads.is_empty() && !s.e.game.world.borrow_mut().renew_env(&s.e.a)? {
            return Ok(false);
        }
        Ok(rest.is_empty() || s.e.replant(&rest)?)
    }
}
