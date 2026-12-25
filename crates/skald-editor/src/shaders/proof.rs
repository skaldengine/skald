//! Shader übersetzen, während jemand schreibt: nebenher auf einem Thread, sobald er kurz innehält. Was taugt, geht an die
//! Engine, bei Fehlern zeichnet sie weiter mit dem letzten guten Stand.
use crate::{
    Editor,
    editor::{Ask, Live},
};
use skald_edit::Project;
use skald_render::{ShaderFile, Shelf};
use std::{
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// So lange darf niemand tippen
const REST: Duration = Duration::from_millis(400);

#[derive(Default)]
pub struct Proof {
    /// Der Text ist neuer als die letzte Prüfung
    fresh: Option<Instant>,
    job: Option<JoinHandle<Shelf>>,
    done: Option<Arc<Shelf>>,
    /// Neue Materialien warten auf das Ergebnis
    waiting: bool,
    /// Steigt, wenn die Engine andere Shader benutzt
    pub turn: u64,
    /// Ohne Engine: nur gelesen, zu diesem Stand des Textes
    read: Option<(u64, Arc<Shelf>)>,
}
impl Proof {
    pub fn touch(&mut self) {
        self.fresh = Some(Instant::now());
    }
    /// Wird gerade geprüft oder gleich?
    pub fn busy(&self) -> bool {
        self.fresh.is_some() || self.job.is_some()
    }
    /// Dasselbe für neue Materialien: Sie kommen dann mit den Shadern
    pub fn holds(&mut self) -> bool {
        self.waiting |= self.busy();
        self.busy()
    }
    /// Alle Shader des Spiels, wie sie zuletzt geprüft wurden
    pub fn shelf(&mut self, p: &Project, live: Option<&Live>) -> Arc<Shelf> {
        if let Some(r) = live.and_then(|l| l.r.as_ref()) {
            return self.done.clone().unwrap_or_else(|| r.res.own.shelf.clone());
        }
        let now = p.revision();
        if let Some((_, s)) = self.read.as_ref().filter(|r| r.0 == now) {
            return s.clone();
        }
        let s = Arc::new(Shelf::load(&files(p)));
        self.read = Some((now, s.clone()));
        s
    }
}
/// Dateien des Spiels, solange die Engine sie noch nicht nennt. Pakete fehlen
fn files(p: &Project) -> Vec<ShaderFile> {
    let open = p.files().filter_map(|f| f.strip_prefix("shaders/")).map(String::from);
    let disk = skald_core::files::list(p.game().join("shaders")).into_iter();
    let disk = disk.filter_map(|f| Some(f.file_name()?.to_str()?.to_string()));
    let mut all: Vec<String> = open.chain(disk).filter_map(|f| Some(f.strip_suffix(".slang")?.to_string())).collect();
    all.sort();
    all.dedup();
    let one = |name: String| {
        let label = format!("shaders/{name}.slang");
        ShaderFile {
            path: p.game().join(&label),
            text: p.text(&label).map(Into::into),
            name,
            label,
            on: Default::default(),
        }
    };
    all.into_iter().filter(|n| p.has(&format!("shaders/{n}.slang"))).map(one).collect()
}

impl Editor {
    /// Einmal je Bild. Rückgabe: Es ist noch etwas zu tun
    pub(crate) fn prove_shaders(&mut self, live: &mut Live) -> bool {
        let p = &mut self.shaders.proof;
        if let Some(j) = p.job.take_if(|j| j.is_finished()) {
            let good = match j.join() {
                Ok(new) => {
                    let good = live.r.as_ref().is_none_or(|r| new.newly(&r.res.own.shelf).is_ok());
                    p.done = Some(Arc::new(new));
                    good
                }
                Err(_) => {
                    log::error!("Checking the shaders crashed. Save them and restart the editor");
                    false
                }
            };
            // Kam inzwischen neuer Text, zählt erst dessen Prüfung
            if p.fresh.is_none() {
                let waiting = std::mem::take(&mut p.waiting);
                match () {
                    _ if good => self.ask(Ask::Shaders),
                    _ if waiting => self.ask(Ask::Materials),
                    _ => {}
                }
            }
            return true;
        }
        if p.job.is_none() && p.fresh.is_some_and(|t| t.elapsed() > REST) {
            p.fresh = None;
            let Some(r) = &live.r else { return false };
            let (files, paths) = (live.a.shaders(), r.pipelines.paths().clone());
            let work = move || Shelf::examined(&files, &paths);
            p.job = std::thread::Builder::new().name("shader".into()).stack_size(8 << 20).spawn(work).ok();
        }
        p.busy()
    }
}
