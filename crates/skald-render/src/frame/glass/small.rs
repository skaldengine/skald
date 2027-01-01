use super::{Images, Push};
use crate::frame::Ctx;
use anyhow::Result;
use skald_gpu::{Buffer, Cmd, Gpu, Pipe, PipeDesc, Pipelines};

const NOTE: u64 = 48;
const BLOCK: u64 = 32 * NOTE;
const ROW: u64 = 28;
const HEAD: u64 = 16;
const MOST: u64 = 40960;
const EMPTY: [u32; 4] = [0, 1, 1, 0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lists {
    plain: u64,
    mirrors: u64,
    pub size: u64,
    blocks: u64,
}
impl Lists {
    pub fn of(w: u32, h: u32) -> Self {
        let tiles = w.div_ceil(8) as u64 * h.div_ceil(8) as u64;
        let list = (HEAD + 4 * tiles).next_multiple_of(16);
        let size = 2 * list + (HEAD + ROW * tiles).next_multiple_of(16);
        Self { plain: list, mirrors: 2 * list, size, blocks: (2 * tiles).min(MOST) }
    }
}

#[derive(Default)]
pub struct At {
    pub plain: u64,
    pub mirrors: u64,
    pub notes: u64,
    pub blocks: u32,
}

pub struct Small {
    panes: Pipe,
    mirrors: Pipe,
    notes: Option<Buffer>,
    out: bool,
    on: bool,
}
impl Small {
    pub fn new(pl: &mut Pipelines) -> Self {
        let panes = pl.later(PipeDesc::compute("glass_panes.slang", "shade_panes"));
        let mirrors = pl.later(PipeDesc::compute("glass_mirrors.slang", "shade_mirrors"));
        Self { panes, mirrors, notes: None, out: pl.died(panes) || pl.died(mirrors), on: false }
    }
    pub fn pipes(&self) -> impl Iterator<Item = Pipe> + use<> {
        [self.panes, self.mirrors].into_iter().take(if self.out { 0 } else { 2 })
    }
    pub fn choose(&mut self, gpu: &Gpu, pl: &mut Pipelines, lists: Option<&Lists>, live: bool) -> Result<()> {
        self.on = false;
        let Some(lists) = lists.filter(|_| !self.out) else { return Ok(()) };
        let both = [self.panes, self.mirrors];
        if live {
            pl.beside(both.into_iter());
        } else {
            pl.wake(|| "thin panes".into(), both.into_iter())?;
        }
        if !both.iter().all(|p| pl.made(*p)) {
            return Ok(());
        }
        let need = lists.blocks * BLOCK;
        if self.notes.as_ref().is_none_or(|b| b.size != need) {
            self.notes = Some(gpu.gpu_buffer("glass notes", need)?);
        }
        self.on = true;
        Ok(())
    }
    pub fn at(&self, im: &Images) -> At {
        let Some(notes) = self.notes.as_ref().filter(|_| self.on) else { return At::default() };
        let (at, l) = (im.tiles.addr, &im.lists);
        At { plain: at + l.plain, mirrors: at + l.mirrors, notes: notes.addr, blocks: l.blocks as u32 }
    }
    pub fn begin(&self, cmd: &Cmd, im: &Images) {
        if self.on {
            cmd.upload(&im.tiles, im.lists.plain, &EMPTY);
            cmd.upload(&im.tiles, im.lists.mirrors, &EMPTY);
        }
    }
    pub fn draw(&self, cmd: &Cmd, x: &Ctx, im: &Images, p: &Push) {
        if self.on {
            cmd.dispatch_indirect(x.pl.get(self.panes), p, &im.tiles, im.lists.plain);
            cmd.barrier();
            cmd.dispatch_indirect(x.pl.get(self.mirrors), p, &im.tiles, im.lists.mirrors);
        }
    }
}

#[test]
fn the_lists_of_a_picture_lie_behind_each_other() {
    let l = Lists::of(1288, 724);
    let tiles = 161 * 91;
    assert!(l.plain >= HEAD + 4 * tiles && l.mirrors >= l.plain + HEAD + 4 * tiles);
    assert!(l.size >= l.mirrors + HEAD + ROW * tiles && [l.plain, l.mirrors].iter().all(|at| at % 16 == 0));
    assert_eq!((l.blocks, Lists::of(3840, 2160).blocks), (2 * tiles, MOST));
}
