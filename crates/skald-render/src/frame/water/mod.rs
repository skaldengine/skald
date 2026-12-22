//! Wasser im Bild: Wellen, Strömung um Hindernisse, Ringe und zuletzt die Oberfläche selbst.
mod lake;
mod rings;
mod river;
mod surface;
mod waves;

use super::{Ctx, fog::Fog};
use crate::{WaterSet, gpu_types::FrameGpu};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use lake::Lake;
use skald_gpu::{Cmd, Gpu, Pipelines};
use std::sync::Arc;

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
}
impl Water {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            waves: waves::Waves::new(pl),
            rings: rings::Rings::new(pl),
            river: river::River::new(pl),
            surface: surface::Surface::new(pl),
            lake: None,
        }
    }

    /// Netze, Wellenfelder und Karte für die Gewässer der Szene. Nur bei Änderungen gibt es etwas zu tun.
    pub fn prepare(&mut self, gpu: &Gpu, set: &Arc<WaterSet>) -> Result<()> {
        if self.lake.as_ref().map_or(set.list.is_empty(), |w| Arc::ptr_eq(&w.set, set)) {
            return Ok(());
        }
        let fields = self.lake.take().map(|w| w.free(gpu));
        self.lake = Some(Lake::new(gpu, set, fields)?);
        Ok(())
    }
    /// Die Gewässer der Szene, falls sie welche hat
    fn wet(&self) -> Option<&Lake> {
        self.lake.as_ref().filter(|w| !w.counts.is_empty())
    }
    pub fn is_wet(&self) -> bool {
        self.wet().is_some()
    }

    pub fn fill(&self, d: &mut FrameGpu) {
        d.water_map = u32::MAX;
        if let Some(w) = self.wet() {
            d.water_map = w.map.tex;
            d.water_area = [w.set.corner.x, w.set.corner.y, 1.0 / (w.set.step * w.set.n as f32), 0.45];
        }
        if let Some(w) = &self.lake {
            (d.falls, d.falls_n) = (w.falls.addr, w.falls_n);
        }
    }

    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fog: &Fog) {
        let (Some(lake), Some(wt)) = (&mut self.lake, &x.t.water) else { return };
        let base = WaterPush { f: x.f, w: lake.list.addr, h0: lake.h0.addr, ..Zeroable::zeroed() };
        cmd.scope("waves", |cmd| self.waves.record(cmd, x, lake, &base));
        cmd.scope("river", |cmd| {
            let win = lake.follow(x.v);
            self.river.record(cmd, x, lake, &win);
            self.rings.record(cmd, x, lake, &win, &base);
        });
        cmd.scope("water", |cmd| self.surface.record(cmd, x, lake, wt, fog, &base));
    }

    /// Tropfen und Schwaden, wo Wasser aufschlägt. Läuft mitten im Zeichnen der Partikel.
    pub fn draw_spray(&self, cmd: &Cmd, x: &Ctx) {
        if let Some(l) = self.wet() {
            self.river.draw_spray(cmd, x, l);
        }
    }
}
