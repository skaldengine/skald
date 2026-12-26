use super::Assets;
use crate::{input::Actions, texts::Texts};
use anyhow::{Context, Result};
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};

const MOST: usize = 6;

fn tell(text: String) {
    static TOLD: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    if TOLD.lock().unwrap().insert(text.clone()) {
        log::warn!("{text}");
    }
}
fn list(all: &[String]) -> String {
    let more = all.len().saturating_sub(MOST);
    let named = all[..all.len() - more].join(", ");
    if more > 0 { format!("{named} and {more} more") } else { named }
}
impl Assets {
    pub fn for_example(&self, scene: &str) -> Result<Option<Self>> {
        let Some(package) = self.packs.owner_of_example(scene) else { return Ok(None) };
        let mut a = self.clone();
        a.folder.packs = self.packs.staged(scene);
        a.saves = self.trials.clone();
        a.desk.example = true;
        a.desk.settings = self.desk.settings.with_example(&a.folder)?;
        if a.packs.all_lent().iter().any(|f| f.starts_with("texts/")) {
            a.texts = Arc::new(Texts::load(&a.folder)?);
        }
        let at = package.dir.join("example");
        let copy = a.packs.not_lent();
        if !copy.is_empty() {
            tell(format!(
                "The scene {scene} runs without {}, such files work only in the folder of a game. To see the scene \
                 as it is meant, copy them from {} beside game.toml",
                list(&copy),
                at.display()
            ));
        }
        let own = a.replaced()?;
        if !own.is_empty() {
            tell(format!(
                "The scene {scene} uses what this game has instead of the same from the package: {}. If it does not \
                 play as its page says, open it in a new game",
                list(&own)
            ));
        }
        Ok(Some(a))
    }
    pub(crate) fn example_with_models(&self, scene: &str) -> Result<Option<Self>> {
        let Some(mut a) = self.for_example(scene)? else { return Ok(None) };
        let models = self.example_models(scene)?;
        if !models.iter().all(|m| self.models.contains_key(m)) {
            self.ready_unseen(&models)?;
            a.load_infos(&models)?;
        }
        Ok(Some(a))
    }
    pub(crate) fn example_of(&self, scene: &str) -> Option<&str> {
        self.packs.owner_of_example(scene).map(|p| &p.info.name[..])
    }
    pub fn actions_in(&self, scene: &str) -> Result<Arc<Actions>> {
        let a = self.for_example(scene).with_context(|| format!("scene '{scene}'"))?;
        Ok(a.as_ref().unwrap_or(self).desk.settings.actions.clone())
    }
}
