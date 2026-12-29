use super::model::Part;
use crate::{assets::Cooker, files};
use std::{
    collections::HashSet,
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const LAST: usize = 2;
const AGE: Duration = Duration::from_secs(2 * 24 * 3600);
const PORTION: usize = 1000;
const LIST: &str = ".parts";
const LISTS: &str = "land_states";

pub struct Used {
    _list: File,
}

#[derive(Default)]
struct Lists {
    stay: Vec<PathBuf>,
    dead: Vec<PathBuf>,
}
#[derive(Clone)]
pub(super) struct States {
    dir: PathBuf,
    first: String,
    longer: Vec<String>,
}
fn open(p: &Path) -> std::io::Result<File> {
    File::options().read(true).write(true).create(true).truncate(false).open(p)
}
fn text(mut f: &File) -> std::io::Result<String> {
    let mut s = String::new();
    f.rewind()?;
    f.read_to_string(&mut s)?;
    Ok(s)
}
fn is_list(rest: &str) -> bool {
    rest.strip_suffix(LIST).is_some_and(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}
fn is_piece(p: &Path) -> bool {
    p.extension().and_then(|x| x.to_str()).is_some_and(|x| x == "skm" || x == "key")
}

impl States {
    pub fn new(c: &Cooker, land: &str, lands: &[String]) -> Option<Self> {
        let own = c.mesh_files(&format!("land_{land}")).1;
        let last = |l: &str| Some(Path::new(&format!("land_{l}")).file_name()?.to_str()?.to_string());
        let first = last(land)?;
        let longer = lands.iter().filter_map(|l| last(l)).map(|l| format!("{l}_"));
        let longer = longer.filter(|l| l.len() > first.len() + 1).collect();
        Some(Self { dir: own.parent()?.into(), first, longer }).filter(|_| !files::finished())
    }
    fn gate(&self) -> std::io::Result<File> {
        fs::create_dir_all(self.dir.join(LISTS))?;
        open(&self.dir.join(LISTS).join(format!("{}.gate", self.first)))
    }
    pub fn enter(&self) -> Option<File> {
        self.gate().and_then(|f| f.lock_shared().map(|_| f)).ok()
    }
    pub fn keep(&self, parts: &[Part]) -> Option<Used> {
        let mut names: Vec<&str> = parts.iter().filter_map(|p| p.model.rsplit('/').next()).collect();
        names.sort_unstable();
        let all = names.join("\n");
        let mut h = DefaultHasher::new();
        all.hash(&mut h);
        let f = open(&self.dir.join(LISTS).join(format!("{}.{:016x}{LIST}", self.first, h.finish()))).ok()?;
        f.lock_shared().ok()?;
        if text(&f).ok()? != all {
            f.unlock().ok()?;
            f.lock().ok()?;
            if text(&f).ok()? != all {
                f.set_len(0).ok()?;
                (&f).rewind().ok()?;
                (&f).write_all(all.as_bytes()).ok()?;
            }
            f.unlock().ok()?;
            f.lock_shared().ok()?;
        }
        f.set_modified(SystemTime::now()).ok()?;
        Some(Used { _list: f })
    }
    fn mine(&self, name: &str) -> bool {
        name.strip_prefix(&self.first).is_some_and(|r| r.starts_with('_'))
            && !self.longer.iter().any(|l| name.starts_with(l))
    }
    fn lists(&self) -> Option<Lists> {
        let mut l = Lists::default();
        let mut own = vec![];
        for f in fs::read_dir(self.dir.join(LISTS)).ok()? {
            let p = f.ok()?.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if name.strip_prefix(&self.first).and_then(|r| r.strip_prefix('.')).is_some_and(is_list) {
                own.push((fs::metadata(&p).and_then(|m| m.modified()).ok()?, p));
            } else if name.ends_with(LIST) {
                l.stay.push(p);
            }
        }
        own.sort_by(|a, b| b.cmp(a));
        for (n, (_, p)) in own.into_iter().enumerate() {
            let dead = n >= LAST && open(&p).is_ok_and(|f| f.try_lock().is_ok());
            if dead { l.dead.push(p) } else { l.stay.push(p) }
        }
        l.stay.sort();
        Some(l)
    }
    fn old(&self) -> Option<Vec<PathBuf>> {
        let gate = self.gate().ok()?;
        gate.lock().ok()?;
        let l = self.lists()?;
        let (stay, dead) = (names(&l.stay)?, names(&l.dead)?);
        let mut pieces = vec![];
        for f in fs::read_dir(&self.dir).ok()?.flatten() {
            let p = f.path();
            let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            if !is_piece(&p) || stay.contains(name) {
                continue;
            }
            let age = || f.metadata().ok()?.modified().ok()?.elapsed().ok();
            if dead.contains(name) || self.mine(name) && age().is_some_and(|a| a > AGE) {
                pieces.push(p);
            }
        }
        Some(pieces)
    }
    fn remove(&self, old: &[PathBuf]) -> Option<usize> {
        let (mut seen, mut used, mut n, mut left) = (None, HashSet::new(), 0, 0);
        for some in old.chunks(PORTION) {
            let gate = self.gate().ok()?;
            gate.lock().ok()?;
            let now = self.lists()?.stay;
            if seen.as_ref() != Some(&now) {
                used = names(&now)?;
                seen = Some(now);
            }
            for p in some.iter().filter(|p| !p.file_stem().and_then(|s| s.to_str()).is_some_and(|s| used.contains(s))) {
                match fs::remove_file(p) {
                    Ok(()) => n += 1,
                    Err(_) => left += usize::from(p.exists()),
                }
            }
        }
        Some(n).filter(|_| left == 0)
    }
    pub fn tidy(&self) -> Option<usize> {
        let before = self.lists()?.dead;
        let n = self.remove(&self.old()?)?;
        let gate = self.gate().ok()?;
        gate.lock().ok()?;
        for p in self.lists()?.dead.iter().filter(|p| before.contains(p)) {
            fs::remove_file(p).ok()?;
        }
        Some(n)
    }
    pub fn tidy_aside(self) {
        let work = move || {
            let n = self.tidy().unwrap_or_default();
            if n > 0 {
                log::info!("{}: {n} files of older states removed from {}", self.first, self.dir.display());
            }
        };
        if let Err(e) = std::thread::Builder::new().name("tidy land".into()).spawn(work) {
            log::warn!("Older states of a landscape stay in the cache, no thread could be started: {e}");
        }
    }
}
fn names(lists: &[PathBuf]) -> Option<HashSet<String>> {
    let mut all = HashSet::new();
    for l in lists {
        all.extend(fs::read_to_string(l).ok()?.lines().map(String::from));
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn states(name: &str, land: &str) -> States {
        let dir = std::env::temp_dir().join(format!("skald_states_{name}_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        States { dir, first: format!("land_{land}"), longer: vec![] }
    }
    fn make(s: &States, names: &[&str]) -> Used {
        let _gate = s.enter().unwrap();
        let part = |n: &&str| Part { model: format!("{}_{n}", s.first), at: Vec3::ZERO, solid: false, hidden: false };
        let parts: Vec<Part> = names.iter().map(part).collect();
        for p in &parts {
            fs::write(s.dir.join(format!("{}.skm", p.model)), b"x").unwrap();
        }
        let used = s.keep(&parts).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        used
    }
    fn age(s: &States, file: &str, days: u64) {
        let f = open(&s.dir.join(file)).unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(days * 24 * 3600)).unwrap();
    }
    fn there(s: &States, file: &str) -> bool {
        s.dir.join(file).is_file()
    }

    #[test]
    fn older_states_go_and_what_somebody_uses_stays() {
        let s = states("older", "a");
        let used = make(&s, &["first", "both"]);
        for n in ["second", "third", "fourth"] {
            drop(make(&s, &[n, "both"]));
        }
        assert_eq!(s.tidy(), Some(1));
        assert!(there(&s, "land_a_first.skm") && !there(&s, "land_a_second.skm"));
        assert!(["third", "fourth", "both"].iter().all(|n| there(&s, &format!("land_a_{n}.skm"))));
        drop(used);
        assert_eq!(s.tidy(), Some(1));
        assert!(!there(&s, "land_a_first.skm") && there(&s, "land_a_both.skm"));
        assert_eq!((s.lists().unwrap().stay.len(), s.tidy()), (LAST, Some(0)));
        fs::remove_dir_all(&s.dir).unwrap();
    }
    #[test]
    fn who_goes_back_to_a_state_finds_it() {
        let s = states("back", "a");
        for n in ["one", "two", "one", "two", "one", "three"] {
            drop(make(&s, &[n]));
            s.tidy();
        }
        assert!(!there(&s, "land_a_two.skm") && there(&s, "land_a_one.skm") && there(&s, "land_a_three.skm"));
        fs::remove_dir_all(&s.dir).unwrap();
    }
    #[test]
    fn the_next_program_goes_on_where_one_ended_while_removing() {
        let s = states("ended", "a");
        for n in ["one", "two", "three"] {
            drop(make(&s, &[&format!("{n}_a"), &format!("{n}_b")]));
        }
        let old = s.old().unwrap();
        assert_eq!((old.len(), s.remove(&old[..1])), (2, Some(1)));
        assert_eq!(s.lists().unwrap().dead.len(), 1);
        assert_eq!(s.tidy(), Some(1));
        assert!(old.iter().all(|p| !p.exists()) && s.lists().unwrap().dead.is_empty());
        fs::remove_dir_all(&s.dir).unwrap();
    }
    #[test]
    fn only_pieces_of_this_land_go() {
        let (mut s, other) = (states("own", "a"), states("own", "a_b"));
        drop(make(&other, &["road"]));
        drop(make(&s, &["road"]));
        for f in
            ["land_a_left.skm", "land_a_left.key", "land_a_new.skm", "land_a_c_road.skm", "chair.skm", "land_a_x.nav"]
        {
            fs::write(s.dir.join(f), b"x").unwrap();
        }
        for f in ["land_a_left.skm", "land_a_left.key", "land_a_c_road.skm", "land_a_b_road.skm", "chair.skm"] {
            age(&s, f, 3);
        }
        age(&s, "land_a_road.skm", 3);
        age(&s, "land_a_x.nav", 3);
        s.longer = vec!["land_a_c_".into()];
        assert_eq!(s.tidy(), Some(2));
        assert!(!there(&s, "land_a_left.skm") && !there(&s, "land_a_left.key"));
        for f in ["a_road.skm", "a_new.skm", "a_c_road.skm", "a_b_road.skm", "a_x.nav"] {
            assert!(there(&s, &format!("land_{f}")), "{f}");
        }
        assert!(there(&s, "chair.skm"));
        fs::remove_dir_all(&s.dir).unwrap();
    }
    #[test]
    fn nothing_goes_while_somebody_writes() {
        let s = states("writes", "a");
        for n in ["one", "two", "three"] {
            drop(make(&s, &[n]));
        }
        let gate = s.enter().unwrap();
        let waits = std::thread::spawn({
            let s = s.clone();
            move || s.tidy()
        });
        std::thread::sleep(Duration::from_millis(200));
        assert!(!waits.is_finished() && there(&s, "land_a_one.skm"));
        drop(gate);
        assert_eq!(waits.join().unwrap(), Some(1));
        assert!(!there(&s, "land_a_one.skm"));
        fs::remove_dir_all(&s.dir).unwrap();
    }
}
