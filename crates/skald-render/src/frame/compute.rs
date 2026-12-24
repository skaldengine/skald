//! Rechenschritte des Spiels mit eigenem Speicher, `[[compute]]` in der Szene. Jeder hat zwei Hälften: Aus der einen
//! liest er, in die andere schreibt er. Wie oft, hängt nur an der Uhr des Spiels, nicht an den Bildern je Sekunde.
mod asked;
mod specks;

use super::{
    Ctx,
    screens::watch::{Watch, title},
};
use crate::{
    View,
    own::{CellAnswer, Grids},
};
use anyhow::Result;
use asked::Asked;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu, Pipe, Pipelines};

/// So viele Schritte holt ein Bild höchstens nach, den Rest überspringt es
const CATCH_UP: i64 = 8;
/// Vier Zahlen
const CELL: u64 = 16;

/// Gegenstück: `Push` in shaders/own_cell.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    from: u64,
    to: u64,
    size: [u32; 3],
    wrap: u32,
    /// Zeile mit seinem Shader und dessen Werten
    row: u32,
    first: u32,
    number: i32,
    time: f32,
    dt: f32,
    sight: u32,
}
struct Grid {
    name: String,
    shader: String,
    size: [u32; 3],
    wrap: bool,
    rate: f32,
    /// Erste Zelle der ersten Hälfte
    first: u64,
    /// Hälfte mit dem neuesten Stand, nachdem dieses Bild gerechnet hat
    half: u64,
    /// Gemacht seit Beginn der Uhr. `None`: Er fängt erst an
    done: Option<i64>,
    /// Gemacht, seit er angefangen hat
    number: i32,
    /// Für dieses Bild
    steps: i64,
    fresh: bool,
}
impl Grid {
    fn count(&self) -> u64 {
        self.size.iter().map(|n| u64::from(*n)).product()
    }
    /// Wie viele Schritte sind bis `time` fällig? Rückgabe: Hälfte mit dem Stand des letzten Bildes
    fn plan(&mut self, time: f32) -> u64 {
        let want = (f64::from(time) * f64::from(self.rate) + 1e-3).floor() as i64;
        self.fresh = self.done.is_none();
        self.steps = self.done.map_or(1, |d| (want - d).clamp(0, CATCH_UP));
        self.done = Some(want);
        self.number = if self.fresh { 1 } else { self.number.wrapping_add(self.steps as i32) };
        self.half = (self.half + self.steps as u64) & 1;
        if self.steps == 0 || self.fresh { self.half } else { 1 - self.half }
    }
    /// Zeile für die Shader, die ihn lesen. Gegenstück: `load` in own/text.rs
    fn row(&self, half: u64) -> [f32; 4] {
        let [x, y, z] = self.size.map(|n| n as f32);
        [(self.first + half * self.count()) as f32, x, y, if self.wrap { -z } else { z }]
    }
}
pub struct Compute {
    pipe: Option<Pipe>,
    /// Zeichnet Teilchen daraus
    specks: Option<Pipe>,
    pool: Option<Buffer>,
    all: Vec<Grid>,
    time: f32,
    asked: Asked,
    watch: Watch,
}
fn pipe(pl: &mut Pipelines) -> Option<Pipe> {
    let file = "own_cells.slang";
    pl.own().made.contains_key(file).then(|| pl.compute(file, "own_cells"))
}
impl Compute {
    pub fn new(pl: &mut Pipelines) -> Self {
        let (asked, watch) = (Asked::default(), Watch::default());
        Self { pipe: pipe(pl), specks: specks::pipe(pl), pool: None, all: vec![], time: 0.0, asked, watch }
    }
    /// Das Spiel hat inzwischen einen solchen Shader bekommen
    pub fn want(&mut self, pl: &mut Pipelines, v: &View) -> Result<()> {
        if v.compute.iter().any(|d| d.specks > 0) {
            self.want_specks(pl)?;
        }
        if self.pipe.is_none() {
            self.pipe = pipe(pl);
            if self.pipe.is_some() {
                pl.refresh()?;
            }
        }
        Ok(())
    }
    /// Welche Schritte dieses Bild macht, und wo ihr Ergebnis dann liegt
    pub fn plan(&mut self, gpu: &Gpu, v: &View) -> Result<Grids> {
        if v.compute.is_empty() || self.pipe.is_none() {
            (self.pool, self.all) = (None, vec![]);
            return Ok(Grids::default());
        }
        let same = self.all.len() == v.compute.len()
            && self.all.iter().zip(v.compute.iter()).all(|(g, d)| {
                g.name == d.name && g.shader == d.shader && g.size == d.cells() && g.wrap == d.wrap && g.rate == d.rate
            });
        if !same {
            let mut first = 0;
            self.all = v
                .compute
                .iter()
                .map(|d| {
                    let g = Grid {
                        name: d.name.clone(),
                        shader: d.shader.clone(),
                        size: d.cells(),
                        wrap: d.wrap,
                        rate: d.rate,
                        first,
                        half: 0,
                        done: None,
                        number: 0,
                        steps: 0,
                        fresh: true,
                    };
                    first += g.count() * 2;
                    g
                })
                .collect();
            let need = first * CELL;
            if self.pool.as_ref().is_none_or(|p| p.size < need || p.size > need * 4) {
                self.pool = Some(gpu.gpu_buffer("compute of the game", need)?);
            }
        }
        // Die Uhr läuft rückwärts: neu begonnen oder zurückgespult
        if v.time < self.time {
            self.all.iter_mut().for_each(|g| g.done = None);
        }
        self.time = v.time;
        Ok(self
            .all
            .iter_mut()
            .map(|g| {
                let was = g.plan(v.time);
                (g.name.clone(), [g.row(g.half), g.row(was)])
            })
            .collect())
    }
    /// Für [`crate::gpu_types::FrameGpu`], 0 = keiner
    pub fn addr(&self) -> u64 {
        self.pool.as_ref().map_or(0, |p| p.addr)
    }
    /// Die Zellen kopieren, nach denen ein Skript fragt, so wie sie in diesem Bild sind
    fn answer(&mut self, cmd: &Cmd, v: &View, n: u64) -> Result<()> {
        let Some(pool) = &self.pool else { return Ok(()) };
        let of = |[step, cell]: &[u32; 2]| {
            let g = self.all.get(*step as usize).filter(|g| u64::from(*cell) < g.count())?;
            Some((g.name.clone(), *cell, (g.first + g.half * g.count() + u64::from(*cell)) * CELL))
        };
        self.asked.copy(cmd, pool, v.asked.iter().filter_map(of).collect(), n)
    }
    /// Antworten auf ältere Fragen, siehe [`crate::Renderer::cells`]
    pub fn answers(&mut self, n: u64) -> Vec<CellAnswer> {
        self.asked.take(n)
    }
    /// Kommt vor allem, was Shader des Spiels ruft. Ein Schritt liest nur Fertiges von denen, die vor ihm stehen.
    /// `again`: Wer in diesem Bild nichts zu tun hat, macht seinen letzten Schritt noch einmal. Das ändert nichts, aber so
    /// lässt sich messen, was er kostet, während die Uhr steht
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, n: u64, again: bool) -> Result<()> {
        let (Some(p), Some(pool)) = (self.pipe, &self.pool) else { return Ok(()) };
        for d in x.v.compute.iter().filter(|d| d.limit > 0.0) {
            let title = title("compute", &d.name);
            let ms = cmd.gpu.timings.lock().iter().find(|t| t.0 == title).map(|t| t.1);
            if let Some(said) = self.watch.note(&title, d.limit, ms, false) {
                log::warn!("{said}");
            }
        }
        // Strahlen treffen die Welt des letzten Bildes, die neue entsteht erst danach
        let sight = cmd.gpu.world_stands() as u32;
        // Die Hälfte, in die es gleich schreibt, liest das vorige Bild vielleicht noch
        cmd.barrier();
        for (k, g) in self.all.iter().enumerate() {
            let steps = if again { g.steps.max(1) } else { g.steps };
            if steps == 0 {
                continue;
            }
            let at = |half: u64| pool.addr + (g.first + half * g.count()) * CELL;
            cmd.scope_as(&title("compute", &g.name), |cmd| {
                for s in 0..steps {
                    let left = (steps - 1 - s) as u64;
                    let to = (g.half + left) & 1;
                    let back = left as i32;
                    let push = Push {
                        f: x.f,
                        from: at(1 - to),
                        to: at(to),
                        size: g.size,
                        wrap: g.wrap as u32,
                        row: x.looks[2] + k as u32,
                        first: (g.number == 1) as u32,
                        number: g.number.wrapping_sub(back + 1),
                        time: x.v.time - back as f32 / g.rate,
                        dt: 1.0 / g.rate,
                        sight,
                    };
                    cmd.dispatch(x.pl.get(p), &push, [(g.count() as u32).div_ceil(64), 1, 1]);
                    cmd.barrier();
                }
            });
        }
        self.answer(cmd, x.v, n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps_follow_the_clock_and_not_the_pictures() {
        let mut g = Grid {
            name: "a".into(),
            shader: "a".into(),
            size: [4, 4, 1],
            wrap: true,
            rate: 60.0,
            first: 32,
            half: 0,
            done: None,
            number: 0,
            steps: 0,
            fresh: true,
        };
        assert_eq!((g.plan(0.0), g.steps, g.half), (1, 1, 1));
        // Zwei Kameras desselben Augenblicks
        assert_eq!((g.plan(0.0), g.steps, g.half), (1, 0, 1));
        assert_eq!((g.plan(2.0 / 60.0), g.steps, g.half), (0, 2, 1));
        assert_eq!((g.plan(3.0 / 60.0), g.steps, g.half, g.number), (1, 1, 0, 4));
        g.plan(100.0);
        assert_eq!(g.steps, CATCH_UP);
        assert_eq!(g.row(1), [48.0, 4.0, 4.0, -1.0]);
    }
}
