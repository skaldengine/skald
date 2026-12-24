//! Becken und Dünung für das Bild zusammenstellen: Stand, Strömung und wo es brodelt, Zelle für Zelle.
use super::{
    Basin, Pool, Pools,
    grid::{DRY, Grid, WALL},
};
use glam::Vec2;
use skald_render::{Cell, Cells, Edge, Live, Tide};
use skald_work::chunks;
use std::sync::Arc;

/// Mehr Zellen je Kante zeigt kein Bild
const SHOWN: usize = 640;
/// So viele alte Listen warten darauf, dass niemand sie mehr zeichnet
const KEPT: usize = 3;
/// Dünneres Wasser an einer Felswand ist nur Nässe, als Fläche gezeichnet stünde es senkrecht in der Luft
const FILM: f32 = 0.15;

impl Pools {
    /// Alles bewegte Wasser, gesehen von `eye`. `None`, wenn alles stillsteht
    pub fn tide(&self, eye: Vec2) -> Option<Tide> {
        self.any().then(|| Tide {
            list: self.list.iter().map(|p| p.live(eye)).collect(),
            sea: self.sea_view(eye),
            ..Default::default()
        })
    }
}
impl Pool {
    fn live(&self, eye: Vec2) -> Live {
        let trains = self.swell.as_ref().filter(|s| s.gain > 0.0).map_or(vec![], |s| s.now.clone());
        let mut out = Live { lift: self.lift, trains, span: [-1e4, 1e4], sea: self.is_sea(), ..Default::default() };
        if let Some(b) = self.basin.as_ref().filter(|b| b.is_ready()) {
            let g = &b.g;
            out.area = [g.corner.x, g.corner.y, g.nx as f32 * g.cell, g.nz as f32 * g.cell];
            out.open = b.edge() == Edge::Sea;
            out.span = [b.bottom, b.top];
            out.cells = Some(b.cells(eye));
        } else {
            out.span = [self.desc.bottom.unwrap_or(-1e4), self.desc.top.unwrap_or(1e4)];
        }
        out
    }
}
impl Basin {
    /// Zellen rund um die Kamera. Ist alles wie beim letzten Mal, sind es dieselben
    fn cells(&self, eye: Vec2) -> Cells {
        let g = &self.g;
        let mid = (eye - g.corner) / g.cell;
        let from = |m: f32, n: usize| {
            if n <= SHOWN { 0 } else { (m - SHOWN as f32 * 0.5).clamp(0.0, (n - SHOWN) as f32) as usize }
        };
        let (x, z) = (from(mid.x, g.nx), from(mid.y, g.nz));
        let (nx, nz) = (g.nx.min(SHOWN), g.nz.min(SHOWN));
        let quiet = self.rests();
        let now = (self.age, quiet, [x, z]);
        let mut shown = self.shown.lock().unwrap();
        if let Some((_, c)) = shown.as_ref().filter(|s| s.0 == now) {
            return c.clone();
        }
        // Die vorige Liste zeichnet oft noch jemand, die davor nicht mehr: Mehrere MB, die niemand neu anfordern muss.
        // Woran der Renderer eine Liste wiedererkennt, hält er selbst fest, sie bleibt also eine andere
        let mut old = self.past.lock().unwrap();
        if let Some((_, c)) = shown.take() {
            old.push(c.list);
        }
        let mut list = match old.iter_mut().position(|l| Arc::get_mut(l).is_some()) {
            Some(k) => old.swap_remove(k),
            None => Default::default(),
        };
        old.truncate(KEPT);
        let Some(cells) = Arc::get_mut(&mut list) else { unreachable!("nobody else has it") };
        cells.resize(nx * nz, Cell::default());
        chunks(cells, nx, 24, |j, row| {
            for (i, c) in row.iter_mut().enumerate() {
                *c = cell(g, (z + j) * g.nx + x + i, quiet);
            }
        });
        let corner = g.corner + Vec2::new(x as f32, z as f32) * g.cell;
        let new = Cells { corner: corner.into(), cell: g.cell, n: [nx as u32, nz as u32], list };
        shown.insert((now, new)).1.clone()
    }
}
fn cell(g: &Grid, k: usize, quiet: bool) -> Cell {
    let h = g.h[k];
    if (g.lid[k] < g.level(k) || h <= DRY) && g.bars(k) {
        // Tiefe 0 mit Brodeln -1: Hier endet die Fläche beider Seiten, siehe `barred` in water_live.slang
        return Cell::new(g.beside(k).unwrap_or(-9999.0), [0.0; 2], 0.0, -1.0);
    }
    if h <= DRY || g.steep(k) && (h < FILM || g.clings(k)) {
        // Bis an eine Wand bleibt die Fläche waagrecht, am Strand läuft sie auf den Grund zu. Wände ohne Wasser daneben
        // liegen unendlich hoch, das Bild braucht eine Zahl.
        let bed = g.beside(k).unwrap_or(if g.bed[k] >= WALL { -9999.0 } else { g.bed[k] });
        return Cell::new(bed, [0.0; 2], 0.0, 0.0);
    }
    let v = if quiet { Vec2::ZERO } else { g.flow(k) };
    let churn = if quiet { 0.0 } else { churn(g, k, h, v) };
    Cell::new(g.bed[k] + h, v.into(), h, churn)
}
/// Eine Welle bricht, wo der Spiegel schneller steigt, als sie laufen kann. Schnellen schäumen, wo das Wasser die
/// eigenen Wellen überholt, und vor Wänden, gegen die es prallt.
fn churn(g: &Grid, k: usize, h: f32, v: Vec2) -> f32 {
    let wave = (9.81 * h.max(0.05)).sqrt();
    let breaking = ((g.rise(k) / wave - 0.16) * 3.0).clamp(0.0, 1.5);
    let speed = v.length();
    let rapid = ((speed / wave - 0.9) * 0.6).clamp(0.0, 0.8) * ((speed - 0.8) * 0.8).clamp(0.0, 1.0);
    breaking.max(rapid)
}
