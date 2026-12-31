use super::note::{FIRST, MORE, Note, SURE};
use crate::Gpu;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

const DEATHS: usize = 3;

#[derive(Default)]
pub(super) struct Care {
    file: PathBuf,
    who: String,
    pub all: bool,
    dead: BTreeSet<String>,
}
#[derive(Default)]
struct Blame {
    sure: usize,
    maybe: usize,
}

impl Care {
    pub fn of(gpu: &Gpu, driver: &Path) -> Self {
        let file = driver.with_extension("careful");
        let who = format!("Skald {}, {}, {}", env!("CARGO_PKG_VERSION"), gpu.limits.name, gpu.limits.driver);
        let care = Self::read(file, who);
        care.say();
        care
    }
    fn read(file: PathBuf, who: String) -> Self {
        let text = fs::read_to_string(&file).unwrap_or_default();
        let deaths: Vec<_> = text.lines().filter_map(|l| Note::parse(l, &who)).collect();
        if deaths.is_empty() {
            if !text.is_empty() {
                fs::remove_file(&file).ok();
            }
            file.parent().map(fs::create_dir_all);
            return Self { file, who, ..Self::default() };
        }
        let mut each = BTreeMap::<_, Blame>::new();
        for (kind, program) in &deaths {
            let b = each.entry(*program).or_default();
            *if *kind == SURE { &mut b.sure } else { &mut b.maybe } += 1;
        }
        let many = deaths.iter().filter(|d| d.0 != MORE).count() > DEATHS;
        let all = many || each.values().any(|b| b.sure > 1 || b.maybe > 2);
        let dead = each.iter().filter(|(_, b)| b.sure > 0 || b.maybe > 1).map(|(p, _)| p.to_string()).collect();
        Self { file, who, all, dead }
    }
    fn say(&self) {
        let programs = self.dead.iter().map(|p| p.rsplit_once(' ').map_or(p.as_str(), |p| p.0));
        let programs = programs.collect::<Vec<_>>().join(", ");
        let again =
            format!("After an update of the driver it tries the usual way again, or delete {}.", self.file.display());
        if self.all {
            log::warn!(
                "The graphics driver died several times while it made {}, so Skald makes them one after \
                 the other and without optimization now: the first start like this takes longer. {again}",
                if programs.is_empty() { "pipelines" } else { &programs }
            );
        } else if !programs.is_empty() {
            log::warn!(
                "The graphics driver died while it made {programs}. Skald does without it where something else draws the \
                 same, and has it made without optimization where nothing does. {again}"
            );
        }
    }
    pub fn note(&self, program: &str) -> &'static Note {
        Note::keep(&self.file, &self.who, program)
    }
    pub fn is_calm(&self) -> bool {
        self.dead.is_empty()
    }
    pub fn died(&self, program: &str) -> bool {
        self.dead.contains(program)
    }
    pub fn slows(&self, program: &str) -> bool {
        self.all || self.died(program)
    }
    pub fn store(&self, driver: &Path) -> (PathBuf, bool) {
        if !self.all {
            return (driver.into(), false);
        }
        let own = driver.with_extension("slow");
        let time = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
        let older = time(&own) <= time(&self.file);
        (own, older)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::note::{Making, remember_death};

    const BARE: &str = "own_resolve_1.slang [resolve_own_bare] 00000000000000a1";
    const LIGHT: &str = "rt.slang [lighting] 00000000000000b2";

    struct Room(PathBuf);
    impl Room {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("skald_care_{name}_{}", std::process::id()));
            fs::remove_dir_all(&dir).ok();
            Self(dir)
        }
        fn driver(&self) -> PathBuf {
            self.0.join("cache/pipelines.bin")
        }
        fn start(&self, driver: &str) -> Care {
            Care::read(self.driver().with_extension("careful"), format!("a card, driver {driver}"))
        }
        fn dies(&self, program: &str) {
            let care = self.start("1");
            let _making = Making::new(care.note(program));
            assert_eq!(remember_death(false), Some(program));
        }
    }
    impl Drop for Room {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    #[test]
    fn one_death_costs_only_the_program_that_was_being_made() {
        let r = Room::new("one");
        let first = r.start("1");
        assert!(!first.all && first.is_calm() && !first.slows(BARE));
        drop(Making::new(first.note(BARE)));
        assert!(r.start("1").is_calm(), "it was made");
        r.dies(BARE);
        for _ in 0..3 {
            let next = r.start("1");
            assert!(!next.all && next.died(BARE) && !next.slows(LIGHT), "nothing else becomes slower");
            assert_eq!(next.store(&r.driver()), (r.driver(), false), "what is stored stays in use");
        }
        assert!(!r.start("1").died(&BARE.replace("a1", "a2")), "its text has changed");
        assert!(r.start("2").is_calm() && r.start("1").is_calm(), "a new driver begins again");
    }
    #[test]
    fn a_program_that_dies_twice_or_many_that_die_once_need_the_careful_way() {
        let r = Room::new("twice");
        r.dies(LIGHT);
        assert!(r.start("1").slows(LIGHT) && !r.start("1").all);
        r.dies(LIGHT);
        let care = r.start("1");
        assert!(care.all && care.slows(BARE) && !care.died(BARE));
        let (store, forget) = care.store(&r.driver());
        assert!(store != r.driver() && forget, "nothing is stored for it yet");
        let r = Room::new("many");
        for k in 0..=DEATHS {
            assert!(!r.start("1").all);
            r.dies(&format!("{k}.slang [x] 1"));
        }
        assert!(r.start("1").all);
    }
    #[test]
    fn who_only_ran_beside_a_death_is_blamed_when_it_happens_again() {
        let write = |r: &Room, all: &[(u8, &str)]| {
            let care = r.start("1");
            all.iter().for_each(|(kind, p)| care.note(p).write(*kind));
        };
        let r = Room::new("beside");
        write(&r, &[(FIRST, LIGHT), (MORE, BARE)]);
        assert!(r.start("1").is_calm());
        write(&r, &[(FIRST, BARE), (MORE, "other")]);
        let care = r.start("1");
        assert!(care.died(BARE) && !care.died(LIGHT) && !care.died("other") && !care.all);
    }
    #[test]
    fn a_death_somewhere_else_blames_nobody() {
        let r = Room::new("else");
        let care = r.start("1");
        let making = Making::new(care.note(BARE));
        let elsewhere = |ours| std::thread::spawn(move || remember_death(ours)).join().unwrap();
        assert_eq!(elsewhere(true), None);
        assert!(!r.driver().with_extension("careful").exists(), "the engine itself died");
        drop(making);
        assert_eq!(remember_death(false), None);
        assert!(r.start("1").is_calm());
    }
}
