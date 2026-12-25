//! Hochskalieren auf Ausgabegröße, mit den Bildern davor als Gedächtnis. Glättet zugleich die Kanten.
//! Mehrere Verfahren hinter einer Schnittstelle: Sie bekommen dieselben Bilder und schreiben `full.taa`.
mod dll;
mod dlss;
mod dlss_api;
mod fsr;
mod fsr_set;
mod list;
mod own;
mod xess;
mod xess_api;

pub use dll::Libraries;
pub use fsr_set::FsrSet;
pub use list::Method;

use super::{Ctx, Targets};
use skald_gpu::{Cmd, Gpu, Pipelines};
use std::sync::Arc;

/// Ein Verfahren. Eingaben: Farbe, Tiefe, Bewegung und Maske in Renderauflösung, siehe docs/en/upscaling.md
pub trait Upscaler {
    /// Hat es alles, was es für diese Bilder braucht? Fehler: Es wird nie gehen
    fn ready(&mut self, t: &Targets) -> anyhow::Result<bool>;
    /// `fresh`: Es gibt kein Bild davor, dem es glauben darf
    fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fresh: bool) -> anyhow::Result<()>;
}

pub struct Upscale {
    own: Box<dyn Upscaler + Send + Sync>,
    fsr: fsr::Fsr,
    xess: Option<xess::Xess>,
    dlss: Option<dlss::Dlss>,
    /// Damit lief das letzte Bild. Ein anderes Verfahren versteht dessen Verlauf nicht
    pub last: Method,
    /// Das nächste Bild beginnt den Verlauf neu
    anew: bool,
    /// Warum ein Verfahren aufgegeben hat
    lost: [Option<String>; 4],
    /// Seit dem letzten Bild hat eines aufgegeben
    pub news: bool,
}
impl Upscale {
    pub fn new(pl: &mut Pipelines, gpu: &Arc<Gpu>) -> Self {
        let (own, fsr) = (Box::new(own::Own::new(pl)), fsr::Fsr::new(pl));
        let (xess, dlss) = (xess::Xess::new(gpu), dlss::Dlss::new(gpu));
        Self { own, fsr, xess, dlss, last: Method::Skald, anew: false, lost: Default::default(), news: false }
    }
    pub fn smooth_with(&mut self, own: impl Upscaler + Send + Sync + 'static) {
        self.own = Box::new(own);
    }
    pub fn forget(&mut self) {
        self.anew = true;
    }
    /// Läuft es hier, und mit welcher Version oder warum nicht
    fn status(&self, m: Method) -> (bool, String) {
        if let Some(why) = &self.lost[m as usize] {
            return (false, why.clone());
        }
        let lib = |l: Result<(&str, &Option<String>), &String>, on: bool| match l {
            Err(why) | Ok((_, Some(why))) => (false, why.clone()),
            Ok((v, None)) if on => (true, v.into()),
            Ok(_) => (false, "It could not be started, see the log.".into()),
        };
        match m {
            Method::Skald => return (true, "Built in, the fastest one.".into()),
            Method::Fsr => return (true, "Built in, runs on every graphics card.".into()),
            _ => {}
        }
        let Some(k) = dll::kept() else { return (false, "It was not looked for.".into()) };
        match m {
            Method::Xess => lib(k.xess.as_ref().map(|l| (&l.version[..], &l.refused)), self.xess.is_some()),
            _ => lib(k.dlss.as_ref().map(|l| (&l.version[..], &l.refused)), self.dlss.is_some()),
        }
    }
    fn get(&mut self, m: Method) -> Option<&mut dyn Upscaler> {
        match m {
            Method::Skald => Some(&mut *self.own),
            Method::Fsr => Some(&mut self.fsr),
            Method::Xess => self.xess.as_mut().map(|x| x as &mut dyn Upscaler),
            Method::Dlss => self.dlss.as_mut().map(|x| x as &mut dyn Upscaler),
        }
    }
    /// Das gewünschte Verfahren, oder solange es fehlt das eigene
    fn choose(&mut self, want: Method, t: &Targets) -> Method {
        if self.lost[want as usize].is_some() {
            return Method::Skald;
        }
        match self.get(want).map(|u| u.ready(t)) {
            Some(Ok(true)) => want,
            Some(Err(e)) => self.lose(want, e),
            _ => Method::Skald,
        }
    }
    fn lose(&mut self, m: Method, e: anyhow::Error) -> Method {
        log::warn!("{} is switched off, Skald's own upscaler takes over: {e:#}", m.name());
        self.lost[m as usize] = Some(format!("{e:#}"));
        self.news = true;
        Method::Skald
    }
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, want: Method) {
        let mut m = self.choose(want, x.t);
        let anew = std::mem::take(&mut self.anew);
        cmd.scope("upscale", |cmd| {
            loop {
                let fresh = x.reset == 1 || anew || m != self.last;
                let done = self.get(m).map(|u| u.record(cmd, x, fresh));
                self.last = m;
                match done {
                    Some(Err(e)) if m != Method::Skald => m = self.lose(m, e),
                    _ => break,
                }
            }
        });
    }
}
