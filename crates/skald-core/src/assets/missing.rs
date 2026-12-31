use super::{Assets, Load};
use crate::files;
use anyhow::{Result, bail};
use skald_scene::SceneDesc;
use skald_work::gather;
use std::collections::{BTreeMap, BTreeSet};

impl Assets {
    pub fn ready(&self, models: &BTreeSet<String>) -> Result<()> {
        let miss = self.lacks(models)?;
        if miss.is_empty() { Ok(()) } else { bail!(self.missing(&miss)) }
    }
    pub fn ready_unseen(&self, models: &BTreeSet<String>) -> Result<()> {
        let miss = self.no_models(models);
        if miss.is_empty() { Ok(()) } else { bail!(self.missing(&miss)) }
    }
    fn no_models(&self, models: &BTreeSet<String>) -> Vec<String> {
        let all: Vec<&String> = models.iter().collect();
        let there = gather(all.len(), 64, |part, out| out.extend(all[part].iter().map(|m| self.cook.has_mesh(m))));
        let miss = all.into_iter().zip(there).filter(|m| !m.1);
        miss.map(|(m, _)| format!("model '{m}'{}", self.cook.deeper(m))).collect()
    }
    pub fn lacks(&self, models: &BTreeSet<String>) -> Result<Vec<String>> {
        if crate::FLAT {
            return Ok(vec![]);
        }
        let mut miss = self.no_models(models);
        let sets = self.named_sets()?.into_iter().filter(|(s, _)| !self.cook.has_set(s));
        miss.extend(sets.map(|(s, by)| match by {
            Some(m) => format!("texture set '{s}' (material '{m}')"),
            None => format!("texture set '{s}' (a shader in effects/ or scenes/)"),
        }));
        Ok(miss)
    }
    pub fn named_sets(&self) -> Result<BTreeMap<String, Option<String>>> {
        let mats = self.materials()?;
        let all = !(files::finished() && self.info.load == Load::Scene);
        let used = mats.iter().filter(|_| all);
        let shelf = self.shelf_for(&mats);
        let own = used.flat_map(|(n, m)| m.every_set(&shelf).map(move |s| (s.clone(), Some(n.clone()))));
        let mut sets: BTreeMap<_, _> = own.collect();
        for s in self.shader_sets(None)? {
            sets.entry(s).or_insert(None);
        }
        Ok(sets)
    }
    pub fn is_flat_game(&self) -> bool {
        let all = self.list("scenes", "toml");
        !all.is_empty() && all.iter().all(|s| SceneDesc::head(self, s).is_ok_and(|s| s.is_flat()))
    }
    fn missing(&self, miss: &[String]) -> String {
        let (n, name) = (miss.len(), self.game.file_name().unwrap_or_default().to_string_lossy());
        let [own, art] = [&self.game, &self.cook.art].map(|p| p.display().to_string());
        let mut t = format!(
            "The game '{name}' is missing {n} files: {}{}",
            miss[..n.min(5)].join(", "),
            if n > 5 { format!(" and {} more ('skald check --all' lists them)", n - 5) } else { String::new() }
        );
        t += &format!("\nSearched for models/ and textures/ in {own}, then in {art}.");
        let gone = |f: &&&str| self.game.join(f).is_symlink() && !self.game.join(f).exists();
        for folder in ["models", "textures"].iter().filter(gone) {
            t += &format!(
                "\nThe folder {folder}/ of the game is a link, and the folder it leads to does not exist: bring that \
                 folder back, or put the files themselves into {folder}/ of the game."
            );
        }
        if n > 5 && !self.cook.art.join("models").read_dir().is_ok_and(|mut d| d.next().is_some()) {
            t += "\nMany games keep their models and textures outside of the repository. The README of the game \
                  says where to get them.\n\
                  A game that needs nothing else:  skald new mygame";
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    #[cfg(unix)]
    fn link(to: &Path, at: &Path) {
        std::os::unix::fs::symlink(to, at).unwrap();
    }
    #[cfg(windows)]
    fn link(to: &Path, at: &Path) {
        let made = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(at).arg(to).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    }
    #[test]
    fn a_link_that_leads_nowhere_is_named_when_files_are_missing() {
        let d = std::env::temp_dir().join(format!("skald-needs-{}", std::process::id()));
        fs::remove_dir_all(&d).ok();
        fs::create_dir_all(d.join("game/textures")).unwrap();
        fs::create_dir_all(d.join("elsewhere")).unwrap();
        let mut a = Assets::bare();
        a.folder.game = d.join("game");
        let miss = ["model 'chair'".to_string()];
        assert!(!a.missing(&miss).contains("a link"), "{}", a.missing(&miss));
        link(&d.join("elsewhere"), &d.join("game").join("models"));
        assert!(!a.missing(&miss).contains("a link"), "{}", a.missing(&miss));
        fs::remove_dir(d.join("elsewhere")).unwrap();
        let told = a.missing(&miss);
        assert!(told.contains("folder models/ of the game is a link") && !told.contains("folder textures/"), "{told}");
        fs::remove_dir_all(d).ok();
    }
}
