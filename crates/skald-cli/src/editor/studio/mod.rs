//! Das Studio: eine zweite, winzige Engine für Vorschaubilder. Sie zeichnet neben dem Editor, immer nur ein paar
//! Bilder auf einmal, und entsteht erst, wenn jemand etwas sehen will.
mod stage;

use crate::engine::{Engine, Eye};
use anyhow::Result;
use skald_core::files::Workspace;
use skald_core::{assets::Assets, scene::SceneDesc, script::Game, world::World};
use skald_editor::{
    Editor,
    asset::{Asset, AssetKind},
    egui::ColorImage,
    library::{Entry, SIZE},
    preview::{Still, Want},
};
use skald_gpu::{Gpu, Image};
use stage::{FOV, SCENE, Size};
use std::{
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// Bilder, bis Licht und Kanten ruhig sind
const SETTLE: u32 = 26;

type Built = Result<(Assets, World, Size)>;
type Boot = Result<crate::engine::Loaded>;

/// Was gerade gezeigt wird und für wen
struct Now {
    want: Want,
    /// Fürs Bild der Bibliothek, sonst live
    entry: Option<Entry>,
    size: Size,
    left: u32,
}
#[derive(Default)]
enum Room {
    #[default]
    Closed,
    Opening(JoinHandle<Boot>),
    Open(Box<Engine>),
    /// Es ging nicht, die Meldung steht in der Konsole
    Broken,
}
#[derive(Default)]
pub struct Studio {
    room: Room,
    /// Die nächste Bühne entsteht auf einem Thread
    build: Option<(Want, Option<Entry>, JoinHandle<Built>)>,
    now: Option<Now>,
    /// Stand des Textes, den das Studio zeigt
    seen: u64,
    /// Zuletzt gefragt: Dann bleibt das Studio noch eine Weile offen
    asked: Option<Instant>,
    /// Geliehene Materialien. Ein Netz, das noch im Speicher liegt, braucht seine auch später
    lent: stage::Lent,
}

impl Studio {
    /// Bild für [`skald_editor::paint::PREVIEW`]
    pub fn picture(&self) -> Option<&Image> {
        if let Room::Open(e) = &self.room { e.r.picture() } else { None }
    }
    /// Einmal je Runde. `a`: Dateien des Spiels samt Ungespeichertem. Rückgabe: Es ist noch etwas zu tun
    pub fn step(&mut self, gpu: &Arc<Gpu>, root: &Workspace, a: &Assets, ed: &mut Editor, most: Duration) -> bool {
        let live = ed.preview.want.take();
        let open = live.is_some() || ed.library.thumbs.waiting() > 0 || self.build.is_some();
        if open {
            self.asked = Some(Instant::now());
        }
        match &mut self.room {
            Room::Closed if open => {
                let (gpu, root, a) = (gpu.clone(), root.clone(), a.clone());
                let work = move || {
                    stage::models(&a.cook.made)?;
                    let want = Want { asset: ball(), pose: None, yaw: 0.0, pitch: 0.0, zoom: 1.0, size: SIZE * 2 };
                    Engine::studio(&gpu, &root, dress(&a, &want, &Size::default()), SCENE)
                };
                self.room = match std::thread::Builder::new().name("studio".into()).stack_size(8 << 20).spawn(work) {
                    Ok(j) => Room::Opening(j),
                    Err(_) => Room::Broken,
                };
                return true;
            }
            Room::Opening(j) if j.is_finished() => {
                let Room::Opening(j) = std::mem::take(&mut self.room) else { unreachable!() };
                let r = j.join().unwrap_or_else(|_| anyhow::bail!("Opening the studio crashed"));
                self.room = match r.and_then(|l| Engine::still(gpu.clone(), l, [SIZE * 2; 2])) {
                    Ok(mut e) => {
                        e.gently();
                        e.r.quality.scale = 1.0;
                        Room::Open(Box::new(e))
                    }
                    Err(e) => {
                        log::error!("No previews: {e:#}");
                        Room::Broken
                    }
                };
                return true;
            }
            Room::Opening(_) => return true,
            // Eine Minute lang wollte niemand etwas sehen: Speicher zurückgeben
            Room::Open(_) if self.asked.is_none_or(|t| t.elapsed().as_secs() > 60) => {
                gpu.wait_idle();
                (self.room, self.now, ed.preview.shown) = (Room::Closed, None, None);
                return false;
            }
            Room::Open(_) => {}
            Room::Closed | Room::Broken => return false,
        }
        if let Err(e) = self.work(a, ed, live, most) {
            log::warn!("Preview: {e:#}");
            self.fail(ed, &e);
        }
        self.build.is_some() || self.now.as_ref().is_some_and(|n| n.left > 0) || ed.library.thumbs.waiting() > 0
    }
    fn fail(&mut self, ed: &mut Editor, e: &anyhow::Error) {
        if let Some(n) = self.now.take().and_then(|n| n.entry) {
            ed.library.thumbs.finish(n, Err(format!("{e:#}")));
        }
    }
    fn work(&mut self, a: &Assets, ed: &mut Editor, live: Option<Want>, most: Duration) -> Result<()> {
        self.receive(ed)?;
        let revision = ed.docs.p.revision();
        // Steht das gewünschte Bild schon fertig da, ist das Studio frei
        let have = |w: &Want| ed.preview.still.as_ref().is_some_and(|s| s.want == *w && s.revision == revision);
        let live = live.filter(|w| !have(w));
        // Wer live etwas sehen will, geht vor. Dasselbe Ding von der anderen Seite braucht keine neue Bühne
        if let Some(w) = &live {
            let same = self.now.as_ref().is_some_and(|n| n.entry.is_none() && n.want.asset == w.asset);
            let paint = w.asset.kind == AssetKind::Material;
            if same && (self.seen == revision || paint || w.pose.is_some()) {
                if self.seen != revision {
                    self.seen = revision;
                    if paint { self.repaint(a)? } else { self.reanimate(a)? }
                }
                let n = self.now.as_mut().unwrap();
                if n.want != *w {
                    let moved = n.want.pose != w.pose;
                    (n.want, n.left) = (w.clone(), SETTLE);
                    if moved {
                        self.strike();
                    }
                }
            } else if self.build.is_none() {
                self.seen = revision;
                self.begin(a, w.clone(), None);
            }
        } else if self.build.is_none()
            && self.now.as_ref().is_none_or(|n| n.left == 0)
            && let Some(e) = ed.library.thumbs.next()
        {
            (self.now, ed.preview.shown) = (None, None);
            // Figuren blicken nach −z, man will ihr Gesicht sehen
            let yaw = if e.asset.kind == AssetKind::Character { 148.0 } else { -32.0 };
            let want = Want { asset: e.asset.clone(), pose: None, yaw, pitch: 18.0, zoom: 1.0, size: SIZE * 2 };
            self.begin(a, want, Some(e));
        }
        self.draw(ed, most)
    }
    /// Nur die Materialien sind andere
    fn repaint(&mut self, a: &Assets) -> Result<()> {
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return Ok(()) };
        let models = std::mem::take(&mut e.a.models);
        e.a = dress(a, &n.want, &n.size);
        e.a.models = models;
        stage::lend(&mut e.a, &self.lent)?;
        n.left = SETTLE;
        let m = e.a.materials()?;
        e.use_materials(&m)
    }
    /// Nur die Animationen sind andere
    fn reanimate(&mut self, a: &Assets) -> Result<()> {
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return Ok(()) };
        let models = std::mem::take(&mut e.a.models);
        e.a = dress(a, &n.want, &n.size);
        e.a.models = models;
        stage::lend(&mut e.a, &self.lent)?;
        n.left = SETTLE;
        let r = e.game.world.borrow_mut().renew_anims(&e.a);
        self.strike();
        // Halb getippt ist kein Fehler, es gilt der letzte Stand
        r.inspect_err(|e| log::debug!("{e:#}")).or(Ok(()))
    }
    /// Die Figur in die gewünschte Haltung stellen
    fn strike(&mut self) {
        let (Room::Open(e), Some(n)) = (&mut self.room, &self.now) else { return };
        let mut w = e.game.world.borrow_mut();
        let Some(id) = w.entities.iter().find(|e| e.char.is_some()).map(|e| e.id) else { return };
        let pose = n.want.pose.as_ref().map(|p| (p.clip.as_str(), p.t));
        if let Err(e) = w.mime(id, pose) {
            log::debug!("{e:#}");
        }
        w.breathe(0.0);
    }
    /// Bühne bauen: erst messen, dann ausleuchten
    fn begin(&mut self, a: &Assets, want: Want, entry: Option<Entry>) {
        let (a, w, lent) = (a.clone(), want.clone(), self.lent.clone());
        let work = move || {
            let mut size = Size::default();
            let mut a = dress(&a, &w, &size);
            let need = SceneDesc::load(&a, SCENE)?.models().cloned().collect();
            a.ready(&need)?;
            a.load_infos(&need)?;
            stage::lend(&mut a, &lent)?;
            for _ in 0..2 {
                let new = Size::of(&Game::world(&a, SCENE)?, &a.models);
                if new == size {
                    break;
                }
                size = new;
                let models = std::mem::take(&mut a.models);
                a = dress(&a, &w, &size);
                a.models = models;
                stage::lend(&mut a, &lent)?;
            }
            let world = Game::world(&a, SCENE)?;
            Ok((a, world, size))
        };
        let job = std::thread::Builder::new().name("stage".into()).stack_size(8 << 20).spawn(work);
        self.build = job.ok().map(|j| (want, entry, j));
    }
    fn receive(&mut self, ed: &mut Editor) -> Result<()> {
        let Some((want, entry, j)) = self.build.take_if(|b| b.2.is_finished()) else { return Ok(()) };
        let Room::Open(e) = &mut self.room else { return Ok(()) };
        let name = want.asset.name.clone();
        self.now = Some(Now { want, entry, size: Size::default(), left: SETTLE });
        let (a, world, size) = j.join().unwrap_or_else(|_| anyhow::bail!("{name} crashed"))?;
        self.now.as_mut().unwrap().size = size;
        // Unterwegs kann ein Material dazugekommen sein
        e.a = a;
        let m = e.a.materials()?;
        e.r.res.set_materials(&m)?;
        e.stock.set_materials(&m);
        e.replace(Game::still(&e.a, world)?)?;
        self.strike();
        if let Room::Open(e) = &mut self.room {
            e.game.world.borrow_mut().pose_and_cut();
        }
        ed.preview.shown = None;
        Ok(())
    }
    /// Einige Bilder, höchstens so lange
    fn draw(&mut self, ed: &mut Editor, most: Duration) -> Result<()> {
        let (Room::Open(e), Some(n)) = (&mut self.room, &mut self.now) else { return Ok(()) };
        let t = Instant::now();
        while n.left > 0 && t.elapsed() < most {
            if !e.arrive(Duration::from_millis(3))? {
                return Ok(());
            }
            e.size = [n.want.size; 2];
            let (pos, target) = n.size.eye(&n.want);
            let eye = Eye { pos: Some(pos), target: Some(target), fov: Some(FOV), debug: 0 };
            e.draw(None, &eye)?;
            e.game.world.borrow_mut().breathe(0.0);
            n.left -= 1;
            if n.entry.is_none() {
                ed.preview.shown = Some(n.want.asset.clone());
                if n.left == 0 {
                    let i = e.capture()?;
                    let image = ColorImage::from_rgba_unmultiplied([i.w as usize, i.h as usize], &i.px);
                    let (want, image) = (n.want.clone(), Arc::new(image));
                    ed.preview.still = Some(Still { want, revision: self.seen, image });
                }
                // Live reicht ein Bild je Runde
                return Ok(());
            }
        }
        if n.left == 0
            && let Some(entry) = n.entry.take()
        {
            let img = e.capture()?.half(2);
            ed.library.thumbs.finish(entry, Ok((img.w as usize, img.px)));
            self.now = None;
        }
        Ok(())
    }
}
fn ball() -> Asset {
    Asset { kind: AssetKind::Material, name: "editor_studio_ball".into() }
}
/// Eigene Dateien darüber legen, ohne die des Editors zu berühren
fn dress(a: &Assets, w: &Want, s: &Size) -> Assets {
    let mut own = a.clone();
    let mut all = a.unsaved.all();
    all.extend(stage::texts(w, s));
    own.unsaved = Default::default();
    own.unsaved.replace(all);
    own.height = None;
    own
}
