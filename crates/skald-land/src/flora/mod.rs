//! Was auf dem Boden wächst und liegt. Jede Pflanze ergibt sich aus ihrem Platz im Raster ihrer Art: Man kann jedes
//! Stück für sich ausrechnen, in jeder Reihenfolge, und bekommt immer denselben Wald.
mod grass;
mod room;
mod spots;
#[cfg(test)]
mod tests;

pub use spots::Plant;

use crate::{
    desc::{BiomeDesc, GrassDesc, PlantDesc},
    field::Field,
    land::Land,
    mask::{Facts, Mask},
};
use anyhow::{Context, Result, ensure};
use glam::{Vec2, Vec3};

/// Mehr Arten passen nicht in die Nummer einer Pflanze
pub const MOST_KINDS: usize = 250;
/// Ab dieser Sichtweite gilt eine Art als Baum: Sie zählt zum Wald
pub(crate) const TREE: f32 = 600.0;

pub struct Flora {
    pub kinds: Vec<Kind>,
    pub grasses: Vec<Grass>,
}
pub struct Kind {
    pub desc: PlantDesc,
    mask: Mask,
    /// Nummer der Lebensgemeinschaft und wo sie gilt
    pub biome: usize,
    area: Mask,
    share: f32,
    seed: u32,
    /// Art, um die herum sie wächst
    of: Option<usize>,
    shy: Vec<(usize, f32)>,
    /// Bit je Boden, auf dem sie wächst
    grounds: u32,
    /// So tief darf sie im Wasser stehen, 0 = gar nicht
    wade: f32,
    /// So weit reicht ihre Krone bei Größe 1
    crown: f32,
}
pub struct Grass {
    pub desc: GrassDesc,
    pub grounds: u32,
    pub biome: usize,
    area: Mask,
}

impl Flora {
    /// `read`: Inhalt von `biomes/<name>.toml`
    pub fn new(land: &Land, read: impl Fn(&str) -> Result<String>) -> Result<Self> {
        let mut f = Self { kinds: vec![], grasses: vec![] };
        for (b, u) in land.desc.biome.iter().enumerate().filter(|b| !b.1.off) {
            let what = || format!("biomes/{}.toml", u.file);
            let d = BiomeDesc::parse(&read(&u.file)?).with_context(what)?;
            let first = f.kinds.len();
            let area = land.mask(&u.place, 1000 + b as u32).with_context(|| format!("[[biome]] '{}'", u.file))?;
            let find = |n: &str| first + d.plant.iter().position(|p| p.name == n).unwrap_or(0);
            for (i, p) in d.plant.iter().enumerate() {
                let seed = 2000 + b as u32 * 300 + i as u32;
                let wet = ["water", "river", "lake", "sea", "bar", "cut_bank", "rapid"];
                let near = p.place.near.keys().any(|k| wet.contains(&k.as_str()));
                f.kinds.push(Kind {
                    mask: land.mask(&p.place, seed).with_context(|| format!("{}: '{}'", what(), p.name))?,
                    biome: b,
                    area: area.clone(),
                    share: p.share * u.share,
                    seed: land.desc.seed.wrapping_mul(31).wrapping_add(seed),
                    of: (!p.of.is_empty()).then(|| find(&p.of)),
                    shy: p.shy.iter().map(|(n, d)| (find(n), *d)).collect(),
                    grounds: bits(land, &p.ground).with_context(|| format!("{}: '{}'", what(), p.name))?,
                    wade: p.wade.unwrap_or(if near { 0.35 } else { 0.0 }).max(0.0),
                    crown: p.crown(),
                    desc: p.clone(),
                });
            }
            for g in &d.grass {
                f.grasses.push(Grass {
                    grounds: bits(land, &g.ground).with_context(what)?,
                    desc: g.clone(),
                    biome: b,
                    area: area.clone(),
                });
            }
        }
        ensure!(f.kinds.len() <= MOST_KINDS, "{} kinds of plants, at most {MOST_KINDS} are possible", f.kinds.len());
        Ok(f)
    }
    /// Wie wahrscheinlich diese Art an dieser Stelle steht, bevor Nachbarn sich verdrängen
    /// `least`: So weit liegen die Stellen auseinander, nach denen jemand fragt
    pub fn chance(&self, land: &Land, k: usize, p: Vec2, f: &Facts, least: f32) -> f32 {
        let kind = &self.kinds[k];
        let set = land.setting();
        let mut c = kind.share * kind.area.broken(p, f, &set, least);
        if c <= 0.0 {
            return 0.0;
        }
        c *= kind.mask.broken(p, f, &set, least);
        if c > 0.0 && kind.desc.clump > 0.0 {
            c *= 1.0 + (kind.group(p) - 1.0) * kind.desc.clump.min(1.0);
        }
        if c > 0.0 && kind.grounds != u32::MAX {
            let w = land.paint(p, f, least);
            c *= (0..w.len()).filter(|i| kind.grounds >> i & 1 != 0).map(|i| w[i]).sum::<f32>();
        }
        if c > 0.0 {
            c *= land.planted(p, &kind.desc.name);
        }
        c.clamp(0.0, 1.0)
    }
    /// Mittlere Färbung der Bäume, so häufig, wie sie stehen
    pub fn leaves(&self) -> Vec3 {
        let trees = self.kinds.iter().filter(|k| k.desc.far >= TREE && k.desc.wind);
        let (mut sum, mut all) = (Vec3::ZERO, 0.0);
        for k in trees {
            // Wie viele auf dieselbe Fläche passen
            let many = k.share / (k.desc.spacing * k.desc.spacing);
            let own = Vec3::from(k.desc.tint);
            sum += own.lerp(k.desc.tint_to.map_or(own, Vec3::from), 0.5) * many;
            all += many;
        }
        if all > 0.0 { sum / all } else { Vec3::ONE }
    }
    /// Wie dicht hohe Pflanzen stehen, für die Farbe ferner Hänge
    /// `size`: Kante des Gebiets
    pub fn canopy(&self, land: &Land, size: f32) -> Field {
        let mut f = Field::around(size, (size / 512.0).max(4.0));
        let tall: Vec<usize> = (0..self.kinds.len()).filter(|k| self.kinds[*k].desc.far >= TREE).collect();
        if !tall.is_empty() {
            let step = f.step;
            f.fill(|p, _| {
                let facts = land.quick(p);
                1.0 - tall.iter().map(|k| 1.0 - self.chance(land, *k, p, &facts, step)).product::<f32>()
            });
        }
        f
    }
}
fn bits(land: &Land, names: &[String]) -> Result<u32> {
    if names.is_empty() {
        return Ok(u32::MAX);
    }
    names.iter().try_fold(0, |b, n| Ok(b | 1 << land.desc.ground_or_none(n)?.context("ground")?))
}
impl Land {
    /// Dem Land sagen, wo Wald steht
    pub fn plant(&mut self, f: &Flora) {
        if !f.kinds.is_empty() {
            self.maps.cover = f.canopy(self, self.desc.size);
            self.maps.beyond = self.far.as_ref().map(|k| f.canopy(self, k.hi() - k.lo));
        }
    }
}
