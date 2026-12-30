use crate::Folder;
use anyhow::{Result, bail};
use std::collections::BTreeSet;

pub fn likely<'a>(name: &str, among: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let own = name.rsplit('/').next();
    let all: BTreeSet<&str> = among.into_iter().filter(|n| n.rsplit('/').next() == own && *n != name).collect();
    let all: Vec<String> = all.into_iter().map(|n| format!("'{n}'")).collect();
    (!all.is_empty()).then(|| all.join(" or "))
}

fn whole<'a>(name: &'a str, is: impl Fn(&str) -> bool) -> Option<&'a str> {
    name.match_indices('/').map(|(i, _)| &name[..i]).find(|n| is(n))
}

impl Folder {
    pub(crate) fn scenes(&self) -> Vec<String> {
        let name = |f: &String| Some(f.strip_prefix("scenes/")?.strip_suffix(".toml")?.to_string());
        let all: BTreeSet<String> = self.below("scenes", "toml").iter().filter_map(name).collect();
        let own = |n: &&String| whole(n, |s| all.contains(s)).is_none() && !self.left_out.contains(n);
        all.iter().filter(own).cloned().collect()
    }
    pub fn check_scene(&self, name: &str) -> Result<()> {
        if self.packs.is_example(name) {
            return Ok(());
        }
        let there = |n: &str| self.has(&format!("scenes/{n}.toml"));
        if !there(name) {
            let Some(other) = likely(name, self.scenes().iter().map(String::as_str)) else { return Ok(()) };
            bail!("There is no scenes/{name}.toml. The name of a scene is its path below scenes/, write {other}");
        }
        if let Some(scene) = whole(name, there) {
            bail!(
                "scenes/{name}.toml is a part of the scene '{scene}', because scenes/{scene}.toml stands beside its \
                 folder. To make it a scene of its own, put it into a folder without a scene of the same name"
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Workspace;

    fn folder(name: &str, files: &[&str]) -> Folder {
        let d = std::env::temp_dir().join(format!("skald_scenes_{name}_{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        for f in files.iter().chain(&["game.toml"]) {
            let to = d.join("games/g").join(f);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, if *f == "game.toml" { "title = \"T\"\nstart = \"start\"\n" } else { "" }).unwrap();
        }
        Folder::open(&Workspace::shared("engine", &d), "g").unwrap()
    }
    #[test]
    fn a_scene_in_a_folder_has_its_path_as_its_name() {
        let files = ["start", "start/rocks", "start/camp/tents", "regions/north", "regions/north/trees", "old/north"];
        let files = files.map(|f| format!("scenes/{f}.toml"));
        let mut a = folder("paths", &files.each_ref().map(String::as_str));
        assert_eq!(a.list("scenes", "toml"), ["old/north", "regions/north", "start"]);
        assert!(a.check_scene("regions/north").is_ok() && a.check_scene("start").is_ok());
        let why = |a: &Folder, n: &str| a.check_scene(n).unwrap_err().to_string();
        assert!(why(&a, "north").contains("write 'old/north' or 'regions/north'"), "{}", why(&a, "north"));
        assert!(why(&a, "start/rocks").contains("a part of the scene 'start'"), "{}", why(&a, "start/rocks"));
        a.left_out = vec!["regions/north".into()];
        assert_eq!(a.list("scenes", "toml"), ["old/north", "start"]);
        std::fs::remove_dir_all(a.game.parent().unwrap().parent().unwrap()).unwrap();
    }
}
