use super::{
    Lamp, LampsGpu, LightGpu, MAX_HIDDEN, MAX_LAMPS, MAX_SHOWN, Shape,
    bins::{bins, reaches},
    glow::Piece,
    gpu::PatchGpu,
    slots::Slots,
};
use crate::res::Resources;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Buffer, Cmd, Gpu, Pipe, Pipelines};
use std::collections::HashMap;

const CELLS: u64 = 16 * 16 * 16;
const SIZES: [f32; 4] = [2.0, 8.0, 32.0, 128.0];
const ENTRIES: u64 = CELLS * (32 + 64 + 96 + 128);

pub type Pictures = HashMap<String, (u32, bool)>;

pub(crate) struct Store {
    pipe: Pipe,
    pub cells: Buffer,
    pub entries: Buffer,
    slots: Slots,
    old: Vec<LightGpu>,
    levels: [[f32; 4]; 4],
    moved: bool,
    pub now: Placed,
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Placed {
    pub lights: u64,
    pub lamps: u64,
    pub count: u32,
    pub on: u32,
    pub shown: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    lamps: u64,
    lights: u64,
    level: u32,
    number: u32,
}

impl Store {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            pipe: pl.compute("lamp_grid.slang", "lamp_grid"),
            cells: gpu.gpu_buffer("lamp cells", CELLS * 4 * 4)?,
            entries: gpu.gpu_buffer("lamp entries", ENTRIES * 8)?,
            slots: Slots::default(),
            old: vec![],
            levels: [[0.0; 4]; 4],
            moved: true,
            now: Placed::default(),
        })
    }

    pub fn shift(&mut self, by: Vec3) {
        self.old.iter_mut().for_each(|l| l.pos = (Vec3::from(l.pos) + by).into());
    }
    pub fn place(&mut self, cmd: &Cmd, lamps: &[Lamp], res: &Resources, pics: &Pictures, cam: Vec3, n: u64) {
        skald_work::part!("lamps");
        let level = SIZES.map(|s| {
            let c = ((cam / s).floor() - 8.0) * s;
            [c.x, c.y, c.z, 1.0 / s]
        });
        let far = |l: &Lamp| l.pos.distance(cam) - l.range;
        let lit = lamps.iter().filter(|l| l.color.max_element() > 0.0);
        let matters = |(k, l): &(usize, &Lamp)| {
            let wide = l.size[0].hypot(l.size[1]);
            *k == 0 || l.visible || l.shape == Shape::Mesh || reaches(l.pos, l.range + wide, level[3])
        };
        let on = lit.clone().count() as u32;
        let mut order: Vec<&Lamp> = lit.enumerate().filter(matters).map(|l| l.1).collect();
        if order.len() > MAX_LAMPS {
            order.sort_by(|a, b| far(a).total_cmp(&far(b)));
            order.truncate(MAX_LAMPS);
        }
        let mut table = vec![LightGpu::zeroed(); self.slots.len().max(1)];
        let (mut shown, mut hidden, mut first, mut count, mut channels) = (vec![], vec![], None, 0, 0);
        for l in order {
            let Some(mut g) = entry(cmd, l, res, pics) else { continue };
            let s = self.slots.of(l.id, n);
            if table.len() <= s as usize {
                table.resize(s as usize + 1, LightGpu::zeroed());
            }
            g.since(self.old.get(s as usize));
            let large = (Vec3::new(g.size[0], g.size[1], g.radius).length() / l.pos.distance(cam).max(0.1), s);
            match l.shape {
                Shape::Mesh => {}
                _ if l.visible => shown.push(large),
                Shape::Rect | Shape::Disc | Shape::Tube => hidden.push(large),
                _ => {}
            }
            channels |= (l.channels != u8::MAX as u16) as u32;
            first.get_or_insert(s);
            table[s as usize] = g;
            count += 1;
        }
        self.slots.tidy(n);
        let mut seen = largest(shown, MAX_SHOWN);
        let shown_n = seen.len() as u32;
        let hidden = largest(hidden, MAX_HIDDEN);
        hidden.iter().for_each(|s| table[*s as usize].hidden());
        seen.extend(&hidden);
        let mut balls: Vec<[f32; 4]> = seen.iter().map(|s| table[*s as usize].ball()).collect();
        seen.push(0);
        balls.push([0.0; 4]);
        let same = |(a, b): (&LightGpu, &LightGpu)| a.reaches_like(b);
        self.moved |= level != self.levels || table.len() != self.old.len() || !table.iter().zip(&self.old).all(same);
        self.levels = level;
        let head = LampsGpu {
            level,
            cells: self.cells.addr,
            entries: self.entries.addr,
            shown: cmd.data(&seen),
            slots: table.len() as u32,
            count,
            shown_n,
            channels,
            first: first.unwrap_or(0),
            hidden_n: hidden.len() as u32,
            balls: cmd.data(&balls),
            near: cmd.data(&bins(&table, level[3])),
        };
        self.now = Placed { lights: cmd.data(&table), lamps: cmd.data(&[head]), count, on, shown: shown_n };
        self.old = table;
    }

    pub fn table(&self) -> &[LightGpu] {
        &self.old
    }
    pub fn moved(&mut self) -> bool {
        self.now.count > 0 && std::mem::take(&mut self.moved)
    }
    pub fn record(&self, cmd: &mut Cmd, pl: &Pipelines, n: u64) {
        if self.now.count == 0 {
            return;
        }
        cmd.scope("lamp_grid", |cmd| {
            cmd.barrier();
            for level in (0..4).rev() {
                let p = Push { lamps: self.now.lamps, lights: self.now.lights, level, number: n as u32 };
                cmd.dispatch(pl.get(self.pipe), &p, [CELLS as u32 / 64, 1, 1]);
                cmd.barrier();
            }
        });
    }
}

fn largest(mut lamps: Vec<(f32, u32)>, most: usize) -> Vec<u32> {
    lamps.sort_by(|a, b| b.0.total_cmp(&a.0));
    lamps.iter().take(most).map(|l| l.1).collect()
}

fn entry(cmd: &Cmd, l: &Lamp, res: &Resources, pics: &Pictures) -> Option<LightGpu> {
    let mut g = LightGpu::new(l, pics.get(&l.picture).copied());
    if let Some((mesh, x)) = &l.mesh {
        let m = res.meshes.get(*mesh as usize)?;
        let glow = m.glow.as_ref()?;
        let scale = x.x_axis.truncate().length().max(x.y_axis.truncate().length()).max(x.z_axis.truncate().length());
        let thin = x.x_axis.truncate().length().min(x.y_axis.truncate().length()).min(x.z_axis.truncate().length());
        let patch = |p: &Piece| {
            let n = x.transform_vector3(p.normal).normalize_or(Vec3::Y);
            PatchGpu::new(x.transform_point3(p.pos), n, p.wide * thin)
        };
        let patches: Vec<_> = glow.patches.iter().map(patch).collect();
        let shine = |k: usize| {
            let id = m.material_names.get(k).and_then(|n| res.material_ids.get(n))?;
            res.materials.get(*id as usize).map(|m| m.emissive)
        };
        g.mesh(glow, glow.shine(shine), cmd.data(&patches), scale);
        g.pos = x.transform_point3(glow.center).into();
    }
    Some(g)
}
