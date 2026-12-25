//! Vorschaubilder. Modelle, Materialien, Prefabs und Figuren zeichnet das Studio mit der Engine selbst, alles andere
//! entsteht auf einem Thread. Fertige liegen in cache/editor und gelten, bis sich die Quelle ändert.
use super::{
    flat,
    looks::{self, Look},
    scan::Entry,
    sprites,
};
use crate::asset::{Asset, AssetKind};
use anyhow::Context as _;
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
    /// Nur wissen, wie es aussieht. Was noch kein Bild hat, bleibt unbekannt
    Look(Entry),
}
enum Answer {
    /// `None`: Das muss das Studio zeichnen
    Image(Entry, Result<Option<Arc<ColorImage>>, String>),
    Look(Asset, Look),
}
enum State {
    /// Nach dieser Fassung ist gefragt
    Asked(u64),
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
    /// Aussehen in Zahlen, `None`: gefragt
    looks: HashMap<Asset, Option<Look>>,
    /// Zählt neue davon
    pub known: u64,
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
                self.have.insert(e.asset.clone(), State::Asked(e.stamp));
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
            let work = move || {
                let send = |a| {
                    let heard = out.send(a).is_ok();
                    crate::wake::draw();
                    heard
                };
                // Hört niemand mehr zu, ist Schluss
                let _ = jobs.iter().all(|j| work(&dir, j).is_none_or(send));
            };
            if let Err(e) = std::thread::Builder::new().name("thumbs".into()).spawn(work) {
                log::warn!("No previews: {e}");
            }
            (to, from)
        });
        let _ = to.send(j);
    }
    /// Wartet noch jemand genau darauf? Änderte sich die Quelle inzwischen, zeigt das Bild, was es nicht mehr gibt
    fn wants(&self, e: &Entry) -> bool {
        matches!(self.have.get(&e.asset), Some(State::Asked(s)) if *s == e.stamp)
    }
    pub(super) fn pump(&mut self) {
        let news: Vec<Answer> = self.line.iter().flat_map(|l| l.1.try_iter()).collect();
        for a in news {
            match a {
                Answer::Look(a, l) if matches!(self.looks.get(&a), Some(None)) => self.learn(a, l),
                Answer::Look(..) => {}
                Answer::Image(e, _) if !self.wants(&e) => {}
                Answer::Image(e, Ok(Some(img))) => self.ready(e.asset, img),
                Answer::Image(e, Ok(None)) => self.wanted.push(e),
                Answer::Image(e, Err(t)) => {
                    log::debug!("{}: {t}", e.asset.name);
                    self.have.insert(e.asset, State::Failed);
                }
            }
        }
    }
    fn learn(&mut self, a: Asset, l: Look) {
        self.looks.insert(a, Some(l));
        self.known += 1;
    }
    /// Wie sehr sich zwei gleichen, 0 = gleich. `None`: Eines davon hat noch kein Bild
    pub fn distance(&mut self, a: &Entry, b: &Entry) -> Option<f32> {
        for e in [a, b] {
            if !self.looks.contains_key(&e.asset) {
                self.looks.insert(e.asset.clone(), None);
                self.send(Job::Look(e.clone()));
            }
        }
        let look = |e: &Entry| self.looks.get(&e.asset)?.as_ref();
        Some(looks::distance(look(a)?, look(b)?))
    }
    fn ready(&mut self, a: Asset, img: Arc<ColorImage>) {
        self.count += 1;
        self.learn(a.clone(), looks::of(&img));
        self.have.insert(a, State::Ready(img, self.count));
    }
    /// Nächster Auftrag für das Studio. Was gerade niemand mehr sieht, wird erst wieder gefragt, wenn es auftaucht
    pub fn next(&mut self) -> Option<Entry> {
        while let Some(e) = self.wanted.pop() {
            if !self.wants(&e) {
                continue;
            }
            if self.seen.contains(&e.asset) {
                return Some(e);
            }
            self.have.remove(&e.asset);
        }
        None
    }
    /// Das Studio musste diesen Auftrag liegen lassen, er kommt als Nächstes wieder dran
    pub fn again(&mut self, e: Entry) {
        self.wanted.push(e);
    }
    pub fn waiting(&self) -> usize {
        self.wanted.len()
    }
    /// Fehlt noch ein Bild, nach dem jemand gefragt hat?
    pub fn missing(&self) -> bool {
        self.have.values().any(|s| matches!(s, State::Asked(_)))
    }
    /// Nach jedem Bild
    pub fn forget_seen(&mut self) {
        self.seen.clear();
    }
    /// Das Studio ist fertig. `px`: RGBA, quadratisch
    pub fn finish(&mut self, e: Entry, px: Result<(usize, Vec<u8>), String>) {
        if !self.wants(&e) {
            return;
        }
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
                self.looks.remove(&e.asset);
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
        Job::Look(e) => old(dir, &e).map(|i| Answer::Look(e.asset, looks::of(&i))),
        Job::Find(e) => {
            if let Some(i) = old(dir, &e) {
                return Some(Answer::Image(e, Ok(Some(Arc::new(i)))));
            }
            let made = match e.asset.kind {
                AssetKind::Texture => flat::texture(&e.file),
                AssetKind::Sky => flat::sky(&e.file),
                AssetKind::Sound => flat::sound(&e.file),
                AssetKind::Sprite => sprite(&e),
                AssetKind::Prefab if let Some(made) = flat::prefab(&e.file) => made,
                _ => return Some(Answer::Image(e, Ok(None))),
            };
            let r = made.map(Arc::new).map_err(|t| format!("{t:#}"));
            if let Ok(img) = &r {
                let _ = keep(dir, &e, img);
            }
            Some(Answer::Image(e, r.map(Some)))
        }
    }
}
/// Der Ordner des Spiels liegt so weit oben, wie der Name Ordner hat, und über `sprites/`
fn sprite(e: &Entry) -> anyhow::Result<ColorImage> {
    let up = e.asset.name.matches('/').count() + 2;
    let game = e.file.ancestors().nth(up).context("this file is not in sprites/")?;
    sprites::picture(game, &e.asset.name)
}
/// Früher gezeichnet und noch gültig
fn old(dir: &Path, e: &Entry) -> Option<ColorImage> {
    let p = file(dir, e);
    std::fs::read_to_string(p.with_extension("key")).ok().filter(|k| *k == key(e))?;
    let i = image::open(&p).ok()?.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i))
}
fn keep(dir: &Path, e: &Entry, i: &ColorImage) -> anyhow::Result<()> {
    let p = file(dir, e);
    std::fs::create_dir_all(p.parent().unwrap_or(dir))?;
    let [w, h] = i.resolution().map(|v| v as u32);
    let px: Vec<u8> = i.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    image::save_buffer(&p, &px, w, h, image::ColorType::Rgba8)?;
    crate::files::write(&p.with_extension("key"), key(e).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_picture_of_what_is_gone_is_not_shown() {
        let asset = Asset { kind: AssetKind::Material, name: "gold".into() };
        let entry = |stamp| Entry { asset: asset.clone(), file: PathBuf::new(), bytes: 0, stamp, own: true };
        let all = |stamp| BTreeMap::from([(asset.kind, BTreeMap::from([(asset.name.clone(), entry(stamp))]))]);
        let mut t = Thumbs::default();
        t.have.insert(asset.clone(), State::Asked(1));
        t.seen.insert(asset.clone());
        // Während das Studio daran zeichnet, ändert jemand das Material
        t.outdated(&all(1), &all(2));
        t.finish(entry(1), Ok((1, vec![255; 4])));
        assert!(t.have.is_empty(), "the next look asks for the new one");
        t.have.insert(asset.clone(), State::Asked(2));
        t.wanted.extend([entry(2), entry(1)]);
        assert_eq!(t.next().unwrap().stamp, 2);
        assert!(t.next().is_none());
    }
}
