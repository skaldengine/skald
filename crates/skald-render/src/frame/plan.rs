//! Straßen und Farbkarten auf dem Boden: Das Gitter bleibt auf der Karte liegen, nur geänderte Zeilen reisen dorthin.
use super::kept::Kept;
use crate::{Plan, res::Resources};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use skald_gpu::{Buffer, Cmd, Gpu};
use std::sync::Arc;

/// So viele Punkte höchstens je Bild. Der Rest kommt im nächsten
const PIECE: u32 = 1 << 19;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct StripGpu {
    material: u32,
    half_width: f32,
    rut: f32,
    color: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PlanGpu {
    grid: u64,
    strips: u64,
    colors: u64,
    lines: u64,
    from: [f32; 2],
    per_m: f32,
    w: u32,
    h: u32,
    color_from: [f32; 2],
    color_per_m: f32,
    cw: u32,
    ch: u32,
    lines_n: u32,
    pad: u32,
    lines_box: [f32; 4],
}
#[derive(Default)]
pub struct Plans {
    buf: Option<Buffer>,
    id: u64,
    version: u64,
    /// Zeilen, die noch fehlen
    open: Option<(u32, u32)>,
    colors: Kept<u32>,
    /// Adresse für dieses Bild, 0 = kein Plan
    pub now: u64,
}
impl Plans {
    pub fn follow(&mut self, gpu: &Arc<Gpu>, cmd: &Cmd, res: &Resources, p: Option<&Plan>) -> Result<()> {
        self.now = 0;
        let Some(p) = p.filter(|p| p.w > 1 && p.h > 1) else {
            self.buf.take().into_iter().for_each(|b| gpu.destroy_buffer(b));
            (self.id, self.colors) = (0, Kept::default());
            return Ok(());
        };
        let size = p.grid.len() as u64 * 4;
        if self.buf.is_none() || self.id != p.id || self.buf.as_ref().is_some_and(|b| b.size < size) {
            let b = gpu.buffer_with("plan", &p.grid)?;
            self.buf.replace(b).into_iter().for_each(|b| gpu.destroy_buffer(b));
            (self.id, self.version, self.open) = (p.id, p.version, None);
        }
        let Some(b) = &self.buf else { return Ok(()) };
        if self.version != p.version {
            let (a, z) = p.since(self.version).unwrap_or((0, p.h - 1));
            let was = self.open.unwrap_or((u32::MAX, 0));
            self.open = Some((was.0.min(a), was.1.max(z)));
            self.version = p.version;
        }
        if let Some((a, z)) = self.open.filter(|o| o.0 <= o.1) {
            let n = (PIECE / p.w).max(1).min(z - a + 1);
            let at = (a * p.w) as usize;
            cmd.barrier();
            cmd.upload(b, at as u64 * 4, &p.grid[at..at + (n * p.w) as usize]);
            cmd.barrier();
            self.open = Some((a + n, z)).filter(|o| o.0 <= o.1);
        }
        let mats: Vec<u32> = p.looks.iter().map(|n| res.material_ids.get(n).copied().unwrap_or(u32::MAX)).collect();
        let mut strips: Vec<StripGpu> = p
            .strips
            .iter()
            .map(|s| StripGpu {
                material: s.look.and_then(|l| mats.get(l as usize).copied()).unwrap_or(u32::MAX),
                half_width: s.half_width,
                rut: s.rut,
                color: s.color,
            })
            .collect();
        if strips.is_empty() {
            strips.push(StripGpu { material: u32::MAX, half_width: 0.0, rut: 0.0, color: 0 });
        }
        let mut d = PlanGpu {
            grid: b.addr,
            strips: cmd.data(&strips),
            from: p.from.into(),
            per_m: p.per_m,
            w: p.w,
            h: p.h,
            lines_n: p.lines.len() as u32,
            ..Zeroable::zeroed()
        };
        if let Some(c) = &p.colors {
            d.colors = self.colors.at(cmd, &c.data)?;
            (d.color_from, d.color_per_m, d.cw, d.ch) = (c.from.into(), c.per_m, c.w, c.h);
        }
        if !p.lines.is_empty() {
            d.lines = cmd.data(&p.lines);
            let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
            for l in &p.lines {
                let r = Vec2::splat(l.width + 2.0);
                for e in [Vec2::from(l.a), Vec2::from(l.b)] {
                    (lo, hi) = (lo.min(e - r), hi.max(e + r));
                }
            }
            d.lines_box = [lo.x, lo.y, hi.x, hi.y];
        }
        self.now = cmd.data(&[d]);
        Ok(())
    }
}
