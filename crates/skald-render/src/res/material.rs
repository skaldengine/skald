use super::{
    DecalDesc, LayerDesc, MaterialDesc, Resources, TexSet,
    clear::clear,
    fabric,
    flags::{CUTOUT, FLESH, FUR, GLASS, SECOND, STICKER, contact, flags, hex, pane, relief, sunk, tarred, wear},
    groom,
    own::PIERCED,
    paint, rich, skin, stack,
};
use crate::gpu_types::{LayerGpu, MaterialGpu};
use anyhow::{Result, bail};
use bytemuck::Zeroable;
use std::collections::{BTreeMap, HashMap};

impl Resources {
    pub fn learn(&mut self, new: Vec<(String, MaterialDesc)>) -> Result<()> {
        let new: Vec<_> = new.into_iter().filter(|n| self.more.iter().all(|m| m.0 != n.0)).collect();
        if new.is_empty() {
            return Ok(());
        }
        let own = self.descs[..self.descs.len().saturating_sub(self.more.len())].to_vec();
        self.more.extend(new);
        self.set_materials(&own)
    }
    pub fn set_materials(&mut self, descs: &[(String, MaterialDesc)]) -> Result<()> {
        let descs = &[descs, &self.more].concat()[..];
        let own = self.own.shelf.fit_all(descs)?;
        if self.smooth.is_none() && descs.iter().any(|d| d.1.any_smooth()) {
            self.smooth = Some(self.smooth_set()?);
        }
        let mut out = vec![];
        let mut ids = HashMap::new();
        for (name, d) in descs {
            ids.insert(name.clone(), out.len() as u32);
            out.push(self.material(name, d)?);
        }
        self.stacks(descs, &mut out)?;
        let kinds = CUTOUT | STICKER | GLASS | FUR | SECOND | FLESH;
        let cut = |m: &[MaterialGpu]| m.iter().map(|m| m.flags & kinds).collect::<Vec<_>>();
        if self.material_ids != ids || cut(&self.materials[..self.material_ids.len()]) != cut(&out[..descs.len()]) {
            self.meshes.iter_mut().for_each(|m| m.linked = false);
            self.dirty = true;
            self.edition += 1;
        }
        out.iter_mut().zip(descs).for_each(|(m, d)| rich::mark(m, self.reads(&d.1)));
        self.rich = out[..descs.len()].iter().any(rich::needs);
        self.own_rich = out[..descs.len()].iter().any(rich::needs_own);
        self.mirrors = out[..descs.len()].iter().any(rich::sees_far);
        self.fine = descs.iter().any(|d| d.1.may_be_fine());
        self.grooms = descs.iter().filter(|d| d.1.groom.is_some()).count();
        self.own.set(own);
        self.materials = out;
        self.material_ids = ids;
        self.descs = descs.to_vec();
        self.new_materials = true;
        self.looks += 1;
        Ok(())
    }
    pub(super) fn relink(&mut self, set: &str) -> Result<()> {
        for i in 0..self.descs.len() {
            let (name, d) = &self.descs[i];
            if d.every_layer().any(|l| l.set == set) {
                let (at, n) = (self.materials[i].stack, self.materials[i].stack_n);
                let ends = stack::ends(&d.layers);
                self.materials[i] = MaterialGpu { stack: at, stack_n: n, ends, ..self.material(name, d)? };
                let reads = self.reads(d);
                rich::mark(&mut self.materials[i], reads);
                for (k, l) in d.layers.iter().enumerate() {
                    self.materials[at as usize + k] = stack::row(l, self.layer(name, d, &l.a)?.0);
                }
                self.new_materials = true;
                self.looks += 1;
            }
        }
        Ok(())
    }

    fn stacks(&self, descs: &[(String, MaterialDesc)], out: &mut Vec<MaterialGpu>) -> Result<()> {
        for (i, (name, d)) in descs.iter().enumerate() {
            stack::check(name, &d.layers)?;
            (out[i].stack, out[i].stack_n) = (out.len() as u32, d.layers.len() as u32);
            out[i].ends = stack::ends(&d.layers);
            for l in &d.layers {
                out.push(stack::row(l, self.layer(name, d, &l.a)?.0));
            }
        }
        Ok(())
    }

    fn material(&self, name: &str, d: &MaterialDesc) -> Result<MaterialGpu> {
        let (mut a, s) = if d.bare() { no_layer(&d.a, self.smooth.as_ref()) } else { self.layer(name, d, &d.a)? };
        let (lack, cloth) = (d.painted(), d.fabric.as_ref());
        if let Some(color) = lack.as_ref().map(|p| p.color).or(cloth.map(|c| c.color)) {
            for (t, c) in a.tint.iter_mut().zip(color) {
                *t *= c;
            }
        }
        let b = match &d.b {
            Some(b) => self.layer(name, d, b)?.0,
            None => a,
        };
        let c = match &d.c {
            Some(c) => self.layer(name, d, c)?.0,
            None => LayerGpu { tile: 0.0, ..a },
        };
        let hair = d.groom.as_ref().filter(|_| d.special.is_empty()).map_or([1.0; 3], |g| g.mean());
        let mut row = d.groom.as_ref().map_or_else(|| clear(name, d), |g| Ok(groom::spots(g)))?;
        if let Some(s) = &d.skin {
            skin::add(name, s, &mut row)?;
        }
        if d.mirror_reach > 0.0 {
            row.thick = d.mirror_reach;
        }
        let whole = MaterialGpu {
            a,
            b,
            c,
            emissive: d.emissive,
            flags: flags(name, d)? | if self.is_pierced(d) { PIERCED } else { 0 },
            mean: [0, 1, 2].map(|i| s.mean[i] * a.tint[i] * hair[i]),
            mean_rough: match cloth {
                Some(c) if d.bare() => 0.34 + 0.66 * c.soft,
                _ => s.mean_rough * d.a.rough,
            },
            mean_metal: lack.as_ref().map_or(s.mean_metal * d.a.metal, |p| p.metal),
            sss: d.sss,
            folds: d.folds.unwrap_or((d.cloth && cloth.is_none()) as u8 as f32),
            sparkle: d.sparkle,
            blend_sharp: d.blend,
            snow_scale: d.snow,
            glow_mask: d.glow_mask,
            wear: wear(d),
            moss: d.moss,
            contact: contact(d),
            vary: if lack.is_some() { 0.0 } else { d.vary.clamp(0.0, 1.0) },
            stack: 0,
            stack_n: 0,
            relief: relief(d),
            pane: pane(d),
            rain: d.rain,
            ends: 0.0,
            glass: row,
            paint: match (&lack, cloth, &d.groom) {
                (Some(p), ..) => paint::row(name, p)?,
                (None, Some(c), _) => fabric::row(name, c, d.bare())?,
                (None, None, Some(g)) => groom::row(name, g)?,
                (None, None, None) => tarred(d),
            },
        };
        let a = LayerGpu { pom: if d.shader_paints { 0.0 } else { a.pom }, ..a };
        Ok(if self.gpu.draws_with_rays() { MaterialGpu { a, ..whole } } else { sunk(whole) })
    }

    fn layer(&self, name: &str, d: &MaterialDesc, l: &LayerDesc) -> Result<(LayerGpu, TexSet)> {
        let s = match self.sets.get(&l.set).or(self.smooth.as_ref().filter(|_| l.set.is_empty())) {
            Some(s) => *s,
            None if self.partial => self.sets.values().next().copied().unwrap_or_default(),
            None => {
                let mut k: Vec<_> = self.sets.keys().collect();
                k.sort();
                bail!("Material '{name}': texture set '{}' is missing. Available: {k:?}", l.set)
            }
        };
        Ok((
            LayerGpu {
                base: s.ids[0],
                norm: s.ids[1],
                orm: s.ids[2],
                tile: 1.0 / l.size,
                tint: [l.tint[0], l.tint[1], l.tint[2], l.detail],
                rough: l.rough,
                metal: l.metal,
                bump: l.bump,
                pom: l.depth,
                hex: hex(d, l),
                relief: l.relief.clamp(0.0, 0.5),
                bump_far: l.bump_far.max(0.0),
            },
            s,
        ))
    }

    pub(crate) fn looks(&self) -> u32 {
        self.looks
    }
    pub(crate) fn decal(&self, name: &str) -> Option<(u32, DecalDesc)> {
        let id = *self.material_ids.get(name)?;
        Some((id, self.descs[id as usize].1.decal.clone()?))
    }
    pub(crate) fn has_decals(&self) -> bool {
        self.descs.iter().any(|d| d.1.decal.is_some())
    }
    pub(crate) fn painted(&self, names: &[String], paint: &BTreeMap<String, String>) -> Vec<u32> {
        let id = |n: &String| self.material_ids.get(n);
        names.iter().map(|n| paint.get(n).and_then(id).or_else(|| id(n)).copied().unwrap_or(0)).collect()
    }
    pub(super) fn flags(&self, names: &[String]) -> Vec<u32> {
        names.iter().map(|n| self.material_ids.get(n).map_or(0, |i| self.materials[*i as usize].flags)).collect()
    }

    pub fn any_skin(&self) -> bool {
        self.meshes.iter().any(|m| m.flesh && m.buf.is_some())
    }
    pub(super) fn flesh(&self, names: &[String]) -> bool {
        names.iter().any(|n| self.material_ids.get(n).is_some_and(|i| self.materials[*i as usize].flags & FLESH != 0))
    }
    pub(super) fn cut(&self, names: &[String]) -> bool {
        self.flags(names).iter().any(|f| f & CUTOUT != 0)
    }
    pub(super) fn sticks(&self, names: &[String]) -> bool {
        self.flags(names).iter().any(|f| f & STICKER != 0)
    }
}

fn no_layer(l: &LayerDesc, smooth: Option<&TexSet>) -> (LayerGpu, TexSet) {
    let [base, norm, orm] = smooth.map_or([0; 3], |s| s.ids);
    let mut a = LayerGpu { base, norm, orm, tile: 1.0, tint: [1.0; 4], rough: 1.0, hex: -1.0, ..LayerGpu::zeroed() };
    let mut s = TexSet { mean: [1.0; 3], mean_rough: 0.3, ..Default::default() };
    if l.set.is_empty() {
        a.tint[..3].copy_from_slice(&l.tint);
        (a.rough, a.metal, s.mean_rough, s.mean_metal) = (l.rough, l.metal, 1.0, 1.0);
    }
    (a, s)
}
