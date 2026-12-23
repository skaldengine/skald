//! Die Oberfläche: Netze der Gewässer zeichnen, dann je Pixel Brechung, Spiegelung, Farbe und Schaum.
use super::{
    super::{
        Ctx,
        fog::Fog,
        glass::Glass,
        pipes::{F16, solid},
    },
    WaterPush,
    lake::{Lake, RING_SIZE},
};
use crate::gpu_types::WaterSetGpu;
use skald_gpu::{Attach, Cmd, Image, Pipe, Pipelines, vk};

pub struct Surface {
    draw: Pipe,
    shade: Pipe,
}
impl Surface {
    pub fn new(pl: &mut Pipelines) -> Self {
        use vk::ShaderStageFlags as S;
        let entries = vec![("water_vs", S::VERTEX), ("water_fs", S::FRAGMENT)];
        let colors = vec![F16, F16, vk::Format::R32G32B32A32_SFLOAT];
        Self {
            draw: pl.add(solid("water", "water.slang", entries, colors)),
            shade: pl.compute("water.slang", "shade_water"),
        }
    }

    /// `wt`: die Wasserbilder aus `Targets`
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &self,
        cmd: &Cmd,
        x: &Ctx,
        lake: &Lake,
        wt: &[Image; 5],
        fog: &Fog,
        glass: &Glass,
        base: &WaterPush,
    ) {
        let (t, hdr, [wd, wf, wn, wu, dry]) = (x.t, &x.t.hdr[x.cur], wt);
        let base = WaterPush { s: cmd.data(&[images(x, lake, wt, fog)]), ..*base };
        cmd.sampled(&[&t.depth[x.cur]]);
        let zero = Some([0.0; 4]);
        cmd.render(
            &[wf, wn, wu].map(|img| Attach { img, clear: zero }),
            Some(Attach { img: wd, clear: zero }),
            |cmd| {
                for (k, n) in lake.counts.iter().enumerate() {
                    cmd.bind(x.pl.get(self.draw), &WaterPush { id: k as u32, ..base });
                    cmd.draw(*n, 1);
                }
            },
        );
        glass.behind(cmd, x, fog, wd);
        cmd.blit(hdr, dry);
        cmd.sampled(&[wd, wf, wn, wu, dry]).storage(&[hdr, &t.motion]);
        cmd.dispatch_px(x.pl.get(self.shade), &base, t.res[0], t.res[1]);
    }
}

fn images(x: &Ctx, lake: &Lake, [wd, wf, wn, wu, dry]: &[Image; 5], fog: &Fog) -> WaterSetGpu {
    let (t, cur, old, c) = (x.t, x.cur, x.old, &x.v.cam);
    let ids = |k: usize| [0, 1, 2].map(|c: usize| lake.maps[c][k].tex);
    WaterSetGpu {
        depth: t.depth[cur].tex,
        normal: t.normal[cur].tex,
        sun: t.work[1][2].tex,
        hdr_in: dry.tex,
        hdr_out: t.hdr[cur].rw[0],
        motion_out: t.motion.rw[0],
        fog: fog.sum().tex,
        wdepth: wd.tex,
        wflow: wf.tex,
        wnormal: wn.tex,
        wuv: wu.tex,
        prev_hdr: t.hdr[old].tex,
        prev_depth: t.depth[old].tex,
        wave_a: ids(0),
        wave_b: ids(1),
        ripple: lake.rings[cur].tex,
        ripple_pos: (lake.ring_corner + RING_SIZE * 0.5).into(),
        ripple_size: RING_SIZE,
        under: lake.set.at(c.pos.x, c.pos.z).is_some_and(|l| c.pos.y < l.y) as u32 as f32,
        river: lake.river.flow[0].tex,
        ground: lake.river.ground[lake.river.at].tex,
        falls: lake.falls.addr,
        falls_n: lake.falls_n,
        pad: 0,
    }
}
