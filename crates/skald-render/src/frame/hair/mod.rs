//! Haare und Fell aus Materialien mit `groom`, siehe docs/en/hair.md. Sie wachsen auf der Karte aus der verformten Haut
//! einer Figur: einmal gepflanzt (hair_seed.slang), je Bild bewegt (hair_comb.slang), ausgerechnet (hair_grow.slang) und
//! als schmale Bänder in die Bilder für das Licht gezeichnet (hair_draw.slang, hair_resolve.slang).
mod coat;
mod gpu;
mod limit;
mod plan;
mod rows;
mod shade;

use super::{Ctx, RayImages, eye::Eye, figures::Skins, pipes::meshed};
use crate::{GroomDesc, I_UNSEEN, Instance, Level, Resources, View};
use anyhow::Result;
use coat::Wardrobe;
use glam::Vec3;
use gpu::{ARGS, BEAD, HairGpu, HairPush, NONE};
use limit::Limit;
use plan::Share;
use rows::{give, shadows, steps};
use shade::{Shade, TILES};
use skald_gpu::{Attach, Buffer, Cmd, Gpu, Image, ImageDesc, Pipe, PipeDesc, Pipelines, vk};
use std::{collections::BTreeSet, sync::Arc};

/// Mehr behaarte Flächen zeichnet kein Bild, die fernsten bleiben glatt. Ihre Nummer muss in ein Byte passen
const MOST: usize = 200;

/// Eine Fläche, deren Haare von hier aus zu sehen sind
struct Near {
    thing: usize,
    skin: u32,
    slot: u32,
    material: u32,
    groom: GroomDesc,
    /// Größe der Figur, Abstand, Bildpunkte je Meter
    scale: f32,
    dist: f32,
    px: f32,
}
/// Was dieses Bild zu tun hat. Die Liste auf der Karte: erst alles im Bild, dahinter dasselbe für die Sonne
struct Job {
    all: u64,
    rows: Vec<HairGpu>,
    fields: u32,
    suns: u32,
    /// Zeilen, deren Haare erst gepflanzt werden, und welche ihre Führungen suchen
    seed: Vec<u32>,
    bind: Vec<(u32, [u32; 2])>,
    args: Option<Arc<Buffer>>,
}
struct Pipes {
    seed: Pipe,
    bind: Pipe,
    comb: Pipe,
    grow: Pipe,
    args: Pipe,
    draw: Pipe,
    resolve: Pipe,
}
pub struct Hair {
    pipes: Pipes,
    shade: Shade,
    kept: Wardrobe,
    near: Vec<Near>,
    /// Zählt Bilder dieser Kamera
    turn: u64,
    quality: Level,
    limit: Limit,
    beads: Option<Buffer>,
    args: Option<Arc<Buffer>>,
    /// Je Bildpunkt sein Haar
    ids: Option<Image>,
    job: Option<Job>,
}
impl Hair {
    pub fn new(pl: &mut Pipelines) -> Self {
        let mut step = |file, entry| pl.later(PipeDesc::compute(file, entry));
        let pipes = Pipes {
            seed: step("hair_seed.slang", "hair_seed"),
            bind: step("hair_seed.slang", "hair_bind"),
            comb: step("hair_comb.slang", "hair_comb"),
            grow: step("hair_grow.slang", "hair_grow"),
            args: step("hair_grow.slang", "hair_args"),
            resolve: step("hair_resolve.slang", "hair_resolve"),
            draw: pl.later(meshed("hair", "hair_draw.slang", ["ms_hair", "fs_hair"], vk::Format::R32_UINT, false)),
        };
        Self {
            pipes,
            shade: Shade::new(pl),
            kept: Default::default(),
            near: vec![],
            turn: 0,
            quality: Level::Off,
            limit: Default::default(),
            beads: None,
            args: None,
            ids: None,
            job: None,
        }
    }
    /// Vor dem Verteilen der verformten Ecken: Wessen Haare sind in diesem Bild zu sehen? Diese Figuren brauchen die
    /// Ecken ihres nahen Strahlennetzes
    pub fn begin(
        &mut self,
        pl: &mut Pipelines,
        res: &Resources,
        things: &[Instance],
        eye: &Eye,
        q: Level,
    ) -> Result<BTreeSet<u32>> {
        self.turn += 1;
        self.quality = q;
        self.near.clear();
        self.job = None;
        if q == Level::Off || !res.has_grooms() {
            self.kept.clear();
            self.shade.clear();
            (self.beads, self.args, self.ids) = (None, None, None);
            return Ok(Default::default());
        }
        for (thing, i) in things.iter().enumerate().filter(|(_, i)| i.flags & I_UNSEEN == 0) {
            let (Some(skin), Some((pos, scale))) = (i.skinned, i.spot(eye.pos)) else { continue };
            let m = &res.meshes[i.mesh as usize];
            // Eine Figur steht auf ihrem Ort, zu ihrem Kopf ist es oft näher
            let high = if i.body.is_empty() { (eye.pos.y - pos.y).max(0.0).min(m.max.y * scale) } else { 0.0 };
            let dist = (pos + Vec3::Y * high).distance(eye.pos);
            let px = plan::per_metre(eye.focal, dist, m.radius * scale);
            for f in res.furry(i).filter(|f| plan::shows(f.groom.length * scale, px)) {
                let (slot, material, groom) = (f.slot, f.material, f.groom.clone());
                self.near.push(Near { thing, skin, slot, material, groom, scale, dist, px });
            }
        }
        self.near.sort_by(|a, b| a.dist.total_cmp(&b.dist));
        self.near.truncate(MOST);
        self.kept.tidy(self.turn);
        if !self.near.is_empty() {
            let p = &self.pipes;
            let own = [p.seed, p.bind, p.comb, p.grow, p.args, p.draw, p.resolve];
            pl.wake(own.into_iter().chain(self.shade.pipes()))?;
        }
        Ok(self.near.iter().map(|n| n.skin).collect())
    }
    /// Haare verteilen und Platz schaffen. Liefert `Frame.hair`: 1 = in diesem Bild wachsen welche. `live`: Das Spiel
    /// läuft und darf nicht stocken
    pub fn plan(
        &mut self,
        gpu: &Gpu,
        cmd: &Cmd,
        res: &Resources,
        (v, things, skins): (&View, &[Instance], &Skins),
        eye: &Eye,
        live: bool,
    ) -> Result<f32> {
        let near = std::mem::take(&mut self.near);
        let pool = res.pool.as_ref().map_or(0, |b| b.addr);
        let (mut rows, mut shares, mut seed, mut bind) = (vec![], vec![], vec![], vec![]);
        for n in &near {
            let i = &things[n.thing];
            let m = &res.meshes[i.mesh as usize];
            let Some(skin) = skins.get(&n.skin).filter(|s| s.seen && s.count >= m.turf_need()) else { continue };
            let Some(k) = self.kept.find(gpu, m, n.slot, &n.groom, self.turn)? else { continue };
            let row = rows.len() as u32;
            let c = self.kept.coat(k);
            let (guides, tris, grown) = (c.guides, c.tris, c.grown);
            let (seat, fresh) = self.kept.seat(gpu, (n.skin, n.slot), (m.key, guides), self.turn)?;
            let todo = self.kept.grow(k, live);
            let sums = if todo.seed { cmd.data(&self.kept.planted(k)) } else { 0 };
            seed.extend(todo.seed.then_some(row));
            bind.extend(todo.bind.map(|b| (row, b)));
            let c = self.kept.coat(k);
            let (wide, long) = (c.gpu.width * n.scale, c.gpu.length * n.scale);
            let size = 2.0 * (m.radius * n.scale + long) * eye.focal / n.dist.max(0.25);
            let seen = plan::in_view(eye.res.to_array(), size, c.open);
            let share = plan::wants(grown, wide, long, n.px, 1.0 - i.dissolve.abs(), c.gpu.curl > 0.0);
            shares.push((Share { seen, ..share }, wide * n.px));
            let (pos, _) = i.spot(eye.pos).unwrap_or_default();
            let up = if i.body.is_empty() { m.center.y * n.scale } else { 0.0 };
            rows.push(HairGpu {
                verts: m.gpu.verts,
                idx: m.gpu.rt_idx,
                now: pool + skin.at,
                sums,
                strands: c.strands.addr,
                spots: c.spots.addr,
                bends: seat,
                beads: 0,
                args: 0,
                g: c.gpu,
                ball: c.ball,
                tris,
                grown,
                guides,
                // Mehr sind noch nicht so weit
                count: c.bound,
                segs: plan::SEGS,
                wider: 1.0,
                scale: n.scale,
                thing: n.thing as u32,
                material: n.material,
                steps: steps(v.dt),
                fresh: (fresh || res.skinned[n.skin as usize].fresh) as u32,
                sun: NONE,
                mid: (pos + Vec3::Y * up).to_array(),
                reach: m.radius * n.scale * 1.15 + long,
                focal: eye.focal,
                room: 0,
                pad: 0,
            });
        }
        if rows.is_empty() {
            return Ok(0.0);
        }
        let grows = !seed.is_empty() || !bind.is_empty();
        plan::fit(&mut shares, self.limit.most(gpu, self.quality, live, grows));
        for (r, (s, _)) in rows.iter_mut().zip(&shares) {
            give(r, s);
        }
        let fields = rows.len() as u32;
        shadows(&mut rows, &shares, shade::strands(self.quality));
        let suns = rows.len() as u32 - fields;
        self.shade.fit(gpu, suns > 0)?;
        self.place(gpu, &mut rows)?;
        let all = cmd.data(&rows);
        self.job = Some(Job { all, rows, fields, suns, seed, bind, args: self.args.clone() });
        Ok(1.0)
    }
    /// Jeder Zeile ihr Stück im Speicher für Punkte und Befehle
    fn place(&mut self, gpu: &Gpu, rows: &mut [HairGpu]) -> Result<()> {
        let need = rows.iter().map(|r| r.beads()).sum::<u64>().max(1) * BEAD;
        if self.beads.as_ref().is_none_or(|b| b.size < need) {
            // Etwas Luft, sonst wächst er in jedem Bild, in dem eine Figur näher kommt
            self.beads = Some(gpu.gpu_buffer("hair points", (need + need / 2).next_multiple_of(1 << 20))?);
        }
        if self.args.is_none() {
            self.args = Some(Arc::new(gpu.gpu_buffer("hair lists", (MOST + TILES) as u64 * ARGS)?));
        }
        let (Some(beads), Some(args)) = (&self.beads, &self.args) else { return Ok(()) };
        let mut at = 0;
        for (n, r) in rows.iter_mut().enumerate() {
            (r.beads, r.args) = (beads.addr + at, args.addr + n as u64 * ARGS);
            at += r.beads() * BEAD;
        }
        Ok(())
    }
    /// Nach der Geometrie, vor dem Licht
    pub fn record(&mut self, cmd: &mut Cmd, gpu: &Gpu, x: &Ctx, g: &RayImages) -> Result<()> {
        let (Some(job), t) = (&self.job, x.t) else { return Ok(()) };
        if self.ids.as_ref().is_none_or(|i| [i.w(), i.h()] != t.res) {
            self.ids = Some(gpu.image(&ImageDesc::d2("hair", vk::Format::R32_UINT, t.res[0], t.res[1]).color())?);
        }
        let (Some(ids), Some(args)) = (&self.ids, &job.args) else { return Ok(()) };
        let push = HairPush::new(x, g, job.all, ids.tex, self.shade.tex());
        let (p, pl) = (&self.pipes, x.pl);
        let run = |cmd: &Cmd, pipe: Pipe, n: usize, first: u32, count: u32| {
            let q = HairPush { n: n as u32, first, count, ..push };
            cmd.dispatch(pl.get(pipe), &q, [count.div_ceil(64).max(1), 1, 1]);
        };
        cmd.scope("hair", |cmd| {
            cmd.fill(args, 0, args.size, 0);
            for n in &job.seed {
                run(cmd, p.seed, *n as usize, 0, job.rows[*n as usize].grown);
            }
            if !job.seed.is_empty() {
                cmd.barrier();
            }
            for (n, [first, count]) in &job.bind {
                run(cmd, p.bind, *n as usize, *first, *count);
            }
            if !job.bind.is_empty() {
                cmd.barrier();
            }
            for (n, r) in job.rows.iter().take(job.fields as usize).enumerate() {
                run(cmd, p.comb, n, 0, r.guides);
            }
            cmd.barrier().sampled(&[&t.hzb]);
            for (n, r) in job.rows.iter().enumerate().filter(|(_, r)| r.count > 0) {
                run(cmd, p.grow, n, 0, r.count);
            }
            cmd.barrier();
            cmd.dispatch(pl.get(p.args), &push, [job.rows.len() as u32, 1, 1]);
            cmd.barrier();
            let depth = Attach { img: &t.depth[x.cur], clear: None };
            cmd.render(&[Attach { img: ids, clear: Some([0.0; 4]) }], Some(depth), |c| {
                for n in 0..job.fields {
                    c.bind(pl.get(p.draw), &HairPush { n, ..push });
                    c.mesh_tasks_indirect(args, n as u64 * ARGS + 4);
                }
            });
            cmd.sampled(&[ids, &t.depth[x.cur]]);
            cmd.storage(&g.surface(&t.motion, x.cur));
            cmd.dispatch_px(pl.get(p.resolve), &push, t.res[0], t.res[1]);
            self.shade.draw(cmd, x, job, &push);
        });
        Ok(())
    }
    /// Nach dem Entrauschen: Schatten der Haare aufeinander und auf der Haut
    pub fn shade(&self, cmd: &mut Cmd, x: &Ctx, g: &RayImages) {
        let Some(job) = &self.job else { return };
        self.shade.apply(cmd, x, g, job, &HairPush::new(x, g, job.all, 0, self.shade.tex()));
    }
}
