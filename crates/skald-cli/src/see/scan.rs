use crate::{
    engine::{Engine, Eye, Img},
    see::{
        cast::cast,
        flat::owner::{Owners, owners},
        flip::color,
        judge::place,
        space::Shelf,
    },
};
use anyhow::Result;
use glam::Vec3;
use skald_core::world::World;
use skald_render::Seen;
use std::collections::BTreeMap;

pub struct Scan {
    pub seen: Seen,
    pub img: Option<Img>,
    pub tall: u32,
    pub lit: bool,
    pub owner: Vec<u32>,
    pub things: BTreeMap<u32, Thing>,
    pub ahead: Vec3,
    pub flat: Option<Owners>,
}
#[derive(Clone, Debug)]
pub struct Thing {
    pub px: u32,
    pub rect: [u32; 4],
    mid: [f64; 2],
    pub near: f32,
    lab: [f64; 3],
    pub sun: f32,
}
impl Thing {
    pub fn light(&self) -> f32 {
        (self.lab[0] / self.px as f64) as f32
    }
    pub fn lab(&self) -> [f32; 3] {
        self.lab.map(|v| (v / self.px as f64) as f32)
    }
    pub fn at(&self, s: &Scan) -> String {
        let [x, y] = self.mid.map(|v| v / self.px as f64);
        place(x as f32 / s.seen.w as f32, y as f32 / s.seen.h as f32)
    }
}

impl Scan {
    pub fn new(e: &mut Engine, eye: &Eye, frames: u32, shelf: &mut Shelf) -> Result<Self> {
        let img = bare(e, |e| {
            e.calm_down(eye, frames, true)?;
            (!e.gpu.is_paper()).then(|| e.capture()).transpose()
        })?;
        if e.flat.is_some() || e.gpu.draws_with_rays() {
            return Self::of(e, img);
        }
        let (seen, owner) = cast(e, eye, shelf)?;
        Ok(Self::with(e, seen, owner, img, None))
    }
    fn with(e: &Engine, seen: Seen, owner: Vec<u32>, img: Option<Img>, flat: Option<Owners>) -> Self {
        let ahead = if flat.is_some() { Vec3::NEG_Z } else { seen.ahead() };
        let tall = img.as_ref().map_or(e.size[1], |i| i.h);
        let lit = flat.is_none() && e.gpu.draws_with_rays();
        let mut s = Self { seen, img, tall, lit, owner, things: BTreeMap::new(), ahead, flat };
        s.count();
        s
    }
    pub fn of(e: &Engine, img: Option<Img>) -> Result<Self> {
        if let Some((cam, v)) = &e.flat {
            let (seen, o) = owners(v, cam);
            return Ok(Self::with(e, seen, o.owner.clone(), img, Some(o)));
        }
        let seen = e.r.seen()?;
        let ids = drawn(e);
        let owner: Vec<u32> = seen.thing.iter().map(|t| ids.get(*t as usize).copied().unwrap_or(0)).collect();
        Ok(Self::with(e, seen, owner, img, None))
    }
    fn count(&mut self) {
        let mut all: BTreeMap<u32, Thing> = BTreeMap::new();
        for y in 0..self.seen.h {
            for x in 0..self.seen.w {
                let i = (y * self.seen.w + x) as usize;
                if self.owner[i] == 0 {
                    continue;
                }
                let t = all.entry(self.owner[i]).or_insert(Thing {
                    px: 0,
                    rect: [x, y, x, y],
                    mid: [0.0; 2],
                    near: f32::MAX,
                    lab: [0.0; 3],
                    sun: 0.0,
                });
                t.px += 1;
                t.rect = [t.rect[0].min(x), t.rect[1].min(y), t.rect[2].max(x), t.rect[3].max(y)];
                t.mid = [t.mid[0] + x as f64, t.mid[1] + y as f64];
                t.near = t.near.min(self.seen.depth[i]);
                t.sun += self.seen.sun[i].clamp(0.0, 1.0);
                let l = self.lab(x, y);
                (0..3).for_each(|c| t.lab[c] += l[c] as f64);
            }
        }
        all.values_mut().for_each(|t| t.sun /= t.px as f32);
        self.things = all;
    }
    pub fn lab(&self, x: u32, y: u32) -> [f32; 3] {
        let (Some(i), s) = (&self.img, &self.seen) else { return [0.0; 3] };
        let (x, y) = ((x * i.w + i.w / 2) / s.w, (y * i.h + i.h / 2) / s.h);
        let p = &i.px[((y.min(i.h - 1) * i.w + x.min(i.w - 1)) * 4) as usize..][..3];
        color::lab([0, 1, 2].map(|k| color::linear(p[k] as f32 / 255.0)))
    }
    pub fn high(&self) -> f32 {
        self.flat.as_ref().map_or(0.0, |f| f.high)
    }
    pub fn owner_at(&self, x: u32, y: u32) -> u32 {
        self.owner[(y * self.seen.w + x) as usize]
    }
    pub fn share(&self, px: u32) -> f32 {
        px as f32 / self.owner.len() as f32
    }
    pub fn sky(&self) -> f32 {
        self.share(self.owner.iter().filter(|o| **o == 0).count() as u32)
    }
    pub fn contrast(&self, id: u32) -> Option<f32> {
        let t = self.things.get(&id).filter(|_| self.img.is_some())?;
        let [w, h] = [self.seen.w as i32, self.seen.h as i32];
        let k = (((t.rect[2] - t.rect[0]).max(t.rect[3] - t.rect[1]) as f32 * 0.12) as i32).clamp(3, 60);
        let (mut around, mut n) = ([0.0f64; 3], 0.0);
        for y in (t.rect[1] as i32 - k).max(0)..(t.rect[3] as i32 + k + 1).min(h) {
            for x in (t.rect[0] as i32 - k).max(0)..(t.rect[2] as i32 + k + 1).min(w) {
                let own = |dx: i32, dy: i32| {
                    let (x, y) = (x + dx, y + dy);
                    x >= 0 && y >= 0 && x < w && y < h && self.owner_at(x as u32, y as u32) == id
                };
                let ring = !own(0, 0) && [(k, 0), (-k, 0), (0, k), (0, -k)].iter().any(|(a, b)| own(*a, *b));
                if ring {
                    let l = self.lab(x as u32, y as u32);
                    (0..3).for_each(|c| around[c] += l[c] as f64);
                    n += 1.0;
                }
            }
        }
        (n > 0.0).then(|| color::hyab(t.lab(), around.map(|v| (v / n) as f32)))
    }
}
pub fn bare<T>(e: &mut Engine, f: impl FnOnce(&mut Engine) -> T) -> T {
    let (ui, fade) = {
        let mut w = e.game.world.borrow_mut();
        (std::mem::take(&mut w.ui.items), std::mem::replace(&mut w.fade, 1.0))
    };
    let out = f(e);
    let mut w = e.game.world.borrow_mut();
    (w.ui.items, w.fade) = (ui, fade);
    drop(w);
    out
}
pub fn drawn(e: &Engine) -> Vec<u32> {
    let w: std::cell::Ref<World> = e.game.world.borrow();
    w.view(&e.r.res.mesh_ids, &e.slots.map).instances.iter().map(|i| i.id).collect()
}
