//! Wasser im Bild: Wellen, Strömung um Hindernisse, Ringe und zuletzt die Oberfläche selbst.
mod bed;
mod lake;
mod ocean;
mod rings;
mod river;
mod sight;
mod surface;
mod swash;
mod tiles;
mod waves;

use super::{Ctx, WATER_UNSEEN, fog::Fog, glass::Glass};
use crate::{View, WaterSet, gpu_types::FrameGpu};
use anyhow::Result;
use bed::Bed;
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use lake::{Fields, Lake};
use ocean::Ocean;
use skald_gpu::{Cmd, Gpu, Loader, Pipelines};
use std::{sync::Arc, thread::JoinHandle};
use swash::Swash;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct WaterPush {
    f: u64,
    w: u64,
    h0: u64,
    s: u64,
    id: u32,
    count: u32,
    src: u32,
    dst: u32,
    dir: u32,
    patch: f32,
    corner: [f32; 2],
    shift: [f32; 2],
}

pub struct Water {
    waves: waves::Waves,
    rings: rings::Rings,
    river: river::River,
    surface: surface::Surface,
    lake: Option<Lake>,
    swash: swash::Pipes,
    /// Fenster für bewegtes Wasser, sobald eine Szene welches hat
    moving: Option<Swash>,
    sea: ocean::Pipes,
    /// Wellen bis zum Horizont, sobald eine Szene ein Meer hat
    ocean: Option<Ocean>,
    /// Das Wasser der nächsten Szene, schon unterwegs
    coming: Option<(Arc<WaterSet>, JoinHandle<Result<Bed>>)>,
    /// Überholtes: Was diese noch anlegen, geht gleich wieder
    stale: Vec<JoinHandle<Result<Bed>>>,
}
impl Water {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            waves: waves::Waves::new(pl),
            rings: rings::Rings::new(pl),
            river: river::River::new(pl),
            surface: surface::Surface::new(pl),
            lake: None,
            swash: swash::Pipes::new(pl),
            moving: None,
            sea: ocean::Pipes::new(pl),
            ocean: None,
            coming: None,
            stale: vec![],
        }
    }

    /// Netze, Wellenfelder und Karte für die Gewässer der Szene. Nur bei Änderungen gibt es etwas zu tun.
    pub fn prepare(&mut self, gpu: &Arc<Gpu>, v: &View) -> Result<()> {
        let set = &v.water;
        if v.tide.is_some() && self.moving.is_none() {
            self.moving = Some(Swash::new(gpu)?);
        }
        if v.tide.as_ref().is_some_and(|t| t.sea.is_some()) && self.ocean.is_none() {
            self.ocean = Some(Ocean::new(gpu)?);
        }
        for job in self.stale.extract_if(.., |j| j.is_finished()) {
            if let Ok(Ok(bed)) = job.join() {
                bed.free(gpu);
            }
        }
        if self.lake.as_ref().map_or(set.list.is_empty(), |w| Arc::ptr_eq(&w.set, set)) {
            return Ok(());
        }
        let bed = match self.coming.take_if(|c| Arc::ptr_eq(&c.0, set)) {
            Some((_, job)) => job.join().map_err(|_| anyhow::anyhow!("preparing the water crashed"))??,
            None => Bed::new(&mut Loader::new(gpu)?, set)?,
        };
        match &mut self.lake {
            Some(l) => l.refill(gpu, bed),
            None => self.lake = Some(Lake::new(bed, Fields::new(gpu)?)),
        }
        Ok(())
    }
    /// Dieses Wasser gilt bald: schon einmal neben dem Spiel auf die Karte bringen.
    pub fn expect(&mut self, gpu: &Arc<Gpu>, set: &Arc<WaterSet>) {
        let known = |s: &Arc<WaterSet>| Arc::ptr_eq(s, set);
        if self.lake.as_ref().is_some_and(|l| known(&l.set)) || self.coming.as_ref().is_some_and(|c| known(&c.0)) {
            return;
        }
        let (gpu, for_it) = (gpu.clone(), set.clone());
        let work = move || {
            let mut l = Loader::new(&gpu)?;
            l.calm = true;
            Bed::new(&mut l, &for_it)
        };
        let old = self.coming.replace((set.clone(), std::thread::spawn(work)));
        self.stale.extend(old.map(|o| o.1));
    }
    pub fn shift(&mut self, by: Vec2) {
        self.lake.iter_mut().for_each(|l| l.shift(by));
        self.moving.iter_mut().for_each(|s| s.shift(by));
    }
    /// Die Gewässer der Szene, falls sie welche hat
    fn wet(&self) -> Option<&Lake> {
        self.lake.as_ref().filter(|w| !w.counts.is_empty())
    }
    /// Den großen Schritt braucht nur, wer Wasser hat
    pub fn rare(&self) -> impl Iterator<Item = skald_gpu::Pipe> + use<> {
        std::iter::once(self.surface.shade)
    }
    pub fn is_wet(&self) -> bool {
        self.wet().is_some()
    }

    /// Karte der Strömung, liegt wie die des Wasserstands. `u32::MAX`: kein Wasser
    pub fn flow(&self) -> u32 {
        self.wet().map_or(u32::MAX, |w| w.flow.tex)
    }

    /// Das Fenster für bewegtes Wasser vor die Kamera schieben. Vor den Rahmendaten, die schon davon wissen
    pub fn follow(&mut self, cmd: &Cmd, v: &View, cur: usize) -> Result<()> {
        let Some(s) = &mut self.moving else { return Ok(()) };
        s.tide = 0;
        match (&v.tide, self.lake.as_ref().filter(|l| !l.counts.is_empty())) {
            (Some(t), Some(l)) => {
                let ocean = match (&mut self.ocean, &t.sea) {
                    (Some(o), Some(sea)) => o.follow(cmd, v, sea, cur)?,
                    _ => 0,
                };
                s.follow(cmd, v, &l.bed, t, ocean, cur)
            }
            _ => Ok(()),
        }
    }
    /// Das Fenster, falls sich in diesem Bild Wasser bewegt
    fn swash(&self) -> Option<&Swash> {
        self.moving.as_ref().filter(|s| s.tide != 0)
    }
    /// Spiegel, Schaum und Nässe rechnen. Läuft vor der Geometrie, ihre Materialien fragen danach
    pub fn tend(&mut self, cmd: &mut Cmd, x: &Ctx) {
        if let (Some(s), Some(l)) = (self.moving.as_mut().filter(|s| s.tide != 0), &self.lake) {
            let sea = x.v.tide.as_ref().and_then(|t| t.sea.as_ref());
            if let Some(o) = self.ocean.as_ref().filter(|_| sea.is_some()) {
                cmd.scope("open sea", |cmd| self.sea.record(cmd, x, o, &l.work, &self.waves));
            }
            cmd.scope("moving water", |cmd| self.swash.record(cmd, x, s, &l.bed));
        }
    }

    pub fn fill(&self, d: &mut FrameGpu, cmd: &Cmd, v: &View, cur: usize) {
        (d.water_map, d.damp_map) = (u32::MAX, u32::MAX);
        if let Some(w) = self.wet() {
            d.water_map = w.map.tex;
            d.water_area = [w.set.corner.x, w.set.corner.y, 1.0 / (w.set.step * w.set.n as f32), 0.45];
        }
        if let Some(w) = &self.lake {
            (d.falls, d.falls_n) = (w.falls.addr, w.falls_n);
            if let (Some(s), Some(t)) = (self.swash(), &v.tide) {
                d.water_map = s.map.tex;
                (d.damp_map, d.damp_area) = s.damp(cur);
                if w.falls_n > 0 {
                    d.falls = cmd.data(&s.falls(&w.bed, t));
                }
            }
        }
    }

    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, glass: &Glass) {
        let (Some(lake), Some(wt)) = (&mut self.lake, &x.t.water) else { return };
        let moving = self.moving.as_ref().filter(|s| s.tide != 0);
        let base = WaterPush { f: x.f, w: lake.list.addr, h0: lake.h0.addr, ..Zeroable::zeroed() };
        let cam = x.v.cam.pos;
        // Die Kamera im Wasser oder knapp darüber sieht es immer, bewegtes Wasser prüft seine Kacheln selbst
        let near = || lake.set.at(cam.x, cam.z).is_some_and(|l| cam.y < l.y + 0.5);
        let seen = !x.saves(WATER_UNSEEN) || moving.is_some() || near() || lake.sight.iter().any(|s| s.seen(x.eye));
        if seen {
            cmd.scope("waves", |cmd| self.waves.record(cmd, x, lake, &base));
        }
        cmd.scope("river", |cmd| {
            let win = lake.follow(x.v);
            self.river.record(cmd, x, lake, &win, moving);
            self.rings.record(cmd, x, lake, &win, &base);
        });
        cmd.scope("water", |cmd| match seen {
            true => self.surface.record(cmd, x, lake, wt, fog, glass, moving, &base),
            false => self.surface.clear(cmd, wt),
        });
    }

    /// Tropfen und Schwaden, wo Wasser aufschlägt. Läuft mitten im Zeichnen der Partikel.
    pub fn draw_spray(&self, cmd: &Cmd, x: &Ctx, pane: u32) {
        if let Some(l) = self.wet() {
            self.river.draw_spray(cmd, x, l, pane);
        }
    }
}
