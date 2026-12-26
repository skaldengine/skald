mod help;

use anyhow::bail;
use help::{ENGINE, GAME, after};
use skald_upgrade::{Files, Plan, files, plan, recover, unfinished, write};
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
    assert!(!recover(&game.dir).unwrap());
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
