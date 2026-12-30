use super::Cooker;
use crate::files;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use skald_asset::{MESH_VERSION, MeshInfo, Model};
use skald_scene::cars::TRACK;
use skald_work::{SystemTime, UNIX_EPOCH};
use std::{
    collections::{HashMap, HashSet},
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError, RwLock, Weak,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

const FORM: u32 = 1;
const FILE: &str = "heads.index";
const YOUNG: Duration = Duration::from_secs(2);
const DEEP: usize = 16;

pub(super) type Slot = Arc<RwLock<Weak<Start>>>;
type Stamp = (u64, u64);

#[derive(Clone, Serialize, Deserialize)]
struct Known {
    stamp: Stamp,
    info: MeshInfo,
    #[serde(skip)]
    seen: bool,
}
#[derive(Serialize, Deserialize)]
struct Index<T> {
    form: u32,
    mesh: u32,
    models: T,
}

pub struct Start {
    file: PathBuf,
    cooked: PathBuf,
    raw: Option<HashSet<String>>,
    heads: Mutex<HashMap<String, Known>>,
    fresh: AtomicBool,
    opened: AtomicUsize,
}

fn stamp(p: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(p).ok()?;
    let made = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some((m.len(), made.as_nanos().try_into().ok()?))
}
fn is_settled(s: &Stamp) -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    now.checked_sub(Duration::from_nanos(s.1)).is_some_and(|old| old > YOUNG)
}
fn read(file: &Path) -> Option<HashMap<String, Known>> {
    let text = zstd::decode_all(&std::fs::read(file).ok()?[..]).ok()?;
    let i: Index<HashMap<String, Known>> = serde_json::from_slice(&text).ok()?;
    Some(i.models).filter(|_| i.form == FORM && i.mesh == MESH_VERSION)
}
fn packed(models: &HashMap<String, Known>) -> Result<Vec<u8>> {
    let mut z = zstd::Encoder::new(vec![], 1)?;
    z.include_checksum(true)?;
    serde_json::to_writer(&mut z, &Index { form: FORM, mesh: MESH_VERSION, models })?;
    Ok(z.finish()?)
}
fn is_plain(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    !name.starts_with(TRACK) && name.split('/').all(|part| !part.is_empty() && part.bytes().all(plain))
}
fn raw_below(dir: &Path, above: &str, deep: usize, out: &mut HashSet<String>) -> Option<()> {
    let all = match std::fs::read_dir(dir) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Some(()),
        all => all.ok()?,
    };
    for e in all {
        let e = e.ok()?;
        let name = format!("{above}{}", e.file_name().to_string_lossy().to_lowercase());
        let kind = e.file_type().ok()?;
        if kind.is_dir() || kind.is_symlink() && e.path().is_dir() {
            raw_below(&e.path(), &format!("{name}/"), deep.checked_sub(1)?, out)?;
        } else if let Some(name) = name.strip_suffix(".skraw") {
            out.insert(name.into());
        }
    }
    Some(())
}

impl Start {
    fn new(c: &Cooker) -> Self {
        let dirs = [&c.game, &c.art, &c.basic, &c.made].into_iter().map(PathBuf::as_path).chain(c.packs.dirs());
        let mut raw = HashSet::new();
        let all = dirs.map(|d| d.join("models")).try_for_each(|d| raw_below(&d, "", DEEP, &mut raw));
        let file = c.own.join(FILE);
        Self {
            heads: Mutex::new(read(&file).unwrap_or_default()),
            file,
            cooked: c.cooked.clone(),
            raw: all.map(|()| raw),
            fresh: Default::default(),
            opened: Default::default(),
        }
    }
    pub(super) fn has_no_raw(&self, name: &str) -> bool {
        is_plain(name) && self.raw.as_ref().is_some_and(|all| !all.contains(&name.to_lowercase()))
    }
    pub fn opened(&self) -> usize {
        self.opened.load(Ordering::Relaxed)
    }
    fn name(&self, out: &Path) -> Option<String> {
        Some(out.strip_prefix(&self.cooked).ok()?.to_str()?.replace('\\', "/"))
    }
    pub(super) fn info(&self, out: &Path) -> Result<MeshInfo> {
        let place = self.name(out).zip(stamp(out));
        if let Some((name, now)) = &place {
            let mut all = self.heads.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(k) = all.get_mut(name).filter(|k| k.stamp == *now) {
                k.seen = true;
                return Ok(k.info.clone());
            }
        }
        let info = Model::info(out)?;
        self.opened.fetch_add(1, Ordering::Relaxed);
        if let Some((name, stamp)) = place.filter(|p| is_settled(&p.1)) {
            let known = Known { stamp, info: info.clone(), seen: true };
            self.heads.lock().unwrap_or_else(PoisonError::into_inner).insert(name, known);
            self.fresh.store(true, Ordering::Relaxed);
        }
        Ok(info)
    }
    fn keep(&mut self) -> Result<()> {
        let all = self.heads.get_mut().unwrap_or_else(PoisonError::into_inner);
        all.retain(|name, k| k.seen || self.cooked.join(name).is_file());
        std::fs::create_dir_all(self.file.parent().unwrap_or(&self.cooked))?;
        let tmp = files::beside(&self.file);
        let done = std::fs::write(&tmp, packed(all)?).and_then(|()| std::fs::rename(&tmp, &self.file));
        Ok(done.inspect_err(|_| drop(std::fs::remove_file(&tmp)))?)
    }
}
impl Drop for Start {
    fn drop(&mut self) {
        if *self.fresh.get_mut()
            && let Err(e) = self.keep()
        {
            log::debug!("{} was not written: {e:#}", self.file.display());
        }
    }
}

impl Cooker {
    pub fn start(&self) -> Option<Arc<Start>> {
        let start = (!files::finished() && !crate::FLAT).then(|| Arc::new(Start::new(self)))?;
        *self.start.write().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(&start);
        Some(start)
    }
    pub(super) fn head(&self, out: &Path) -> Result<MeshInfo> {
        self.starting().map_or_else(|| Model::info(out), |s| s.info(out))
    }
    pub(super) fn starting(&self) -> Option<Arc<Start>> {
        self.start.read().unwrap_or_else(PoisonError::into_inner).upgrade()
    }
}
