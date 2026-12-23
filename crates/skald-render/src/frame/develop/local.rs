//! Örtliche Belichtung: drei Belichtungen einer Gegend über Bildpyramiden mischen. Siehe shaders/expose_local.slang
use super::{FILE, Push, data::NONE, mip};
use crate::frame::{Ctx, pipes::F16};
use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

/// Gröbste Stufe hat etwa so viele Zeilen: weniger = großflächiger
const COARSEST: u32 = 8;

pub struct Local {
    start: Pipe,
    down: Pipe,
    blend: Pipe,
    line: Pipe,
    room: Option<Room>,
}
/// Belichtungen und ihre Gewichte, das Gemischte, die fertigen Geraden. Alles in einem Viertel der Ausgabe
struct Room {
    out: [u32; 2],
    levels: u32,
    shots: Image,
    weights: Image,
    mixed: Image,
    lines: Image,
}
impl Local {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            start: pl.compute(FILE, "local_start"),
            down: pl.compute(FILE, "local_down"),
            blend: pl.compute(FILE, "local_blend"),
            line: pl.compute(FILE, "local_line"),
            room: None,
        }
    }
    pub fn fit(&mut self, gpu: &Gpu, out: [u32; 2]) -> Result<()> {
        if self.room.as_ref().is_none_or(|r| r.out != out) {
            let new = Room::new(gpu, out)?;
            self.room.replace(new).into_iter().for_each(|r| r.free(gpu));
        }
        Ok(())
    }
    /// `src`: Bild in einem Viertel der Auflösung. Rückgabe: Nummer des Bildes mit den Geraden
    pub fn record(&self, cmd: &Cmd, x: &Ctx, base: &Push, src: &Image) -> u32 {
        let (l, Some(r)) = (&x.v.env.regions, &self.room) else { return NONE };
        if l.highlights <= 0.0 && l.shadows <= 0.0 && l.detail == 1.0 {
            return NONE;
        }
        let run = |p: Pipe, q: Push, m: u32| {
            let [w, h] = mip(&r.shots, m);
            cmd.dispatch_px(x.pl.get(p), &Push { size: [w as f32, h as f32], ..q }, w, h);
        };
        cmd.sampled(&[src]).storage(&[&r.shots, &r.weights, &r.mixed]);
        let (shots, weights, mixed) = (&r.shots.rw, &r.weights.rw, &r.mixed.rw);
        run(self.start, Push { src: src.tex, dst: shots[0], dst2: weights[0], ..*base }, 0);
        for m in 1..r.levels {
            let (i, src_size) = (m as usize, mip(&r.shots, m - 1).map(|v| v as f32));
            cmd.barrier();
            let q = Push { src: shots[i - 1], aux: weights[i - 1], dst: shots[i], dst2: weights[i], ..*base };
            run(self.down, Push { src_size, ..q }, m);
        }
        for m in (0..r.levels).rev() {
            let (i, last) = (m as usize, m + 1 == r.levels);
            cmd.barrier();
            let mut q = Push { src: shots[i], aux: weights[i], dst: mixed[i], amount: 1.0, ..*base };
            if !last {
                // Nur die feinen Stufen sind Einzelheiten, die groben sind Form
                let amount = if m < 2 { l.detail.clamp(0.0, 3.0) } else { 1.0 };
                let src_size = mip(&r.shots, m + 1).map(|v| v as f32);
                q = Push { mode: 1, extra: mixed[i + 1], dst2: shots[i + 1], amount, src_size, ..q };
            }
            run(self.blend, q, m);
        }
        cmd.barrier();
        cmd.storage(&[&r.lines]);
        run(self.line, Push { src: shots[0], extra: mixed[0], dst: r.lines.rw[0], ..*base }, 0);
        cmd.sampled(&[&r.lines]);
        r.lines.tex
    }
}
impl Room {
    fn new(g: &Gpu, out: [u32; 2]) -> Result<Self> {
        let (w, h) = ((out[0] / 4).max(8), (out[1] / 4).max(8));
        let levels = ((h / COARSEST).max(1).ilog2() + 1).clamp(1, 8);
        let mk = |n, f, m| g.image(&ImageDesc::d2(n, f, w, h).mips(m).storage());
        Ok(Self {
            out,
            levels,
            shots: mk("exposures", F16, levels)?,
            weights: mk("exposure weights", F16, levels)?,
            mixed: mk("exposure mix", vk::Format::R16_SFLOAT, levels)?,
            lines: mk("exposure lines", vk::Format::R16G16_SFLOAT, 1)?,
        })
    }
    fn free(self, g: &Gpu) {
        [self.shots, self.weights, self.mixed, self.lines].into_iter().for_each(|i| g.destroy_image(i));
    }
}
