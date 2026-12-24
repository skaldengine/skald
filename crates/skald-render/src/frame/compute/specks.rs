//! Teilchen, die ein Rechenschritt des Spiels bewegt, `specks` in `[[compute]]`: je eines für eine Spalte seines
//! Speichers. Gezeichnet werden sie mit allem anderen, was fliegt.
use super::Compute;
use crate::frame::{Ctx, pipes::veil};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Pipe, Pipelines};

/// Gegenstück: `Push` in shaders/own_specks_step.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    grid: [f32; 4],
    row: u32,
    count: u32,
    depth: u32,
    /// Siehe `Glass::side`
    pane: u32,
}
pub(super) fn pipe(pl: &mut Pipelines) -> Option<Pipe> {
    let file = "own_specks.slang";
    pl.own().made.contains_key(file).then(|| pl.add(veil("specks of the game", file, ["speck_vs", "speck_fs"])))
}
impl Compute {
    /// Das Spiel hat inzwischen einen Shader mit `speck` bekommen
    pub(super) fn want_specks(&mut self, pl: &mut Pipelines) -> Result<()> {
        if self.specks.is_none() {
            self.specks = pipe(pl);
            if self.specks.is_some() {
                pl.refresh()?;
            }
        }
        Ok(())
    }
    /// Ist in diesem Bild etwas davon zu sehen?
    pub fn has_specks(&self, x: &Ctx) -> bool {
        self.specks.is_some() && self.pool.is_some() && x.v.compute.iter().any(|d| d.specks > 0)
    }
    /// In einem Durchgang, der auf das Bild und seine Maske zeichnet
    pub fn draw(&self, c: &Cmd, x: &Ctx, pane: u32) {
        let Some(p) = self.specks.filter(|_| self.has_specks(x)) else { return };
        for (k, (g, d)) in self.all.iter().zip(x.v.compute.iter()).enumerate().filter(|(_, s)| s.1.specks > 0) {
            let push = Push {
                f: x.f,
                grid: g.row(g.half),
                row: x.looks[2] + k as u32,
                count: d.specks,
                depth: x.t.depth[x.cur].tex,
                pane,
            };
            c.bind(x.pl.get(p), &push);
            c.draw(d.specks * 6, 1);
        }
    }
}
