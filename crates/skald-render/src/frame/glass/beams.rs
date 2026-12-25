//! Lichtbündel hinter Gläsern und Kristallen. Jedes Ding behält sein Gitter, erneuert werden in jedem Bild nur wenige.
use super::{
    Push,
    scan::{Caster, lamp},
};
use crate::frame::{
    Ctx,
    pipes::{F16, overlay},
};
use glam::Vec3;
use skald_gpu::{Attach, Buffer, Cmd, Pipe, Pipelines};

/// Strahlen je Kante, wie in glass_beams.slang
const EDGE: u32 = 97;
const SIZE: u64 = (EDGE * EDGE) as u64 * 32;
/// Gitter auf einmal, und wie viele davon ein Bild erneuert
const SLOTS: usize = 16;
const TURNS: usize = 3;

/// Ein Gitter: von welchem Ding, von welchem Licht, und wie alles stand, als es entstand
#[derive(Clone, Copy)]
struct Slot {
    mesh: u32,
    /// Lampe oder Sonne
    lamp: bool,
    mid: Vec3,
    from: Vec3,
    size: f32,
    /// Bild, in dem es zuletzt entstand. None: noch nie
    at: Option<u64>,
    used: bool,
}
pub struct Beams {
    pub(super) trace: Pipe,
    draw: Pipe,
    /// Entsteht mit dem ersten Glas
    buf: Option<Buffer>,
    slots: [Option<Slot>; SLOTS],
    n: u64,
}
/// Was ein Gitter in diesem Bild braucht
struct Want {
    slot: usize,
    id: u32,
    light: Vec3,
    moved: f32,
}

impl Beams {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            trace: pl.later(skald_gpu::PipeDesc::compute("glass.slang", "trace_beams")),
            draw: pl.add(overlay("beams", "glass_net.slang", ["beams_vs", "beams_fs"], F16)),
            buf: None,
            slots: [None; SLOTS],
            n: 0,
        }
    }
    pub fn forget(&mut self) {
        self.slots = [None; SLOTS];
    }

    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, casters: &[Caster], base: &Push) {
        self.n += 1;
        let mut all = self.wants(x, casters);
        self.slots.iter_mut().for_each(|s| *s = s.filter(|s| s.used));
        if all.is_empty() {
            return;
        }
        if self.buf.is_none() {
            self.buf = cmd.gpu.gpu_buffer("glass beams", SIZE * SLOTS as u64).ok();
        }
        let Some(addr) = self.buf.as_ref().map(|b| b.addr) else { return };
        cmd.scope("glass beams", |cmd| {
            let push = |s: &Slot, w: &Want| Push {
                beams: addr + SIZE * w.slot as u64,
                id: w.id,
                from: s.from.into(),
                size: if s.lamp { -s.size } else { s.size },
                mid: s.mid.into(),
                reach: 12.0,
                light: w.light.into(),
                ..*base
            };
            // Neues zuerst, dann was sich am weitesten bewegt hat, dann das Älteste
            let age =
                |s: &Self, w: &Want| s.slots[w.slot].unwrap().at.map_or(f32::MAX, |a| w.moved * 1e4 + (s.n - a) as f32);
            all.sort_by(|a, b| age(self, b).total_cmp(&age(self, a)));
            for w in all.iter().take(TURNS) {
                let s = self.slots[w.slot].as_mut().unwrap();
                s.at = Some(self.n);
                cmd.dispatch_px(x.pl.get(self.trace), &push(s, w), EDGE, EDGE);
            }
            cmd.barrier();
            all.sort_by_key(|w| w.slot);
            cmd.render(&[Attach { img: &x.t.hdr[x.cur], clear: None }], None, |c| {
                for w in &all {
                    let s = self.slots[w.slot].unwrap();
                    if s.at.is_some() {
                        c.bind(x.pl.get(self.draw), &push(&s, w));
                        c.draw((EDGE - 1) * (EDGE - 1) * 6, 1);
                    }
                }
            });
        });
    }

    /// Die nächsten Dinge mit Sonne und hellster Lampe auf die Gitter verteilen
    fn wants(&mut self, x: &Ctx, casters: &[Caster]) -> Vec<Want> {
        let v = x.v;
        let (sa, sh) = (v.env.sun_angle.to_radians(), v.env.sun_height.to_radians());
        let sun = Vec3::new(sa.cos() * sh.cos(), sh.sin(), sa.sin() * sh.cos());
        let glow = Vec3::from(v.env.sun_color) * v.env.sun_strength;
        self.slots.iter_mut().flatten().for_each(|s| s.used = false);
        let mut out = vec![];
        for c in casters {
            let lit = lamp(&v.lights, c.mid).map(|k| &v.lights[k]).filter(|l| l.pos.distance(c.mid) > c.r * 1.1);
            let lamp = lit.map(|l| (true, l.pos, l.color / l.pos.distance_squared(c.mid)));
            for (lamp, from, light) in lamp.into_iter().chain((glow.element_sum() > 0.0).then_some((false, sun, glow)))
            {
                let new = Slot { mesh: c.mesh, lamp, mid: c.mid, from, size: c.r, at: None, used: true };
                let Some((slot, moved)) = self.place(new) else { return out };
                out.push(Want { slot, id: c.id, light, moved });
            }
        }
        out
    }
    /// Das bisherige Gitter dieses Dings, sonst ein freies. Dazu, wie weit es sich bewegt hat
    fn place(&mut self, new: Slot) -> Option<(usize, f32)> {
        let same = |s: &Slot| !s.used && s.mesh == new.mesh && s.lamp == new.lamp && s.mid.distance(new.mid) < 0.6;
        let far = |k: &usize| self.slots[*k].map_or(f32::MAX, |s| s.mid.distance(new.mid));
        let old =
            (0..SLOTS).filter(|k| self.slots[*k].is_some_and(|s| same(&s))).min_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(k) = old {
            let s = self.slots[k].as_mut().unwrap();
            let moved = s.mid.distance(new.mid) + s.from.distance(new.from);
            *s = Slot { at: s.at, ..new };
            return Some((k, moved));
        }
        let k = (0..SLOTS).find(|k| self.slots[*k].is_none_or(|s| !s.used))?;
        self.slots[k] = Some(new);
        Some((k, 0.0))
    }
}
