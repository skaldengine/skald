//! Vorschaubilder. Modelle, Materialien, Prefabs und Figuren zeichnet das Studio mit der Engine selbst, alles andere
//! entsteht auf einem Thread. Fertige liegen in cache/editor und gelten, bis sich die Quelle ändert.
use super::{flat, scan::Entry};
use crate::asset::{Asset, AssetKind};
use egui::{ColorImage, Context, Id, TextureHandle, TextureOptions};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{Receiver, Sender, channel},
    },
};

/// Kante eines Vorschaubilds
pub const SIZE: u32 = 192;

enum Job {
    /// Suchen oder ausrechnen
    Find(Entry),
    /// Vom Studio gezeichnet, nur noch ablegen
    Keep(Entry, Arc<ColorImage>),
}
/// `None`: Das muss das Studio zeichnen
type Answer = (Entry, Result<Option<Arc<ColorImage>>, String>);
enum State {
    Asked,
    Ready(Arc<ColorImage>, u64),
    Failed,
}
#[derive(Default)]
pub struct Thumbs {
    dir: PathBuf,
    have: HashMap<Asset, State>,
    line: Option<(Sender<Job>, Receiver<Answer>)>,
    /// Für das Studio, das Neueste zuletzt
    wanted: Vec<Entry>,
    /// Im letzten Bild gesehen: Nur das lohnt sich zu zeichnen
    seen: HashSet<Asset>,
    count: u64,
}
impl Thumbs {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, ..Default::default() }
    }
    /// Bild zu einem Eintrag, sobald es da ist
    pub fn get(&mut self, ctx: &Context, e: &Entry) -> Option<TextureHandle> {
        self.seen.insert(e.asset.clone());
        match self.have.get(&e.asset) {
            Some(State::Ready(img, n)) => {
                // Texturen gehören einem Fenster, das Bild dazu allen
                let id = Id::unique(("thumb", n));
                let old = ctx.data(|d| d.get_temp::<TextureHandle>(id));
                Some(old.unwrap_or_else(|| {
                    let t = ctx.load_texture(&e.asset.name, img.clone(), TextureOptions::LINEAR);
                    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
                    t
                }))
            }
            Some(_) => None,
            None => {
                self.have.insert(e.asset.clone(), State::Asked);
                self.send(Job::Find(e.clone()));
                None
            }
        }
    }
    fn send(&mut self, j: Job) {
        let (dir, line) = (&self.dir, &mut self.line);
        let (to, _) = line.get_or_insert_with(|| {
            let ((to, jobs), (out, from)) = (channel::<Job>(), channel());
            let dir = dir.clone();
            let work = move || jobs.iter().try_for_each(|j| work(&dir, j).map_or(Ok(()), |a| out.send(a)));
            if let Err(e) = std::thread::Builder::new().name("thumbs".into()).spawn(work) {
                log::warn!("No previews: {e}");
            }
            (to, from)
        });
        let _ = to.send(j);
    }
    pub(super) fn pump(&mut self) {
        let news: Vec<Answer> = self.line.iter().flat_map(|l| l.1.try_iter()).collect();
        for (e, r) in news {
            match r {
                Ok(Some(img)) => self.ready(e.asset, img),
                Ok(None) => self.wanted.push(e),
                Err(t) => {
                    log::debug!("{}: {t}", e.asset.name);
                    self.have.insert(e.asset, State::Failed);
                }
            }
        }
    }
    fn ready(&mut self, a: Asset, img: Arc<ColorImage>) {
        self.count += 1;
        self.have.insert(a, State::Ready(img, self.count));
    }
    /// Nächster Auftrag für das Studio. Was gerade niemand mehr sieht, wird erst wieder gefragt, wenn es auftaucht
    pub fn next(&mut self) -> Option<Entry> {
        while let Some(e) = self.wanted.pop() {
            if self.seen.contains(&e.asset) {
                return Some(e);
            }
            self.have.remove(&e.asset);
        }
        None
    }
    pub fn waiting(&self) -> usize {
        self.wanted.len()
    }
    /// Fehlt noch ein Bild, nach dem jemand gefragt hat?
    pub fn missing(&self) -> bool {
        self.have.values().any(|s| matches!(s, State::Asked))
    }
    /// Nach jedem Bild
    pub fn forget_seen(&mut self) {
        self.seen.clear();
    }
    /// Das Studio ist fertig. `px`: RGBA, quadratisch
    pub fn finish(&mut self, e: Entry, px: Result<(usize, Vec<u8>), String>) {
        match px {
            Ok((n, px)) => {
                let img = Arc::new(ColorImage::from_rgba_unmultiplied([n, n], &px));
                self.ready(e.asset.clone(), img.clone());
                self.send(Job::Keep(e, img));
            }
            Err(t) => {
                log::warn!("No preview of '{}': {t}", e.asset.name);
                self.have.insert(e.asset, State::Failed);
            }
        }
    }
    /// Geändertes neu zeichnen
    pub(super) fn outdated(
        &mut self,
        old: &BTreeMap<AssetKind, BTreeMap<String, Entry>>,
        new: &BTreeMap<AssetKind, BTreeMap<String, Entry>>,
    ) {
        for e in old.values().flat_map(|m| m.values()) {
            let now = new.get(&e.asset.kind).and_then(|m| m.get(&e.asset.name));
            if now.is_none_or(|n| n.stamp != e.stamp) {
                self.have.remove(&e.asset);
            }
        }
    }
}

fn file(dir: &Path, e: &Entry) -> PathBuf {
    dir.join(format!("{:?}", e.asset.kind).to_lowercase()).join(format!("{}.png", e.asset.name))
}
/// Zweite Zahl: Aussehen der Bilder. Erhöhen, wenn das Studio anders beleuchtet
fn key(e: &Entry) -> String {
    format!("{}-5", e.stamp)
}
fn work(dir: &Path, j: Job) -> Option<Answer> {
    match j {
        Job::Keep(e, img) => {
            if let Err(t) = keep(dir, &e, &img) {
                log::warn!("{t:#}");
            }
            None
        }
        Job::Find(e) => {
            let p = file(dir, &e);
            if std::fs::read_to_string(p.with_extension("key")).is_ok_and(|k| k == key(&e))
                && let Ok(i) = image::open(&p)
            {
                let i = i.to_rgba8();
                let size = [i.width() as usize, i.height() as usize];
                let img = Arc::new(ColorImage::from_rgba_unmultiplied(size, &i));
                return Some((e, Ok(Some(img))));
            }
            let made = match e.asset.kind {
                AssetKind::Texture => flat::texture(&e.file),
                AssetKind::Sky => flat::sky(&e.file),
                AssetKind::Sound => flat::sound(&e.file),
                AssetKind::Prefab if let Some(made) = flat::prefab(&e.file) => made,
                _ => return Some((e, Ok(None))),
            };
            let r = made.map(Arc::new).map_err(|t| format!("{t:#}"));
            if let Ok(img) = &r {
                let _ = keep(dir, &e, img);
            }
            Some((e, r.map(Some)))
        }
    }
}
fn keep(dir: &Path, e: &Entry, i: &ColorImage) -> anyhow::Result<()> {
    let p = file(dir, e);
    std::fs::create_dir_all(p.parent().unwrap_or(dir))?;
    let [w, h] = i.resolution().map(|v| v as u32);
    let px: Vec<u8> = i.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    image::save_buffer(&p, &px, w, h, image::ColorType::Rgba8)?;
    crate::files::write(&p.with_extension("key"), key(e).as_bytes())
}
