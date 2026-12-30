use super::{GRASS, Key, RINGS, ring};
use crate::fields::{Seed, Sort, by_place};
use glam::{Quat, Vec3};
use skald_land::{
    Flora, Land,
    desc::{GrassDesc, PlantDesc},
    flora::{Kind, Plant},
};
use std::{collections::HashSet, sync::Arc};

pub struct Sown {
    pub seeds: Vec<Seed>,
    pub rt: bool,
}
pub struct Sower {
    land: Arc<Land>,
    flora: Arc<Flora>,
    first: [Vec<usize>; 2],
}
impl Sower {
    pub fn new(land: Arc<Land>, flora: Arc<Flora>) -> Self {
        let mut at = 0;
        let mut next = |n: usize| {
            at += n;
            at - n
        };
        let grass = flora.grasses.iter().map(|g| next(g.desc.models.len())).collect();
        let plants = flora.kinds.iter().map(|k| next(k.desc.models.len())).collect();
        Self { land, flora, first: [grass, plants] }
    }
    pub fn sorts(&self) -> Vec<Sort> {
        let grass = |g: &GrassDesc, model: &String| Sort {
            model: model.clone(),
            far: g.far.min(GRASS),
            detail: g.detail,
            wind: true,
            rt: false,
            rt_detail: 1.0,
            grass: true,
            reach: 0.3,
        };
        let plant = |k: &PlantDesc, model: &String| Sort {
            model: model.clone(),
            far: k.far,
            detail: k.detail,
            wind: k.wind,
            rt: k.rt,
            rt_detail: k.rt_detail,
            grass: false,
            reach: k.berth(),
        };
        let f = &self.flora;
        let low = f.grasses.iter().flat_map(|g| g.desc.models.iter().map(move |m| grass(&g.desc, m)));
        low.chain(f.kinds.iter().flat_map(|k| k.desc.models.iter().map(move |m| plant(&k.desc, m)))).collect()
    }
    pub fn owners(&self) -> Vec<Option<usize>> {
        let grass = self.flora.grasses.iter().flat_map(|g| g.desc.models.iter().map(|_| None));
        let plants = self.flora.kinds.iter().enumerate();
        grass.chain(plants.flat_map(|(k, kind)| kind.desc.models.iter().map(move |_| Some(k)))).collect()
    }
    pub fn sow(&self, k: Key) -> Sown {
        let (lo, edge) = (k.lo(), RINGS[k.ring as usize].0);
        let (land, flora) = (&*self.land, &*self.flora);
        let (mut seeds, mut rt) = (vec![], false);
        if k.ring == 0 {
            for (g, kind) in flora.grasses.iter().enumerate() {
                let all = flora.grass(land, g, lo, edge);
                let paint = dyed(kind.desc.tint);
                seeds.extend(all.iter().map(|p| seed(p, self.first[0][g], paint)));
            }
        } else {
            let own = |f: &Kind| ring(f.desc.far) == k.ring as usize;
            for p in flora.some(land, lo, lo + edge, &own, &HashSet::new()) {
                let d = &flora.kinds[p.kind as usize].desc;
                rt |= d.rt;
                seeds.push(seed(&p, self.first[1][p.kind as usize], shade(d, p.hue, variation(&p))));
            }
        }
        by_place(&mut seeds);
        Sown { seeds, rt }
    }
}
fn variation(p: &Plant) -> f32 {
    (p.yaw * 7.31 + (p.id % 1009) as f32 * 0.618).fract()
}
fn seed(p: &Plant, first: usize, tint: Option<[f32; 3]>) -> Seed {
    let up = Vec3::new(p.lean.x, (1.0 - p.lean.length_squared()).max(0.05).sqrt(), p.lean.y).normalize();
    let rot = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(p.yaw.to_radians());
    let s = Seed::new(p.pos, rot, p.scale, first + p.model as usize, variation(p));
    if tint.is_none() && p.girth == 1.0 { s } else { s.painted(tint.unwrap_or([1.0; 3]), p.girth) }
}
fn dyed(t: [f32; 3]) -> Option<[f32; 3]> {
    (t != [1.0; 3]).then_some(t)
}
fn shade(d: &PlantDesc, hue: f32, variation: f32) -> Option<[f32; 3]> {
    if d.vary <= 0.0 && d.tint_to.is_none() {
        return dyed(d.tint);
    }
    let own = Vec3::from(d.tint);
    let mix = own.lerp(d.tint_to.map_or(own, Vec3::from), hue);
    let (warm, light) = ((hue * 2.0 - 1.0) * d.vary, ((variation * 5.37).fract() * 2.0 - 1.0) * d.vary);
    let c = mix * (1.0 + 0.4 * light) * Vec3::new(1.0 + 0.35 * warm, 1.0 + 0.1 * warm, 1.0 - 0.4 * warm);
    Some(c.max(Vec3::ZERO).to_array())
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_land::{Sources, desc::LandDesc};
    #[test]
    fn a_plant_says_how_fine_its_shape_for_rays_is() {
        let text = "size = 256\nbase = 5\n[[ground]]\nname = \"meadow\"\nmaterial = {}\n[[biome]]\nfile = \"wood\"\n";
        let wood = "[[plant]]\nname = \"fir\"\nmodels = [\"a\", \"b\"]\nrt_detail = 0.05\n\
                    [[plant]]\nname = \"bush\"\nmodels = [\"c\"]\n[[grass]]\nmodels = [\"g\"]\n";
        let desc = LandDesc::parse(&[("lands/l.toml".into(), text.into())]).unwrap();
        let land = Land::new(desc, &Sources { read: &|_| anyhow::bail!("no files"), keep: None }).unwrap();
        let flora = Flora::new(&land, |_| Ok(wood.into())).unwrap();
        let sorts = Sower::new(Arc::new(land), Arc::new(flora)).sorts();
        let mut all: Vec<_> = sorts.iter().map(|s| (s.model.as_str(), s.rt_detail)).collect();
        all.sort_by_key(|s| s.0);
        assert_eq!(all, [("a", 0.05), ("b", 0.05), ("c", 1.0), ("g", 1.0)]);
    }
}
