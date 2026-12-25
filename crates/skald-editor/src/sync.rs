//! Text und laufende Welt zusammenhalten: Jede Änderung ist sofort im Bild, ohne dass die Welt neu entsteht.
mod late;
mod outside;
mod playing;

use crate::{
    beside,
    editor::{Ask, Editor, Live},
};
use anyhow::Result;
use skald_core::{
    assets::Assets,
    audio::book::Book,
    scene::SceneDesc,
    world::{Follow, World},
};
use skald_edit::{Changes, Item, ThingId};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap, HashSet},
    rc::Weak,
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};

type Infos = HashMap<String, Arc<skald_asset::MeshInfo>>;

/// Länger wartet keine Änderung auf ihr Bild, auch nicht nach einem teuren Laden
const LONGEST: Duration = Duration::from_secs(1);
/// Kostet Land oder Strecke mehr, wartet die Welt beim Ziehen, bis losgelassen wird. Der Umriss zeigt so lange, was wird
const HEAVY: Duration = Duration::from_millis(50);

#[derive(Default)]
pub struct Sync {
    follow: Option<Follow>,
    /// Stand des Textes, den die Welt zeigt
    seen: u64,
    last: Option<Instant>,
    cost: Duration,
    /// So lange brauchten Land oder Strecke beim letzten Mal
    heavy: Duration,
    /// Der Text der Strecke ist neuer als ihr Modell
    road: bool,
    /// Eine Figur hat eine andere Datei als in der Welt
    cast: bool,
    /// Köpfe neuer Modelle, die gerade geladen werden
    fetch: Option<JoinHandle<Result<Infos>>>,
    /// Änderungen, die auf diese Köpfe warten
    late: Changes,
    /// Sätze Kacheln, deren neuen Text die Karten noch nicht zeigen
    tiles: BTreeSet<String>,
    /// Bilder in 2D, die sich beim Spielen geändert haben: Die bearbeitete Welt zeigt sie noch wie vorher
    drawn: BTreeSet<String>,
    /// Welt des laufenden Spiels, deren Dinge die Karte kennt
    shown: Weak<RefCell<World>>,
    /// Text, den das laufende Spiel zuletzt bekam
    text: Option<Box<SceneDesc>>,
    hidden: HashSet<ThingId>,
    /// Etwas steht nur zum Ansehen anders da als eben noch
    pub posed: bool,
    /// Draußen hat sich etwas geändert, während hier gerade gezogen oder geschrieben wurde
    outside: bool,
    /// Von jemand anderem geändert: so lange leuchtet es noch
    pub foreign: HashMap<ThingId, Instant>,
}

impl Sync {
    pub fn fetches(&self) -> bool {
        self.fetch.is_some()
    }
}
impl Editor {
    /// Eine frisch gebaute Welt übernehmen
    pub fn enter_world(&mut self, w: &World) {
        self.sync.follow = Some(Follow::adopt(w));
        self.sync.seen = self.docs.p.revision();
        self.sync.hidden.clear();
        self.remap(w);
        self.forget_changes();
        self.select.tidy(&self.docs.p);
    }
    /// Diese Welt entstand aus den Dateien auf der Platte. Was davon hier schon anders ist, holt [`Self::sync`] nach
    pub fn catch_up(&mut self) {
        let files: BTreeSet<String> = self.docs.p.unsaved().into_keys().collect();
        if !files.is_empty() {
            self.sync.late.files.extend(files);
            (self.sync.seen, self.sync.last) = (u64::MAX, None);
        }
    }
    /// Gilt noch, was jemand aus [`Live::a`] oder der Welt gelesen und sich gemerkt hat? Der Text allein ist schon neu,
    /// bevor er dort ankommt
    pub(crate) fn stand(&self) -> (u64, u64) {
        (self.docs.stamp(), self.sync.seen)
    }
    /// Einmal je Bild. Rückgabe: Das Bild muss neu gezeichnet werden
    pub fn sync(&mut self, live: &mut Live) -> bool {
        self.sync.foreign.retain(|_, t| t.elapsed() < outside::GLOW);
        self.follow_play(live);
        if self.sync.outside && !self.docs.p.is_open() {
            self.disk_changed();
        }
        self.library.pump(Some(live.a));
        self.know(live.a);
        let mut changed = self.hide(live) | std::mem::take(&mut self.sync.posed) | self.prove_shaders(live);
        if let Some(j) = self.sync.fetch.take_if(|j| j.is_finished()) {
            match j.join().unwrap_or_else(|_| anyhow::bail!("Reading the model crashed")) {
                Ok(m) => live.a.models.extend(m),
                Err(e) => self.problem = Some(format!("{e:#}")),
            }
        }
        let r = self.docs.p.revision();
        self.after_drag(live);
        if r == self.sync.seen || self.sync.fetch.is_some() {
            return changed;
        }
        if self.docs.p.is_open() && self.sync.heavy > HEAVY && self.holds_beside() {
            return true;
        }
        // Eine große Szene braucht länger: Beim Ziehen an einem Regler nicht jedes Bild
        if self.sync.last.is_some_and(|t| t.elapsed() < (self.sync.cost * 2).min(LONGEST)) {
            return true;
        }
        let t = Instant::now();
        self.docs.p.publish(live.a);
        let news = std::mem::take(&mut self.sync.late).then(self.docs.p.take_changes());
        // Vor den Dingen: Eines kann schon den neuen Effekt nennen. An einem Regler zählt jeder Zug
        let burst =
            news.files.iter().any(|f| f.starts_with("effects/")) || self.editing.is_some() && self.effects.held();
        let burst = burst.then(|| live.game.world.borrow_mut().know_effects(live.a)).and_then(Result::err);
        self.sync.tiles.extend(news.files.iter().filter(|f| f.starts_with("tiles/")).cloned());
        let done = if self.play.on() { self.change_play(live, &news) } else { self.follow_text(live) };
        match done {
            Ok(true) => (self.sync.seen, self.problem) = (r, None),
            Ok(false) => {
                self.sync.late = news;
                return true;
            }
            Err(e) => {
                self.sync.seen = r;
                self.problem = Some(format!("{e:#}"));
            }
        }
        if let Some(e) = burst {
            self.problem = Some(format!("{e:#}"));
        }
        if news.files.iter().any(|f| f == "sound.toml" || f.starts_with("sound/") || f.starts_with("music/")) {
            match Book::load(live.a) {
                Ok(b) => live.game.world.borrow_mut().book = Arc::new(b),
                Err(e) => self.problem = Some(format!("{e:#}")),
            }
        }
        if news.files.iter().any(|f| f.starts_with("sprites/")) {
            if let Err(e) = live.game.world.borrow_mut().redraw2(&news.files) {
                self.problem = Some(format!("{e:#}"));
            }
            if self.play.on() {
                self.sync.drawn.extend(news.files.iter().filter(|f| f.starts_with("sprites/")).cloned());
            }
        }
        self.heed_shaders(&news);
        // Ein Material kann den Shader nennen, der gerade erst entsteht
        if news.files.iter().any(|f| f.starts_with("materials")) && !self.shaders.proof.holds() {
            self.ask(Ask::Materials);
        }
        if news.files.iter().any(|f| !f.starts_with("scenes/")) {
            self.library.again();
        }
        self.select.tidy(&self.docs.p);
        (self.sync.last, self.sync.cost) = (Some(Instant::now()), t.elapsed());
        let in_dir = |d: &str| news.files.iter().any(|f| f.starts_with(d));
        self.sync.road |= in_dir("tracks/");
        self.sync.cast |= in_dir("characters/");
        if in_dir("tracks/") || in_dir("lands/") {
            self.sync.heavy = self.sync.cost;
        }
        changed = true;
        changed
    }
    /// Rückgabe `false`: Es fehlt noch ein Modell, gleich noch einmal
    fn follow_text(&mut self, live: &mut Live) -> Result<bool> {
        let s = live.a.scene(&self.docs.scene)?;
        let mut new: BTreeSet<String> = s.models().filter(|m| !live.a.models.contains_key(*m)).cloned().collect();
        let mut thrown: Vec<String> = live.game.world.borrow().effects.models().cloned().collect();
        thrown.retain(|m| !live.a.models.contains_key(m) && live.a.cook.has_mesh(m));
        if !thrown.is_empty() {
            self.ask(Ask::Stock);
        }
        new.extend(thrown);
        if !new.is_empty() {
            self.fetch(live.a, new);
            return Ok(false);
        }
        let Some(f) = &mut self.sync.follow else { return Ok(true) };
        if f.outgrown(&s) {
            self.ask(Ask::Rebuild);
            self.ask(Ask::Stock);
            return Ok(true);
        }
        let mut w = live.game.world.borrow_mut();
        let had = models(&w.scene);
        let tiles = std::mem::take(&mut self.sync.tiles);
        let laid = w.retile(f, &tiles);
        if laid.is_err() {
            // Die Meldung bleibt stehen, bis der Text wieder stimmt
            self.sync.tiles = tiles;
        }
        let r = w.adapt(live.a, f, s);
        self.remap(&w);
        self.sync.hidden.clear();
        if models(&w.scene) != had {
            self.ask(Ask::Stock);
        }
        drop(w);
        self.hide(live);
        laid.and(r).map(|_| true)
    }
    /// Wird gerade an einer Tabelle des Landes oder der Strecke gezogen?
    fn holds_beside(&self) -> bool {
        let i = self.select.primary().and_then(|i| self.docs.p.info(i.thing));
        i.is_some_and(|i| beside::is(&i))
    }
    pub(crate) fn fetch(&mut self, a: &Assets, new: BTreeSet<String>) {
        if self.sync.fetch.is_some() {
            return;
        }
        let mut a = a.clone();
        let work = move || {
            a.ready(&new)?;
            a.load_infos(&new)?;
            Ok(new.iter().filter_map(|n| Some((n.clone(), a.models.get(n)?.clone()))).collect())
        };
        self.sync.fetch = std::thread::Builder::new().name("model".into()).spawn(work).ok();
    }
    /// Im Editor Verstecktes ausblenden und wieder zeigen
    fn hide(&mut self, live: &mut Live) -> bool {
        let want = &self.select.hidden;
        if self.sync.hidden == *want || self.play.on() {
            return false;
        }
        let mut w = live.game.world.borrow_mut();
        for t in want.symmetric_difference(&self.sync.hidden) {
            for id in self.docs.map.ids(Item::from(*t)) {
                let own = self.docs.map.deep.get(&id).copied().unwrap_or(Item::from(*t));
                let show = !want.contains(t) && self.docs.p.value(own, "visible").is_none_or(|v| v != false);
                if let Some(e) = w.get_mut(id) {
                    e.visible = show;
                }
            }
        }
        self.sync.hidden.clone_from(want);
        true
    }
}
/// Modelle, Figuren und Materialien, die der Renderer für diese Szene braucht
fn models(s: &SceneDesc) -> BTreeSet<String> {
    s.models().chain(s.paints()).chain(s.descs().filter_map(|e| e.character.as_ref())).cloned().collect()
}
