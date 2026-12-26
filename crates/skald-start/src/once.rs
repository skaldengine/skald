use crate::{Kind, art, models, sounds, textures};
use anyhow::Result;
use rayon::prelude::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError, Weak,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};

type Write<'a> = Box<dyn Fn(&Path) -> Result<()> + Send + Sync + 'a>;

struct Item<'a> {
    key: String,
    folder: &'static str,
    write: Write<'a>,
}

pub struct Once {
    dir: PathBuf,
    made: Mutex<BTreeSet<String>>,
}

impl Default for Once {
    fn default() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!("skald-once-{}-{}", std::process::id(), NEXT.fetch_add(1, Relaxed));
        let dir = std::env::temp_dir().join(name);
        fs::remove_dir_all(&dir).ok();
        Self { dir, made: Default::default() }
    }
}
impl Drop for Once {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}
impl Once {
    pub fn shared() -> Arc<Self> {
        static LAST: Mutex<Weak<Once>> = Mutex::new(Weak::new());
        let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
        last.upgrade().unwrap_or_else(|| {
            let new = Arc::new(Self::default());
            *last = Arc::downgrade(&new);
            new
        })
    }
    pub fn assets(&self, dir: &Path, kind: &Kind) -> Result<()> {
        let items = items(kind);
        let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
        let new: Vec<_> = items.iter().filter(|i| !made.contains(&i.key)).collect();
        new.par_iter().try_for_each(|i| (i.write)(&self.dir.join(&i.key)))?;
        made.extend(new.iter().map(|i| i.key.clone()));
        drop(made);
        items.iter().try_for_each(|i| copy(&self.dir.join(&i.key), &dir.join(i.folder)))
    }
}

fn item<'a>(folder: &'static str, name: &str, write: Write<'a>) -> Item<'a> {
    Item { key: format!("{folder}/{name}"), folder, write }
}
fn items(kind: &Kind) -> Vec<Item<'_>> {
    let mut all = vec![];
    all.extend(kind.textures.iter().map(|n| item("textures", n, Box::new(move |d: &Path| textures::write(d, &[n])))));
    all.extend(kind.models.iter().map(|n| item("models", n, Box::new(move |d: &Path| models::write(d, &[n])))));
    all.extend(kind.sounds.iter().map(|n| item("sounds", n, Box::new(move |d: &Path| sounds::write(d, &[n])))));
    all.extend(kind.stock.iter().map(|(n, like)| {
        let one = BTreeMap::from([(n.clone(), like.clone())]);
        item("sounds", &format!("{n} like {like}"), Box::new(move |d: &Path| sounds::stock(d, &one)))
    }));
    all.extend(kind.art.iter().map(|n| Item {
        key: format!("art/{n}"),
        folder: "",
        write: Box::new(move |d: &Path| art::write(d, &[n])),
    }));
    all
}
fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for f in fs::read_dir(from)? {
        let f = f?;
        let to = to.join(f.file_name());
        if f.file_type()?.is_dir() {
            copy(&f.path(), &to)?;
        } else {
            fs::copy(f.path(), to)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let all = skald_files::walk(dir).into_iter();
        all.map(|f| (f.strip_prefix(dir).unwrap().into(), fs::read(&f).unwrap())).collect()
    }
    #[test]
    fn what_is_made_once_is_the_same_as_what_is_made_anew() {
        let kind: Kind = toml::from_str(
            "title = \"t\"\nabout = \"a\"\nmodels = [\"cube\", \"coin\"]\ntextures = [\"paint\"]\nsounds = [\"click\"]\n\
             stock = { swing = \"swing\" }\nart = [\"meadow\"]",
        )
        .unwrap();
        let (top, once) = (Once::default(), Once::default());
        let [anew, first, second] = ["anew", "first", "second"].map(|n| top.dir.join(n));
        crate::assets(&anew, &kind).unwrap();
        once.assets(&first, &kind).unwrap();
        fs::write(first.join("models/cube.skraw"), "changed by a test").unwrap();
        once.assets(&second, &kind).unwrap();
        let (a, b) = (files(&anew), files(&second));
        assert!(a.len() > 6 && a.keys().eq(b.keys()), "{:?} {:?}", a.keys(), b.keys());
        assert!(a == b, "a file has another content");
    }
    #[test]
    fn a_folder_lives_as_long_as_somebody_uses_it() {
        let once = Once::default();
        let kind: Kind = toml::from_str("title = \"t\"\nabout = \"a\"\nmodels = [\"cube\"]").unwrap();
        once.assets(&once.dir.join("game"), &kind).unwrap();
        let dir = once.dir.clone();
        assert!(dir.is_dir());
        drop(once);
        assert!(!dir.exists());
    }
}
