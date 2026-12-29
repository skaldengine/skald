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

const LAST: usize = 3;
const AGE: Duration = Duration::from_secs(2 * 24 * 3600);
const PORTION: usize = 1000;
const LIST: &str = ".parts";

pub struct Used {
    _list: File,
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
        fs::create_dir_all(&self.dir)?;
        open(&self.dir.join(format!("{}.gate", self.first)))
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
        let f = open(&self.dir.join(format!("{}.{:016x}{LIST}", self.first, h.finish()))).ok()?;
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
    fn lists(&self) -> Vec<(PathBuf, bool)> {
        let all = files::list(&self.dir).into_iter();
        let one = |p: PathBuf| {
            let n = p.file_name()?.to_str()?;
            let own = n.strip_prefix(&self.first).and_then(|r| r.strip_prefix('.')).is_some_and(is_list);
            (own || n.ends_with(LIST)).then_some((p, own))
        };
        all.filter_map(one).collect()
    }
    fn old(&self) -> Option<Vec<PathBuf>> {
        let gate = self.gate().ok()?;
        gate.lock().ok()?;
        let (mut own, other): (Vec<_>, Vec<_>) = self.lists().into_iter().partition(|l| l.1);
        let time = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
        own.sort_by_key(|l| std::cmp::Reverse(time(&l.0)));
        let gone = |p: &Path| open(p).is_ok_and(|f| f.try_lock().is_ok());
        let dead: Vec<PathBuf> = own.iter().skip(LAST).filter(|l| gone(&l.0)).map(|l| l.0.clone()).collect();
        let stay: Vec<PathBuf> = own.into_iter().chain(other).map(|l| l.0).filter(|p| !dead.contains(p)).collect();
        let (stay, dead_names) = (names(&stay)?, names(&dead)?);
        let mut pieces = vec![];
        for f in fs::read_dir(&self.dir).ok()?.flatten() {
            let p = f.path();
            let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            if !is_piece(&p) || stay.contains(name) {
                continue;
            }
            let age = || f.metadata().ok()?.modified().ok()?.elapsed().ok();
            if dead_names.contains(name) || self.mine(name) && age().is_some_and(|a| a > AGE) {
                pieces.push(p);
            }
        }
        dead.iter().for_each(|p| drop(fs::remove_file(p)));
        Some(pieces)
    }
    pub fn tidy(&self) -> usize {
        let Some(old) = self.old() else { return 0 };
        let (mut seen, mut used, mut n) = (vec![], HashSet::new(), 0);
        for some in old.chunks(PORTION) {
            let Ok(gate) = self.gate() else { return n };
            if gate.lock().is_err() {
                return n;
            }
            let now: Vec<PathBuf> = self.lists().into_iter().map(|l| l.0).collect();
            if now != seen {
                let Some(all) = names(&now) else { return n };
                (seen, used) = (now, all);
            }
            let free = |p: &&PathBuf| !p.file_stem().and_then(|s| s.to_str()).is_some_and(|s| used.contains(s));
            n += some.iter().filter(free).filter(|p| fs::remove_file(p).is_ok()).count();
        }
        n
    }
    pub fn tidy_aside(self) {
        let work = move || {
            let n = self.tidy();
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
        drop(make(&s, &["second", "both"]));
        for n in ["third", "fourth", "fifth"] {
            drop(make(&s, &[n, "both"]));
        }
        assert_eq!(s.tidy(), 1);
        assert!(there(&s, "land_a_first.skm") && !there(&s, "land_a_second.skm"));
        assert!(["third", "fourth", "fifth", "both"].iter().all(|n| there(&s, &format!("land_a_{n}.skm"))));
        drop(used);
        assert_eq!(s.tidy(), 1);
        assert!(!there(&s, "land_a_first.skm") && there(&s, "land_a_both.skm"));
        assert_eq!((s.lists().len(), s.tidy()), (LAST, 0));
        fs::remove_dir_all(&s.dir).unwrap();
    }
    #[test]
    fn who_goes_back_to_a_state_finds_it() {
        let s = states("back", "a");
        for n in ["one", "two", "one", "two", "three", "one", "four"] {
            drop(make(&s, &[n]));
            s.tidy();
        }
        assert!(!there(&s, "land_a_two.skm") && there(&s, "land_a_one.skm") && there(&s, "land_a_three.skm"));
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
        assert_eq!(s.tidy(), 2);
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
        for n in ["one", "two", "three", "four"] {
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
        assert_eq!(waits.join().unwrap(), 1);
        assert!(!there(&s, "land_a_one.skm"));
        fs::remove_dir_all(&s.dir).unwrap();
    }
}
