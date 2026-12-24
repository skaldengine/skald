//! Das Studio: eine zweite, winzige Engine für Vorschaubilder. Sie zeichnet neben dem Editor, immer nur ein paar
//! Bilder auf einmal, und entsteht erst, wenn jemand etwas sehen will.
mod air;
mod renew;
mod shapes;
mod stage;

use crate::engine::{Engine, Eye};
use anyhow::Result;
use renew::{ball, dress, wish};
use skald_core::files::Workspace;
use skald_core::{assets::Assets, scene::SceneDesc, script::Game, world::World};
use skald_editor::{
    Editor,
    asset::{Asset, AssetKind},
    egui::ColorImage,
    library::{Entry, SIZE},
    preview::{Still, Trial, View, Want},
};
use skald_gpu::{Gpu, Image};
use stage::{FOV, SCENE, Size};
use std::{
    collections::BTreeSet,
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
    /// Zeit eines Effekts
    pace: air::Pace,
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
    /// Das ließ sich bei diesem Stand des Textes nicht bauen
    broken: Option<(Asset, Option<Arc<Trial>>, u64)>,
    /// Stand der Shader des Spiels: den das Studio benutzt, und den der Editor zuletzt geprüft hat
    shades: [u64; 2],
    /// Geliehene Materialien. Ein Netz, das noch im Speicher liegt, braucht seine auch später
    lent: stage::Lent,
    /// Auf der Karte liegt noch, was auf der Platte schon anders ist
    old: bool,
}

impl Studio {
    /// Bild für [`skald_editor::paint::PREVIEW`]
    pub fn picture(&self) -> Option<&Image> {
        if let Room::Open(e) = &self.room { e.r.picture() } else { None }
    }
    /// Einmal je Runde. `a`: Dateien des Spiels samt Ungespeichertem. Rückgabe: Es ist noch etwas zu tun
    pub fn step(&mut self, gpu: &Arc<Gpu>, root: &Workspace, a: &Assets, ed: &mut Editor, most: Duration) -> bool {
        self.leave(gpu, ed);
        let live = ed.preview.want.take();
        self.shades[1] = ed.shaders.proof.turn;
        let open = live.is_some() || ed.library.thumbs.waiting() > 0 || self.build.is_some();
        if open {
            self.asked = Some(Instant::now());
        }
        match &mut self.room {
            Room::Closed if open => {
                self.shades[0] = self.shades[1];
                let (gpu, root, a) = (gpu.clone(), root.clone(), a.clone());
                let work = move || {
                    shapes::models(&a.cook.made)?;
                    let want = wish(ball(), 0.0, 0.0);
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
    /// Läuft ein Effekt oder eine Bewegung in der Vorschau? Das endet nie von selbst, und Kacheln warten so lange
    pub fn plays(&self) -> bool {
        self.build.is_none() && self.now.as_ref().is_some_and(|n| n.entry.is_none() && n.want.runs())
    }
    /// Zeigt die Bühne auch die neue Fassung dieses Effekts?
    fn fits(&self, a: &Assets, w: &Want) -> bool {
        let Room::Open(e) = &self.room else { return true };
        air::wanted(a, w).is_none_or(|d| air::fits(&e.a, &e.game.world.borrow(), &d))
    }
    fn fail(&mut self, ed: &mut Editor, e: &anyhow::Error) {
        match self.now.take() {
            Some(Now { entry: Some(n), .. }) => ed.library.thumbs.finish(n, Err(format!("{e:#}"))),
            Some(n) => self.broken = Some((n.want.asset, n.want.trial, self.seen)),
            None => {}
        }
    }
    fn work(&mut self, a: &Assets, ed: &mut Editor, live: Option<Want>, most: Duration) -> Result<()> {
        self.receive(ed)?;
        let revision = ed.docs.p.revision() ^ (self.shades[1] << 40);
        // Steht das gewünschte Bild schon fertig da, ist das Studio frei
        if live.is_none()
            && let Some(n) = self.now.as_mut().filter(|n| n.entry.is_none() && n.want.runs())
        {
            n.left = 0;
        }
        let have = |w: &Want| ed.preview.still.as_ref().is_some_and(|s| s.want == *w && s.revision == revision);
        let live = live.filter(|w| !have(w));
        // Wer live etwas sehen will, geht vor. Dasselbe Ding von der anderen Seite braucht keine neue Bühne
        if let Some(w) = &live {
            let room = |w: &Want| {
                let (two, own) = (w.beside.as_ref().map(|b| b.1), w.trial.as_ref().map(|t| t.scene.clone()));
                (w.asset.clone(), two, own)
            };
            let same = self.now.as_ref().is_some_and(|n| n.entry.is_none() && room(&n.want) == room(w));
            let (paint, burst) = (w.asset.kind == AssetKind::Material, w.asset.kind == AssetKind::Effect);
            let lives =
                self.seen == revision || paint || burst && self.fits(a, w) || w.pose.is_some() && self.wears(a, w);
            if same && lives {
                self.renew(a, w, revision)?;
                let n = self.now.as_mut().unwrap();
                if n.want != *w || w.runs() && n.left == 0 {
                    let old = std::mem::replace(&mut n.want, w.clone());
                    n.left = SETTLE;
                    if (&old.pose, &old.beside) != (&w.pose, &w.beside) {
                        self.strike();
                    }
                    if old.run.only != w.run.only {
                        self.relight(a)?;
                    }
                    if old.run.nr != w.run.nr {
                        self.again();
                    }
                }
            } else if self.build.is_none()
                && self.broken.as_ref().is_none_or(|b| (&b.0, &b.1, b.2) != (&w.asset, &w.trial, revision))
            {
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
            let pitch = if e.asset.kind == AssetKind::Effect { 10.0 } else { 18.0 };
            self.begin(a, wish(e.asset.clone(), yaw, pitch), Some(e));
        }
        self.draw(ed, most)
    }
    /// Bühne bauen: erst messen, dann ausleuchten
    fn begin(&mut self, a: &Assets, want: Want, entry: Option<Entry>) {
        let (a, w, lent) = (a.clone(), want.clone(), self.lent.clone());
        let work = move || {
            let mut size = Size::default();
            let mut a = dress(&a, &w, &size);
            let mut need: BTreeSet<String> = SceneDesc::load(&a, SCENE)?.models().cloned().collect();
            let thrown = air::wanted(&a, &w).into_iter().flat_map(|d| d.emitter.clone()).map(|e| e.model);
            need.extend(thrown.filter(|m| !m.is_empty()));
            a.ready(&need)?;
            // Was das Spiel davon weiß, kann von einer älteren Fassung sein
            a.models.retain(|n, _| !need.contains(n));
            a.load_infos(&need)?;
            stage::lend(&mut a, &lent)?;
            for _ in 0..2 {
                let world = Game::world(&a, SCENE)?;
                let new = match w.asset.kind {
                    AssetKind::Effect => air::size(world.effects.get(&w.asset.name)?),
                    _ => Size::of(&world, &a.models),
                };
                if new == size {
                    break;
                }
                size = new;
                let models = std::mem::take(&mut a.models);
                a = dress(&a, &w, &size);
                a.models = models;
                stage::lend(&mut a, &lent)?;
            }
            let mut world = Game::world(&a, SCENE)?;
            air::alone(&mut world, &w)?;
            Ok((a, world, size))
        };
        let job = std::thread::Builder::new().name("stage".into()).stack_size(8 << 20).spawn(work);
        self.build = job.ok().map(|j| (want, entry, j));
    }
    fn receive(&mut self, ed: &mut Editor) -> Result<()> {
        let Some((want, entry, j)) = self.build.take_if(|b| b.2.is_finished()) else { return Ok(()) };
        let Room::Open(e) = &mut self.room else { return Ok(()) };
        let name = want.asset.name.clone();
        // Eine angefangene Kachel, der die Live-Vorschau dazwischenkommt, ginge sonst verloren
        if let Some(left) = self.now.take().and_then(|n| n.entry) {
            ed.library.thumbs.again(left);
        }
        self.now = Some(Now { want, entry, size: Size::default(), left: SETTLE, pace: Default::default() });
        let (a, world, size) = j.join().unwrap_or_else(|_| anyhow::bail!("{name} crashed"))?;
        let n = self.now.as_mut().unwrap();
        (n.size, n.pace) = (size, air::Pace::of(&world, &n.want));
        e.a = a;
        self.reshade();
        let Room::Open(e) = &mut self.room else { return Ok(()) };
        // Unterwegs kann ein Material dazugekommen sein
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
            let fixed = n.entry.is_some().then_some(SETTLE);
            n.pace.pass(&mut e.game.world.borrow_mut(), &n.want, fixed);
            // Wo Zeit vergeht, ist kein Bild das letzte
            n.left -= (fixed.is_some() || !n.want.runs()) as u32;
            if n.entry.is_none() {
                ed.preview.shown = Some(n.want.asset.clone());
                ed.preview.view = Some(View { pos, target, fov: FOV });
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
