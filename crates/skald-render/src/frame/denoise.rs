//! Entrauschen: erst über die Zeit sammeln, dann in vier immer weiteren Runden glätten.
use super::{
    Ctx,
    pipes::{Ids, ids},
};
use skald_gpu::{Cmd, Image, Pipe, Pipelines};

pub struct Denoise {
    temporal: Pipe,
    atrous: Pipe,
}
impl Denoise {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "denoise.slang";
        Self { temporal: pl.compute(file, "temporal"), atrous: pl.compute(file, "atrous") }
    }
    /// Das Ergebnis liegt in `work[1]`. `rounds`: wie oft geglättet wird, 2 bis 4
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, rounds: u32) {
        let (t, cur, old) = (x.t, x.cur, x.old);
        let [w, h] = t.res;
        cmd.scope("denoise", |cmd| {
            cmd.sampled(&t.noisy.each_ref()).sampled(&t.hist[old].each_ref()).sampled(&[&t.len[old]]);
            cmd.storage(&t.work[0].each_ref()).storage(&[&t.len[cur]]);
            let q = numbers(x, [&t.noisy, &t.hist[old], &t.work[0]], [&t.len[old], &t.len[cur]], 0);
            cmd.dispatch_px(x.pl.get(self.temporal), &q, w, h);
            cmd.sampled(&[&t.len[cur]]);
            // Erste Glättung wird zum Verlauf für den nächsten Frame
            let [a, b] = [&t.work[0], &t.work[1]];
            let order: &[(&[Image; 3], &[Image; 3], u32)] = match rounds {
                0..=2 => &[(a, &t.hist[cur], 1), (&t.hist[cur], b, 2)],
                3 => &[(a, &t.hist[cur], 1), (&t.hist[cur], a, 2), (a, b, 4)],
                _ => &[(a, &t.hist[cur], 1), (&t.hist[cur], b, 2), (b, a, 4), (a, b, 8)],
            };
            for (a, b, s) in order.iter().copied() {
                cmd.sampled(&a.each_ref()).storage(&b.each_ref());
                let q = numbers(x, [a, a, b], [&t.len[cur], &t.len[old]], s);
                cmd.dispatch_px(x.pl.get(self.atrous), &q, w, h);
            }
        });
    }
}

/// `[input, hist, out]`: Licht hinein, Verlauf, Licht heraus. `len`: Länge des Verlaufs, hinein und heraus
fn numbers(x: &Ctx, [input, hist, out]: [&[Image; 3]; 3], len: [&Image; 2], step: u32) -> Ids {
    let (t, cur, old) = (x.t, x.cur, x.old);
    ids(
        x.f,
        &[
            t.depth[cur].tex,
            t.normal[cur].tex,
            t.material.tex,
            t.motion.tex,
            t.depth[old].tex,
            t.normal[old].tex,
            input[0].tex,
            input[1].tex,
            input[2].tex,
            hist[0].tex,
            hist[1].tex,
            hist[2].tex,
            len[0].tex,
            out[0].rw[0],
            out[1].rw[0],
            out[2].rw[0],
            len[1].rw[0],
            step,
        ],
    )
}
