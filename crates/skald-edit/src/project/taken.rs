use super::{Project, disk::Refresh, file::File, fresh};
use anyhow::{Result, ensure};
use std::{fs, io::ErrorKind};

pub type Before = (String, Option<String>);

impl Project {
    pub fn take_in(&mut self, label: &str, all: &[Before]) -> Result<Refresh> {
        ensure!(!self.is_open(), "finish the open transaction before reading the files again");
        let mut r = Refresh::default();
        self.begin(label);
        for (file, was) in all {
            if let Err(e) = self.take_one(file, was.as_deref(), &mut r) {
                r.errors.push((file.clone(), format!("{e:#}")));
            }
        }
        self.commit();
        if let Err(e) = self.open_prefabs() {
            r.errors.push(("prefabs".into(), format!("{e:#}")));
        }
        r.conflicts = self.conflicts.clone();
        Ok(r)
    }
    fn take_one(&mut self, file: &str, was: Option<&str>, r: &mut Refresh) -> Result<()> {
        if !self.files.contains_key(file) {
            let Some(was) = was else {
                self.appeared(file, r);
                return Ok(());
            };
            let f = File::read(file, was, || fresh(&mut self.next))?;
            if let Some(t) = &mut self.trial {
                t.opened(file, &f);
            }
            self.files.insert(file.into(), f);
        }
        let now = match fs::read_to_string(self.place(file)) {
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            now => Some(now?),
        };
        self.compare(file, now, r);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{actions::Author, project::Over};
    use std::path::PathBuf;

    const LAMP: &str = "[[object]]\nname = \"lamp\"\npos = [0, 0, 0]\n";

    struct Game(PathBuf);
    impl Game {
        fn new(name: &str) -> Self {
            let d = std::env::temp_dir().join(format!("skald_taken_{}_{name}", std::process::id()));
            fs::remove_dir_all(&d).ok();
            ["scenes", "scripts"].iter().for_each(|f| fs::create_dir_all(d.join(f)).unwrap());
            fs::write(d.join("scenes/a.toml"), LAMP).unwrap();
            fs::write(d.join("materials.toml"), "[gold]\nrough = 0.2\n").unwrap();
            Self(d)
        }
        fn write(&self, file: &str, text: &str) {
            fs::write(self.0.join(file), text).unwrap();
        }
        fn read(&self, file: &str) -> Option<String> {
            fs::read_to_string(self.0.join(file)).ok()
        }
    }
    impl Drop for Game {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    #[test]
    fn what_a_command_wrote_is_a_step_of_whoever_called_it() {
        let (g, claude) = (Game::new("step"), Author::agent("Claude"));
        let mut p = Project::new(&g.0);
        p.open_scene("a").unwrap();
        let gold = g.read("materials.toml").unwrap();
        g.write("scenes/a.toml", &LAMP.replace("[0, 0, 0]", "[4, 0, 0]"));
        g.write("materials.toml", &format!("{gold}\n[brick]\nrough = 0.9\n"));
        g.write("scripts/new.luau", "print(1)\n");
        let all = [
            ("scenes/a.toml".to_string(), Some(LAMP.to_string())),
            ("materials.toml".into(), Some(gold.clone())),
            ("scripts/new.luau".into(), None),
        ];
        let r = p.signed(&claude, |p| p.take_in("Run: many", &all)).unwrap();
        assert!(r.errors.is_empty() && r.conflicts.is_empty() && !p.is_dirty(), "{r:?}");
        let new = p.foreign_since(0);
        assert_eq!(new.len(), 3, "{new:?}");
        assert!(new.iter().all(|f| f.by.is(&claude)));
        assert_eq!(p.own(&claude, false), ["Run: many"]);

        p.undo_of(&claude, Over::Ask).unwrap();
        p.save().unwrap();
        assert_eq!((g.read("scenes/a.toml").unwrap(), g.read("materials.toml").unwrap()), (LAMP.into(), gold));
        assert_eq!(g.read("scripts/new.luau"), None);
    }
    #[test]
    fn files_the_human_had_written_are_nobody_elses() {
        let (g, human) = (Game::new("mine"), Author::human());
        let mut p = Project::new(&g.0);
        p.open_scene("a").unwrap();
        g.write("scenes/a.toml", &format!("{LAMP}\n[[object]]\nname = \"crate\"\n"));
        let r = p.refresh_own("Back to \"One\"").unwrap();
        assert!(r.files == ["scenes/a.toml"] && p.find("a", "crate").is_some(), "{r:?}");
        assert!(p.foreign_since(0).is_empty() && p.authors().iter().all(|by| by.is(&human)));
        assert!(p.own(&human, false).is_empty() && p.nothing_of(false).contains("Back to \"One\""));

        g.write("scenes/a.toml", LAMP);
        p.refresh().unwrap();
        let new = p.foreign_since(0);
        assert!(new.len() == 1 && new[0].by.is(&Author::file()), "{new:?}");
    }
    #[test]
    fn what_the_human_has_not_saved_stays() {
        let g = Game::new("unsaved");
        let mut p = Project::new(&g.0);
        p.open_scene("a").unwrap();
        let lamp = p.find("a", "lamp").unwrap();
        p.set(lamp, "glow", serde_json::json!(2)).unwrap();
        g.write("scenes/a.toml", &LAMP.replace("[0, 0, 0]", "[4, 0, 0]"));
        let all = [("scenes/a.toml".to_string(), Some(LAMP.to_string()))];
        p.signed(&Author::agent(""), |p| p.take_in("Run: one", &all)).unwrap();
        let value = |key: &str| p.get(lamp, key).unwrap();
        assert_eq!((value("pos"), value("glow")), (serde_json::json!([4, 0, 0]), serde_json::json!(2)));
        assert!(p.is_dirty());
    }
}
