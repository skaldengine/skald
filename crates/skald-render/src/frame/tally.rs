use super::{Ctx, sieve::Sieve};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu, Pipe, PipeDesc, Pipelines, gpu_location_readback};

const ROW: usize = 3;
const NUMBER: u64 = 4;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct TallyPush {
    pub f: u64,
    pub lists: u64,
    pub visible: u64,
    pub found: u64,
    pub size: [u32; 2],
    pub vis: u32,
    pub clusters: u32,
    pub solid: u32,
    pub patches: u32,
    pub portraits: u32,
    pub meshes: u32,
    pub materials: u32,
    pub pad: u32,
}

struct Found {
    here: Buffer,
    back: Buffer,
    meshes: u32,
    materials: u32,
}
pub struct Tally {
    drawn: Pipe,
    seen: Pipe,
    found: Option<Found>,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Share {
    pub triangles: u32,
    pub clusters: u32,
    pub pixels: u32,
}
#[derive(Default, Debug, PartialEq)]
pub struct Numbers {
    pub meshes: Vec<Share>,
    pub land: Share,
    pub materials: Vec<u32>,
    pub land_pixels: u32,
    pub far_pixels: u32,
}
impl Numbers {
    fn of(all: &[u32], meshes: usize) -> Self {
        let (rows, looks) = all.split_at((meshes + 1) * ROW);
        let share = |r: &[u32]| Share { triangles: r[0], clusters: r[1], pixels: r[2] };
        let (looks, last) = looks.split_at(looks.len() - 2);
        Self {
            meshes: rows.chunks(ROW).take(meshes).map(share).collect(),
            land: share(&rows[meshes * ROW..]),
            materials: looks.to_vec(),
            land_pixels: last[0],
            far_pixels: last[1],
        }
    }
}

fn numbers(meshes: usize, materials: usize) -> usize {
    (meshes + 1) * ROW + materials + 2
}
impl Tally {
    pub fn new(pl: &mut Pipelines) -> Self {
        let mut step = |e| pl.later(PipeDesc::compute("tally.slang", e));
        Self { drawn: step("tally_drawn"), seen: step("tally_seen"), found: None }
    }
    pub fn aim(&mut self, gpu: &Gpu, pl: &mut Pipelines, room: Option<[usize; 2]>) -> Result<()> {
        let Some([meshes, materials]) = room else {
            self.found = None;
            return Ok(());
        };
        pl.wake(|| "counting what each model costs".into(), [self.drawn, self.seen].into_iter())?;
        let size = numbers(meshes, materials) as u64 * NUMBER;
        if self.found.as_ref().is_none_or(|f| [f.meshes, f.materials] != [meshes as u32, materials as u32]) {
            let (here, back) = (gpu.gpu_buffer("tally", size)?, gpu.buffer("tally", size, gpu_location_readback())?);
            self.found = Some(Found { here, back, meshes: meshes as u32, materials: materials as u32 });
        }
        Ok(())
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, s: &Sieve) {
        let Some(n) = &self.found else { return };
        let push = TallyPush {
            f: x.f,
            found: n.here.addr,
            vis: x.t.vis.tex,
            size: x.t.res,
            meshes: n.meshes,
            materials: n.materials,
            ..s.tally()
        };
        cmd.barrier();
        cmd.fill(&n.here, 0, n.here.size, 0);
        cmd.barrier();
        let all = push.clusters + push.patches + push.portraits;
        cmd.dispatch(x.pl.get(self.drawn), &push, [all.div_ceil(64), 1, 1]);
        cmd.dispatch_px(x.pl.get(self.seen), &push, x.t.res[0], x.t.res[1]);
        cmd.barrier();
        cmd.copy_buffer(&n.here, 0, &n.back, 0, n.here.size);
        cmd.barrier();
    }
    pub fn numbers(&self) -> Option<Numbers> {
        let f = self.found.as_ref()?;
        let (meshes, all): (_, &[u32]) = (f.meshes as usize, bytemuck::cast_slice(f.back.read()));
        Some(Numbers::of(&all[..numbers(meshes, f.materials as usize)], meshes))
    }
}

#[test]
fn numbers_of_a_picture_come_back_in_the_order_of_the_shader() {
    let share = |triangles, clusters, pixels| Share { triangles, clusters, pixels };
    let n = Numbers::of(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14], 2);
    assert_eq!((n.meshes, n.land), (vec![share(1, 2, 3), share(4, 5, 6)], share(7, 8, 9)));
    assert_eq!((n.materials, n.land_pixels, n.far_pixels), (vec![10, 11, 12], 13, 14));
}
