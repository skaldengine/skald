use super::{
    super::{
        Ctx,
        fog::Fog,
        glass::Glass,
        pipes::{F16, solid},
    },
    WaterPush,
    cover::{SCREEN, Seen},
    lake::{Lake, RING_SIZE},
    swash::{self, Swash},
    tiles::{self, QUADS},
};
use crate::gpu_types::WaterSetGpu;
use glam::Vec2;
use skald_gpu::{Attach, Cmd, Image, Pipe, Pipelines, vk};

pub struct Surface {
    draw: Pipe,
    sea: Pipe,
    keep: Pipe,
    pub(super) shade: Pipe,
}
impl Surface {
    pub fn new(pl: &mut Pipelines) -> Self {
        use vk::ShaderStageFlags as S;
        let entries = vec![("water_vs", S::VERTEX), ("water_fs", S::FRAGMENT)];
        let sea = vec![("sea_vs", S::VERTEX), ("sea_fs", S::FRAGMENT)];
        let colors = vec![F16, F16, vk::Format::R32G32B32A32_SFLOAT];
        Self {
            draw: pl.add(solid("water", "water.slang", entries, colors.clone())),
            sea: pl.add(solid("moving water", "water.slang", sea, colors)),
            keep: pl.compute("water.slang", "keep_dry"),
            shade: pl.later(skald_gpu::PipeDesc::compute("water.slang", "shade_water")),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &self,
        cmd: &Cmd,
        x: &Ctx,
        lake: &Lake,
        wt: &[Image; 5],
        fog: &Fog,
        glass: &Glass,
        moving: Option<&Swash>,
        base: &WaterPush,
        seen: &Seen,
    ) {
        let (t, hdr, [wd, wf, wn, wu, dry]) = (x.t, &x.t.hdr[x.cur], wt);
        cmd.anew(&wt.each_ref());
        let base = WaterPush { s: cmd.data(&[images(cmd, x, lake, wt, fog, moving)]), ..*base };
        cmd.sampled(&[&t.depth[x.cur]]);
        let zero = Some([0.0; 4]);
        cmd.render(
            &[wf, wn, wu].map(|img| Attach { img, clear: zero }),
            Some(Attach { img: wd, clear: zero }),
            |cmd| {
                let mut rest = seen.all.iter().enumerate().peekable();
                for (k, s) in lake.sight.iter().enumerate() {
                    let sea = moving.is_some() && !s.is_beyond(x.eye.pos) && self.sea(cmd, x, lake, k, &base);
                    while let Some((n, d)) = rest.next_if(|(_, d)| d.water == k) {
                        let p = &d.piece;
                        let (count, src, dst, dir) = (p.squares[0], p.first, p.step[1], p.step[0]);
                        if !sea {
                            cmd.bind(x.pl.get(self.draw), &WaterPush { id: k as u32, count, src, dst, dir, ..base });
                            cmd.draw_indirect(seen.args, Seen::at(n));
                        }
                    }
                }
            },
        );
        glass.behind(cmd, x, fog, wd);
        cmd.sampled(&[hdr]).storage(&[dry]);
        let keep = WaterPush { src: hdr.tex, dst: dry.rw[0], ..base };
        cmd.dispatch_indirect(x.pl.get(self.keep), &keep, seen.args, SCREEN);
        cmd.sampled(&[wd, wf, wn, wu, dry]).storage(&[hdr, &t.motion, &t.mask]);
        cmd.dispatch_indirect(x.pl.get(self.shade), &base, seen.args, SCREEN);
    }
}

impl Surface {
    pub fn clear(&self, cmd: &Cmd, [wd, ..]: &[Image; 5]) {
        cmd.render(&[], Some(Attach { img: wd, clear: Some([0.0; 4]) }), |_| {});
        cmd.sampled(&[wd]);
    }
    fn sea(&self, cmd: &Cmd, x: &Ctx, lake: &Lake, k: usize, base: &WaterPush) -> bool {
        let (Some(d), Some(l)) = (lake.set.list.get(k), x.v.tide.as_ref().and_then(|t| t.list.get(k))) else {
            return false;
        };
        if !d.path.is_empty() || !l.moves() && l.lift == 0.0 {
            return false;
        }
        let (mid, half) = (Vec2::new(d.pos.x, d.pos.z), Vec2::from(d.size) * 0.5);
        let (cam, level, [w, h]) = (&x.v.cam, d.pos.y + l.lift, x.t.res);
        let mut list = tiles::tiles(cam.pos, level, mid - half, mid + half);
        let wide = (cam.fov * 0.5).to_radians().tan() * (w as f32 / h as f32).hypot(1.0);
        let high = x.v.tide.as_ref().and_then(|t| t.sea.as_ref()).filter(|_| l.sea).map_or(0.0, |s| s.start.height);
        tiles::seen(&mut list, cam, level, wide, high * 1.2);
        if !list.is_empty() {
            cmd.bind(x.pl.get(self.sea), &WaterPush { id: k as u32, h0: cmd.data(&list), ..*base });
            cmd.draw(QUADS * QUADS * 6, list.len() as u32);
        }
        true
    }
}

fn images(
    cmd: &Cmd,
    x: &Ctx,
    lake: &Lake,
    [wd, wf, wn, wu, dry]: &[Image; 5],
    fog: &Fog,
    moving: Option<&Swash>,
) -> WaterSetGpu {
    let eye = match (&x.v.tide, moving) {
        (Some(t), Some(_)) => t.eye,
        _ => lake.set.at(x.v.cam.pos.x, x.v.cam.pos.z).map(|l| (lake.set.who_at(x.v.cam.pos), l.y)),
    };
    let eye = eye.filter(|e| x.v.cam.pos.y < e.1 + 0.4);
    let (t, cur, old, g) = (x.t, x.cur, x.old, x.t.read(x.cur));
    let ids = |k: usize| [0, 1, 2].map(|c: usize| lake.maps[c][k].tex);
    WaterSetGpu {
        depth: t.depth[cur].tex,
        normal: g.normal,
        sun: g.sun,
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
        under: eye.is_some() as u32 as f32,
        river: lake.river.flow[0].tex,
        ground: lake.river.ground[lake.river.at].tex,
        falls: lake.falls.addr,
        falls_n: lake.falls_n,
        mask_out: t.mask.rw[0],
        above: eye.map_or(0, |e| e.0 as u32),
        own: x.looks[4],
        tide: moving.map_or_else(|| swash::none(cmd, dry.tex), |s| s.tide),
        lace: moving.map_or(0, |s| s.lace.tex),
        eye_level: eye.map_or(-1e4, |e| e.1),
        moves: moving.is_some() as u32,
        pad: 0,
    }
}
