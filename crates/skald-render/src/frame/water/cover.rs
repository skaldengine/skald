use super::{
    super::Ctx,
    sight::{Piece, Sight},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Pipe, Pipelines};

pub const WAVES: u64 = 0;
pub const TURNS: u64 = 16;
pub const SCREEN: u64 = 32;
const WHOLE: usize = 3;
const LEAST: u64 = 4096;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Stretch {
    mid: [f32; 3],
    piece: u32,
    half: [f32; 3],
    pad: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CoverPush {
    f: u64,
    all: u64,
    args: u64,
    count: u32,
    hzb: u32,
    hzb_size: [u32; 2],
    hzb_mips: u32,
    pad: u32,
}

pub struct Cover {
    pipe: Pipe,
    args: Option<Buffer>,
}
pub struct Drawn {
    pub water: usize,
    pub piece: Piece,
}
pub struct Seen<'a> {
    pub args: &'a Buffer,
    pub all: Vec<Drawn>,
}
impl Seen<'_> {
    pub fn at(k: usize) -> u64 {
        ((WHOLE + k) * 16) as u64
    }
}

impl Cover {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("water_cover.slang", "water_cover"), args: None }
    }
    pub fn find<'a>(
        &'a mut self,
        cmd: &Cmd,
        x: &Ctx,
        sight: &[Sight],
        waves: u32,
        planes: [Option<&[[f32; 4]]>; 2],
        open: bool,
    ) -> Result<Seen<'a>> {
        let mut all = vec![];
        for (water, s) in sight.iter().enumerate() {
            let pieces = s.pieces(x.eye.pos, planes[s.is_river() as usize]);
            all.extend(pieces.into_iter().map(|piece| Drawn { water, piece }));
        }
        let list = args(&all, waves, x.t.res, open);
        let need = std::mem::size_of_val(&list[..]) as u64;
        if self.args.as_ref().is_none_or(|b| b.size < need) {
            self.args = Some(cmd.gpu.gpu_buffer("water in sight", need.next_power_of_two().max(LEAST))?);
        }
        let Some(args) = &self.args else { anyhow::bail!("there is no room for the list of water in sight") };
        cmd.barrier();
        cmd.upload(args, 0, &list);
        cmd.barrier();
        if !open {
            let list = stretches(sight, &all);
            let hz = &x.t.hzb;
            cmd.sampled(&[hz]);
            let push = CoverPush {
                f: x.f,
                all: cmd.data(&list),
                args: args.addr,
                count: list.len() as u32,
                hzb: hz.tex,
                hzb_size: [hz.w(), hz.h()],
                hzb_mips: hz.mips,
                pad: 0,
            };
            cmd.dispatch(x.pl.get(self.pipe), &push, [push.count.div_ceil(64), 1, 1]);
            cmd.barrier();
        }
        Ok(Seen { args, all })
    }
}
fn stretches(sight: &[Sight], all: &[Drawn]) -> Vec<Stretch> {
    let of = |(k, d): (usize, &Drawn)| {
        let boxes = sight[d.water].boxes(&d.piece);
        boxes.map(move |[mid, half]| Stretch { mid: mid.into(), piece: k as u32, half: half.into(), pad: 0 })
    };
    all.iter().enumerate().flat_map(of).collect()
}
fn args(all: &[Drawn], waves: u32, res: [u32; 2], open: bool) -> Vec<[u32; 4]> {
    let whole = |x: u32, y: u32| [if open { x } else { 0 }, y, 1, x];
    let mut out = vec![whole(waves.div_ceil(8), waves.div_ceil(8)), whole(waves, 1)];
    out.push(whole(res[0].div_ceil(8), res[1].div_ceil(8)));
    out.extend(all.iter().map(|d| [d.piece.squares[0] * d.piece.squares[1] * 6, open as u32, 0, 0]));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        WaterDesc,
        frame::raster::tests::{number, text},
    };
    use glam::Vec3;

    fn river() -> Vec<Sight> {
        let d = WaterDesc { path: vec![[-100.0, 0.0, 0.0, 4.0], [100.0, 0.0, 0.0, 4.0]], ..Default::default() };
        let lake = WaterDesc { pos: Vec3::Y, size: [10.0; 2], ..Default::default() };
        vec![Sight::new(&lake, &[]), Sight::new(&d, &d.rows())]
    }
    fn drawn(all: &[Sight]) -> Vec<Drawn> {
        let of = |(water, s): (usize, &Sight)| {
            s.pieces(Vec3::Y, None).into_iter().map(move |piece| Drawn { water, piece }).collect::<Vec<_>>()
        };
        all.iter().enumerate().flat_map(of).collect()
    }
    #[test]
    fn nothing_runs_until_a_stretch_was_found() {
        let all = drawn(&river());
        let closed = args(&all, 256, [1920, 1081], false);
        assert_eq!(closed[..3], [[0, 32, 1, 32], [0, 1, 1, 256], [0, 136, 1, 240]]);
        assert!(closed[3..].iter().all(|a| a[0] > 0 && a[1] == 0) && closed.len() == all.len() + 3);
        let open = args(&all, 256, [1920, 1081], true);
        assert!(open[..3].iter().all(|a| a[0] == a[3]) && open[3..].iter().all(|a| a[1] == 1));
        assert_eq!([WAVES, TURNS, SCREEN, Seen::at(0), Seen::at(2)], [0, 16, 32, 48, 80]);
        assert_eq!(number(&text("water_cover.slang").unwrap(), "WHOLE"), WHOLE as u32);
    }
    #[test]
    fn every_drawn_row_lies_in_a_box_of_its_piece() {
        let (sight, d) = (river(), WaterDesc::default());
        let all = drawn(&sight);
        let list = stretches(&sight, &all);
        let rows = WaterDesc { path: vec![[-100.0, 0.0, 0.0, 4.0], [100.0, 0.0, 0.0, 4.0]], ..d }.rows();
        assert!((0..all.len()).all(|k| list.iter().any(|s| s.piece == k as u32)));
        for (k, d) in all.iter().enumerate().filter(|a| a.1.water == 1) {
            let p = &d.piece;
            for r in p.first..=(p.first + p.squares[1] * p.step[1]).min(rows.len() as u32 - 1) {
                let at = Vec3::from(rows[r as usize].vert(0).pos);
                let inside = |s: &Stretch| (at - Vec3::from(s.mid)).abs().cmple(Vec3::from(s.half)).all();
                assert!(list.iter().any(|s| s.piece == k as u32 && inside(s)), "{r} of {k}");
            }
        }
    }
}
