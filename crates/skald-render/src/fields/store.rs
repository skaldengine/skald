use super::{
    BLOCK, Field,
    crowd::Herd,
    kinds::{shown, snow},
    laid::{GONE, Laid},
    makes::Makes,
};
use crate::{
    View,
    frame::{Mirror, Rays},
    gpu_types::InstanceGpu,
    own::Seen,
    res::Resources,
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu};
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct KindGpu {
    pub mesh: u32,
    pub flags: u32,
    pub lod_bias: f32,
    pub far: f32,
    pub limit: f32,
    pub amount: f32,
    pub reach: f32,
    pub paint: u32,
    pub sheet: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FieldGpu {
    pub seeds: u64,
    pub blocks: u64,
    pub kinds: u64,
    pub count: u32,
    pub block_count: u32,
    pub snow: f32,
    pub far: f32,
    pub rt: u32,
    pub least: f32,
    pub fewer: f32,
    pub reach: f32,
    pub walkers: u64,
    pub gaits: u64,
    pub part: f32,
    pub was: f32,
    pub time: f32,
    pub pad_w: u32,
    pub paints: u64,
    pub marks: u64,
    pub limit: [f32; 2],
}
impl FieldGpu {
    pub fn of(f: &Field, (seeds, blocks): (u64, u64), (kinds, reach): (u64, f32), v: &View) -> Self {
        Self {
            seeds,
            blocks,
            kinds,
            count: f.seeds.len() as u32,
            block_count: f.blocks.len() as u32,
            snow: snow(f, v),
            far: f.looks.far,
            rt: f.looks.rt as u32,
            least: v.snow_least,
            fewer: if f.looks.rt || f.looks.far <= 0.0 { 0.0 } else { v.fewer },
            reach,
            ..Zeroable::zeroed()
        }
    }
}
const ROWS: u32 = 1 << 16;
const MOST_ROWS: u32 = 1 << 20;
const THINGS: u32 = 2048;
const FRONT: u32 = 1 << 15;

fn enough(rows: u32, seen: u32) -> u32 {
    let mut rows = rows.max(ROWS);
    while seen > rows / 4 * 3 && rows < MOST_ROWS {
        rows = (rows + (rows / 4).next_multiple_of(ROWS)).min(MOST_ROWS);
    }
    rows
}

struct Bed {
    buf: Buffer,
    blocks: u64,
    used: u64,
    version: u64,
}
#[derive(Default)]
pub struct Fields {
    beds: HashMap<u64, Bed>,
    sown: HashMap<u64, u64>,
    table: Option<Buffer>,
    card: Mirror<InstanceGpu>,
    rows: u32,
    herd: Option<Herd>,
    first: u32,
    tight: u64,
    laid: Laid,
    pub(crate) makes: Makes,
    pub near: super::near::Near,
}
#[derive(Default)]
pub struct FieldSet {
    pub at: u64,
    pub blocks: Vec<u32>,
    pub(crate) own: Seen,
}

impl Fields {
    pub fn prepare(&mut self, res: &mut Resources, v: &View, n: u64, wait: bool) -> Result<()> {
        for f in &v.fields {
            if let Some(b) = self.beds.get_mut(&f.key) {
                b.used = n;
            } else if wait || !res.stream.sowing() {
                res.sow(f, !wait)?;
                self.sown.entry(f.key).or_insert(f.version);
            }
        }
        for (key, buf) in res.grown(n, wait)? {
            let version = self.sown.remove(&key).unwrap_or(0);
            if let Some(f) = v.fields.iter().find(|f| f.key == key) {
                self.beds.insert(key, Bed { buf, blocks: size_of_val(&f.seeds[..]) as u64, used: n, version });
            } else {
                res.gpu.destroy_buffer(buf);
            }
        }
        let old: Vec<u64> = self.beds.iter().filter(|b| b.1.used + 120 < n).map(|b| *b.0).collect();
        for k in old {
            res.gpu.destroy_buffer(self.beds.remove(&k).unwrap().buf);
        }
        Ok(())
    }
    pub fn refresh(&mut self, res: &mut Resources, v: &View, n: u64, exact: bool) {
        let news = self.makes.follow(res, &v.fields);
        self.near.refresh(res, v, (&self.makes, news), n, exact);
    }
    pub fn lay(
        &mut self,
        gpu: &Gpu,
        cmd: &Cmd,
        things: &[InstanceGpu],
        rays: &mut Rays,
        seen: Option<u32>,
        now: u64,
    ) -> Result<(u64, [u32; 2])> {
        let n = things.len() as u32;
        let Some(seen) = seen else { return self.lay_things(gpu, cmd, things) };
        self.rows = enough(self.rows, seen);
        if n + 2 * THINGS >= self.first {
            self.tight = now;
        }
        if n > self.first || now > self.tight + GONE {
            self.first = (n + THINGS / 2).next_multiple_of(THINGS);
            self.tight = now;
        }
        let who = self.near.id();
        let at = self.laid.take(self.first, who, self.near.end(), now);
        let free = self.laid.end();
        let (table, card) = self.room(gpu, free.next_multiple_of(FRONT) + self.rows)?;
        let (addr, parts) = (table.addr, card.news(things));
        cmd.barrier();
        card.send(cmd, table, things, &parts);
        let all = self.laid.fill(who);
        self.near.upload(cmd, self.table.as_ref().unwrap(), at, all);
        cmd.barrier();
        self.near.rays(at, rays);
        Ok((addr, [free, self.rows]))
    }
    pub fn cramped(&mut self, seen: u32) -> bool {
        let old = self.rows.max(ROWS);
        self.rows = enough(old, seen);
        seen > old && self.rows > old
    }
    fn lay_things(&mut self, gpu: &Gpu, cmd: &Cmd, things: &[InstanceGpu]) -> Result<(u64, [u32; 2])> {
        let n = things.len() as u32;
        if n > self.first {
            self.laid.forget();
        }
        let (table, card) = self.room(gpu, n.next_multiple_of(THINGS).max(THINGS))?;
        let parts = card.news(things);
        if !parts.is_empty() {
            cmd.barrier();
            card.send(cmd, table, things, &parts);
            cmd.barrier();
        }
        Ok((table.addr, [n, 0]))
    }
    fn room(&mut self, gpu: &Gpu, rows: u32) -> Result<(&Buffer, &mut Mirror<InstanceGpu>)> {
        let need = rows as u64 * size_of::<InstanceGpu>() as u64;
        if self.table.as_ref().is_none_or(|b| b.size < need) {
            self.table = Some(gpu.gpu_buffer("instances", need)?);
            self.card.forget();
        }
        if !self.card.is_there() {
            self.laid.forget();
        }
        Ok((self.table.as_ref().unwrap(), &mut self.card))
    }
    pub fn forget(&mut self) {
        self.card.forget();
    }
    pub(super) fn bed(&self, f: &Field) -> Option<(u64, u64)> {
        self.beds.get(&f.key).map(|b| (b.buf.addr, b.buf.addr + b.blocks))
    }
    pub(super) fn update(&mut self, cmd: &Cmd, v: &View) {
        let old: Vec<_> =
            v.fields.iter().filter(|f| self.beds.get(&f.key).is_some_and(|b| b.version != f.version)).collect();
        if old.is_empty() {
            return;
        }
        cmd.barrier();
        for f in old {
            let Some(b) = self.beds.get_mut(&f.key) else { continue };
            for k in f.since(b.version).unwrap_or_else(|| (0..f.blocks.len() as u32).collect()) {
                let from = k as usize * BLOCK;
                let some = &f.seeds[from..f.seeds.len().min(from + BLOCK)];
                cmd.upload(&b.buf, (from * size_of::<super::Seed>()) as u64, some);
            }
            b.version = f.version;
        }
        cmd.barrier();
    }
    pub fn list(&mut self, cmd: &Cmd, res: &Resources, v: &View, sheet: &dyn Fn(u32) -> u32) -> Result<FieldSet> {
        self.update(cmd, v);
        let (mut all, mut blocks) = (vec![], vec![]);
        let kinds: Vec<_> = self.makes.all.iter().map(|m| (cmd.data(&m.kinds(sheet)), m.reach())).collect();
        for (f, make) in self.makes.each(v) {
            let Some(at) = self.bed(f) else { continue };
            all.push(FieldGpu::of(f, at, kinds[make as usize], v));
            blocks.push(f.blocks.len() as u32);
        }
        if let Some(f) = v.growth.as_ref().map(|g| g.field(cmd, res, v, sheet)).transpose()?.flatten() {
            all.push(f);
            blocks.push(f.block_count);
        }
        if let Some(f) = Herd::follow(&mut self.herd, cmd, res, v.crowd.as_ref())? {
            all.push(f);
            blocks.push(f.block_count);
        }
        let own = if res.own.any() { shown(res, &self.makes, v) } else { Seen::default() };
        Ok(FieldSet { at: if all.is_empty() { 0 } else { cmd.data(&all) }, blocks, own })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_picture_that_lacks_copies_is_drawn_again() {
        let mut f = Fields::default();
        assert!(!f.cramped(0) && !f.cramped(ROWS));
        assert!(f.cramped(180_000) && !f.cramped(180_000) && f.rows > 180_000);
        assert!(f.cramped(MOST_ROWS * 2) && !f.cramped(MOST_ROWS * 2));
    }
}
