use super::{Drive, Held, Which};
use skald_work::{SystemTime, UNIX_EPOCH};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Error, ErrorKind, Result},
    path::{Component, Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub bytes: Vec<u8>,
    pub when: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change<'a> {
    Put(&'a str, &'a Kept),
    Gone(&'a str),
}
#[derive(Clone)]
pub struct Shelf(Arc<Inner>);
struct Inner {
    files: Mutex<BTreeMap<String, Kept>>,
    held: Mutex<BTreeSet<String>>,
    told: Box<dyn Fn(Change) + Send + Sync>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
fn now() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}
fn key(p: &Path) -> Result<String> {
    let mut parts = vec![];
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::Normal(n) if n.to_str().is_some_and(|n| !n.contains([':', '\\'])) => {
                parts.push(n.to_string_lossy());
            }
            _ => {
                let why = "is no name for a file that is kept here: use folders without '..', ':' and '\\'";
                return Err(Error::new(ErrorKind::InvalidInput, format!("{} {why}", p.display())));
            }
        }
    }
    Ok(parts.join("/"))
}
fn missing(name: &str) -> Error {
    Error::new(ErrorKind::NotFound, format!("{name} is missing"))
}

impl Shelf {
    pub fn new(files: impl IntoIterator<Item = (String, Kept)>, told: impl Fn(Change) + Send + Sync + 'static) -> Self {
        let files = Mutex::new(files.into_iter().collect());
        Self(Arc::new(Inner { files, held: Default::default(), told: Box::new(told) }))
    }
    pub fn all(&self) -> Vec<(String, Kept)> {
        lock(&self.0.files).iter().map(|(n, k)| (n.clone(), k.clone())).collect()
    }
    fn put(&self, name: String, bytes: Vec<u8>) {
        let mut files = lock(&self.0.files);
        let kept = Kept { bytes, when: now().as_secs() };
        (self.0.told)(Change::Put(&name, &kept));
        files.insert(name, kept);
    }
    fn get(&self, name: &str) -> Result<Vec<u8>> {
        lock(&self.0.files).get(name).map(|k| k.bytes.clone()).ok_or_else(|| missing(name))
    }
}
impl Drive for Shelf {
    fn read(&self, p: &Path) -> Result<Vec<u8>> {
        self.get(&key(p)?)
    }
    fn write(&self, p: &Path, b: &[u8]) -> Result<()> {
        self.put(key(p)?, b.to_vec());
        Ok(())
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        let (from, to) = (key(from)?, key(to)?);
        let mut files = lock(&self.0.files);
        let kept = files.get(&from).cloned().ok_or_else(|| missing(&from))?;
        if from != to {
            (self.0.told)(Change::Put(&to, &kept));
            (self.0.told)(Change::Gone(&from));
            files.remove(&from);
            files.insert(to, kept);
        }
        Ok(())
    }
    fn remove(&self, p: &Path) -> Result<()> {
        let name = key(p)?;
        let mut files = lock(&self.0.files);
        files.remove(&name).ok_or_else(|| missing(&name))?;
        (self.0.told)(Change::Gone(&name));
        Ok(())
    }
    fn list(&self, dir: &Path) -> Vec<PathBuf> {
        let Ok(name) = key(dir) else { return vec![] };
        let before = if name.is_empty() { name } else { name + "/" };
        let files = lock(&self.0.files);
        let below = files.range(before.clone()..).map_while(|(n, _)| n.strip_prefix(&before));
        below.filter(|n| !n.contains('/')).map(|n| dir.join(n)).collect()
    }
    fn hold(&self, p: &Path, which: Which) -> Result<Box<dyn Held>> {
        let name = key(p)?;
        let there = lock(&self.0.files).contains_key(&name);
        match which {
            Which::Old if !there => return Err(missing(&name)),
            Which::New if there => {
                return Err(Error::new(ErrorKind::AlreadyExists, format!("{name} is there already")));
            }
            _ => {}
        }
        if !lock(&self.0.held).insert(name.clone()) {
            return Err(Error::new(ErrorKind::WouldBlock, format!("{name} is in use")));
        }
        Ok(Box::new(Taken { shelf: self.clone(), name }))
    }
    fn has_folders(&self) -> bool {
        false
    }
}

struct Taken {
    shelf: Shelf,
    name: String,
}
impl Held for Taken {
    fn read(&mut self) -> Result<Vec<u8>> {
        match self.shelf.get(&self.name) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(vec![]),
            r => r,
        }
    }
    fn write(&mut self, b: &[u8]) -> Result<()> {
        self.shelf.put(self.name.clone(), b.to_vec());
        Ok(())
    }
    fn sync(&mut self) -> Result<()> {
        Ok(())
    }
    fn age(&self) -> Option<Duration> {
        let when = lock(&self.shelf.0.files).get(&self.name)?.when;
        now().checked_sub(Duration::from_secs(when))
    }
}
impl Drop for Taken {
    fn drop(&mut self) {
        lock(&self.shelf.0.held).remove(&self.name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Heard = Arc<Mutex<BTreeMap<String, Kept>>>;
    fn shelf() -> (Shelf, Heard) {
        let heard = Heard::default();
        let there = heard.clone();
        let shelf = Shelf::new([], move |c| match c {
            Change::Put(n, k) => drop(lock(&there).insert(n.into(), k.clone())),
            Change::Gone(n) => drop(lock(&there).remove(n)),
        });
        (shelf, heard)
    }
    #[test]
    fn whoever_listens_has_the_same_files() {
        let (s, heard) = shelf();
        let dir = Path::new("mill").join("saves");
        s.write(&dir.join("a.save"), b"1").unwrap();
        s.write(&dir.join("a.tmp"), b"2").unwrap();
        s.write(&dir.join("deeper").join("b.save"), b"3").unwrap();
        s.rename(&dir.join("a.save"), &dir.join("a.bak")).unwrap();
        s.rename(&dir.join("a.tmp"), &dir.join("a.save")).unwrap();
        s.write(Path::new("mill2"), b"4").unwrap();
        s.remove(Path::new("mill2")).unwrap();
        assert_eq!(s.list(&dir), [dir.join("a.bak"), dir.join("a.save")]);
        assert_eq!(
            (s.read(&dir.join("a.save")).unwrap(), s.read(&dir.join("a.bak")).unwrap()),
            (vec![b'2'], vec![b'1'])
        );
        assert_eq!(s.all().iter().map(|f| f.0.as_str()).collect::<Vec<_>>()[2], "mill/saves/deeper/b.save");
        assert_eq!(s.all(), lock(&heard).clone().into_iter().collect::<Vec<_>>());
        assert_eq!(s.remove(Path::new("mill2")).unwrap_err().kind(), ErrorKind::NotFound);
        assert_eq!(s.rename(Path::new("x"), Path::new("y")).unwrap_err().kind(), ErrorKind::NotFound);
    }
    #[test]
    fn names_go_everywhere() {
        let (s, _) = shelf();
        for bad in ["../a", "/a", "a:b", "c:/a"] {
            assert_eq!(s.write(Path::new(bad), b"").unwrap_err().kind(), ErrorKind::InvalidInput, "{bad}");
        }
        assert!(s.all().is_empty() && s.list(Path::new("/")).is_empty());
    }
    #[test]
    fn a_held_file_belongs_to_one() {
        let (s, _) = shelf();
        let p = Path::new("mill/player.key");
        assert_eq!(s.hold(p, Which::Old).err().unwrap().kind(), ErrorKind::NotFound);
        let mut one = s.hold(p, Which::Any).unwrap();
        assert!(one.read().unwrap().is_empty() && one.age().is_none());
        assert_eq!(s.hold(p, Which::Any).err().unwrap().kind(), ErrorKind::WouldBlock);
        one.write(b"key").unwrap();
        assert!(one.age().unwrap() < Duration::from_secs(60));
        drop(one);
        assert_eq!(s.hold(p, Which::New).err().unwrap().kind(), ErrorKind::AlreadyExists);
        assert_eq!(s.hold(p, Which::Old).unwrap().read().unwrap(), b"key");
        let old = Shelf::new(s.all().into_iter().map(|(n, k)| (n, Kept { when: k.when - 90_000, ..k })), |_| {});
        assert!(old.hold(p, Which::Old).unwrap().age().unwrap() > Duration::from_secs(86_400));
    }
}
