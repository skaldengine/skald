mod help;

use anyhow::bail;
use help::{ENGINE, GAME, after};
use skald_upgrade::{Files, Plan, Start, files, last, plan, recover, unfinished, write};
use std::{
    cell::RefCell,
    fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
};

struct Game {
    dir: PathBuf,
    before: Files,
    plan: Plan,
}
impl Game {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-upgrade-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let all = [
            ("game.toml", GAME),
            ("scenes/start.toml", "# Mine\n[[entity]]\nname = \"a\"\nmass = 2\n"),
            ("scenes/start/more.toml", "[[light]]\npower = 2\n"),
            ("scripts/parts/drum.luau", "local Drum = {}\nreturn Drum\n"),
            ("scripts/start.luau", "print(1)\n"),
        ];
        for (file, text) in all {
            fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
            fs::write(dir.join(file), text).unwrap();
        }
        let before = files(&dir).unwrap();
        let plan = plan(&before, ENGINE, true).unwrap();
        assert_eq!(plan.changes.len(), 4);
        Self { dir, before, plan }
    }
    fn write(&self, step: &dyn Fn(&str) -> anyhow::Result<()>) -> anyhow::Result<()> {
        write(&self.dir, &self.dir.join("cache/upgrade/x"), &self.plan, &|| Ok(()), step)
    }
    fn is_old(&self, at: &str) {
        assert_eq!(files(&self.dir).unwrap(), self.before, "{at}");
        assert!(!self.dir.join(".upgrade").exists(), "{at}");
        assert!(!self.dir.join("scripts/components").exists(), "{at}");
    }
}
impl Drop for Game {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}
fn steps(name: &str) -> Vec<String> {
    let (game, all) = (Game::new(name), RefCell::new(vec![]));
    game.write(&|s| {
        all.borrow_mut().push(s.to_string());
        Ok(())
    })
    .unwrap();
    all.into_inner()
}

#[test]
fn a_whole_run_swaps_everything_and_keeps_the_old_files() {
    let game = Game::new("whole");
    game.write(&|_| Ok(())).unwrap();
    assert_eq!(files(&game.dir).unwrap(), after(&game.before, &game.plan));
    assert!(!game.dir.join(".upgrade").exists());
    for c in &game.plan.changes {
        assert_eq!(fs::read(game.dir.join("cache/upgrade/x").join(&c.old)).unwrap(), c.before);
    }
    assert!(recover(&game.dir).unwrap().is_none());
    assert_eq!(files(&game.dir).unwrap(), after(&game.before, &game.plan));
}

#[test]
fn an_error_at_any_step_leaves_the_game_as_it_was() {
    let all = steps("steps_error");
    assert!(all.len() > 12 && all.last().unwrap() == "checked", "{all:?}");
    for at in &all {
        let game = Game::new("error");
        let told = game.write(&|s| if s == at { bail!("the disk is full") } else { Ok(()) }).unwrap_err();
        assert!(format!("{told:#}").contains("the disk is full"), "{told:#}");
        game.is_old(at);
    }
}

#[test]
fn a_run_that_was_killed_is_taken_back_by_the_next_one() {
    for at in steps("steps_killed") {
        let game = Game::new("killed");
        let died = catch_unwind(AssertUnwindSafe(|| {
            game.write(&|s| if s == at { std::panic::resume_unwind(Box::new(0)) } else { Ok(()) })
        }));
        assert!(died.is_err(), "{at}");
        let half = files(&game.dir).unwrap() != game.before;
        assert!(unfinished(&game.dir) || !half, "{at}: nobody can tell that only some files are new");
        recover(&game.dir).unwrap();
        assert!(!unfinished(&game.dir), "{at}");
        game.is_old(&at);
        game.write(&|_| Ok(())).unwrap();
        assert_eq!(files(&game.dir).unwrap(), after(&game.before, &game.plan), "{at}");
    }
}

#[test]
fn a_game_that_does_not_load_afterwards_gets_its_old_files_back() {
    let game = Game::new("check");
    let keep = game.dir.join("cache/upgrade/x");
    let check = || -> anyhow::Result<()> { bail!("it does not load") };
    assert!(write(&game.dir, &keep, &game.plan, &check, &|_| Ok(())).is_err());
    game.is_old("check");
}

#[test]
fn work_that_was_saved_in_between_is_not_lost() {
    let game = Game::new("between");
    let scene = game.dir.join("scenes/start.toml");
    fs::write(&scene, "# newer\n").unwrap();
    assert!(game.write(&|_| Ok(())).is_err());
    assert_eq!(fs::read_to_string(&scene).unwrap(), "# newer\n");
    fs::write(&scene, &game.before["scenes/start.toml"]).unwrap();
    let died = catch_unwind(AssertUnwindSafe(|| {
        game.write(&|s| if s == "checked" { std::panic::resume_unwind(Box::new(0)) } else { Ok(()) })
    }));
    assert!(died.is_err());
    fs::write(&scene, "# saved after the crash\n").unwrap();
    recover(&game.dir).unwrap();
    game.is_old("between");
    let saved = game.dir.join("cache/upgrade/x/changed_since/scenes/start.toml");
    assert_eq!(fs::read_to_string(saved).unwrap(), "# saved after the crash\n");
}

fn killed(at: &str, run: impl Fn(&dyn Fn(&str) -> anyhow::Result<()>) -> anyhow::Result<()>) {
    let stop =
        |s: &str| -> anyhow::Result<()> { if s == at { std::panic::resume_unwind(Box::new(0)) } else { Ok(()) } };
    assert!(catch_unwind(AssertUnwindSafe(|| run(&stop))).is_err(), "{at}");
}

#[test]
fn a_killed_run_is_taken_back_in_a_moved_game_without_its_cache() {
    let game = Game::new("moved");
    killed("swapped scenes/start.toml", |step| game.write(step));
    fs::remove_dir_all(game.dir.join("cache")).unwrap();
    let there = game.dir.with_extension("there");
    fs::remove_dir_all(&there).ok();
    fs::rename(&game.dir, &there).unwrap();
    let back = recover(&there);
    let now = files(&there);
    fs::remove_dir_all(&there).unwrap();
    let back = back.unwrap().unwrap();
    assert!(back.changed.is_none() && back.files.contains(&"scenes/start.toml".to_string()));
    assert_eq!(now.unwrap(), game.before);
}

#[test]
fn a_finished_upgrade_is_taken_back_unless_somebody_worked_on() {
    let game = Game::new("undo");
    let keeps = [game.dir.join("cache/upgrade/x")];
    assert!(last(&game.dir, &keeps).unwrap().is_none(), "there was no upgrade yet");
    assert!(game.write(&|s| if s == "checked" { bail!("no") } else { Ok(()) }).is_err());
    fs::write(game.dir.join("scenes/start.toml"), "# work\n").unwrap();
    assert!(last(&game.dir, &keeps).unwrap().is_none(), "an upgrade that failed is none");
    fs::write(game.dir.join("scenes/start.toml"), &game.before["scenes/start.toml"]).unwrap();
    game.write(&|_| Ok(())).unwrap();
    let scene = game.dir.join("scenes/start.toml");
    let new = fs::read(&scene).unwrap();
    fs::write(&scene, "# newer\n").unwrap();
    let told = last(&game.dir, &keeps).err().unwrap().to_string();
    assert!(told.starts_with("Changed since the upgrade: scenes/start.toml. "), "{told}");
    fs::write(&scene, new).unwrap();
    let taken = last(&game.dir, &keeps).unwrap().unwrap();
    taken.write(&game.dir, &|_| Ok(())).unwrap();
    game.is_old("undo");
    assert!(keeps[0].join("taken_back/scripts/components/drum.luau").exists(), "the new files are kept as well");
    assert!(last(&game.dir, &keeps).unwrap().is_none());
    game.write(&|_| Ok(())).unwrap();
    assert!(last(&game.dir, &keeps).unwrap().is_some());
}

#[test]
fn a_way_back_that_was_killed_leaves_the_upgraded_game() {
    for at in ["begun", "swapped scenes/start.toml", "removed scripts/components/drum.luau", "checked"] {
        let game = Game::new("undo_killed");
        let keeps = [game.dir.join("cache/upgrade/x")];
        game.write(&|_| Ok(())).unwrap();
        let taken = last(&game.dir, &keeps).unwrap().unwrap();
        killed(at, |step| taken.write(&game.dir, step));
        recover(&game.dir).unwrap();
        assert_eq!(files(&game.dir).unwrap(), after(&game.before, &game.plan), "{at}");
        last(&game.dir, &keeps).unwrap().unwrap().write(&game.dir, &|_| Ok(())).unwrap();
        game.is_old(at);
    }
}

#[test]
fn packages_that_came_with_an_upgrade_go_with_it() {
    for at in ["", "begun", "swapped packages.lock", "swapped game.toml", "checked"] {
        let mut game = Game::new("packages");
        let [head, lock] = ["game.toml", "packages.lock"].map(|f| game.dir.join(f));
        let start = Start::of(&game.dir);
        let add = || {
            fs::write(&head, format!("{GAME}\n[packages]\nlamps = \"1.0\"\n")).unwrap();
            fs::write(&lock, "# The lamps\n").unwrap();
        };
        add();
        start.put_back(&game.dir).unwrap();
        game.is_old(at);
        assert!(!lock.exists());
        add();
        game.plan = plan(&files(&game.dir).unwrap(), ENGINE, true).unwrap();
        start.enter(&game.dir, &mut game.plan);
        if at.is_empty() {
            game.write(&|_| Ok(())).unwrap();
            assert!(lock.exists() && fs::read_to_string(&head).unwrap().contains("[packages]"));
            let taken = last(&game.dir, &[game.dir.join("cache/upgrade/x")]).unwrap().unwrap();
            assert_eq!(taken.gone, ["packages.lock"]);
            taken.write(&game.dir, &|_| Ok(())).unwrap();
        } else {
            killed(at, |step| game.write(step));
            assert!(recover(&game.dir).unwrap().unwrap().changed.is_none(), "{at}");
        }
        game.is_old(at);
        assert!(!lock.exists(), "{at}");
    }
}
