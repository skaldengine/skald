//! Aussehen eines Landes: welche Böden es gibt und was in der Ferne die Pflanzen und das Wasser ersetzt.
use super::plants::GRASS;
use crate::{fields::Growth, res::Resources};
use bytemuck::{Pod, Zeroable};

/// So viele Böden trägt eine Ecke
pub const GROUNDS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct GroundLook {
    /// Name in der Materialtabelle
    pub material: String,
    /// Von allen Seiten statt nur von oben
    pub sides: bool,
    pub blend: f32,
    pub wet: f32,
}
/// Eine Wiese von weitem: Wo kein Halm mehr gezeichnet wird, nimmt der Boden ihre Farbe an
#[derive(Clone, Debug, PartialEq)]
pub struct TurfLook {
    pub models: Vec<String>,
    /// Bit je Boden, auf dem sie wächst
    pub grounds: u32,
    /// Lebensgemeinschaft. Zwei verschiedene stehen selten an derselben Stelle: Es zählt die dichtere
    pub biome: usize,
    /// Büschel je Quadratmeter, kahle Flecken eingerechnet
    pub per_m2: f32,
    pub scale: f32,
    pub far: f32,
    pub tint: [f32; 3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct LandLook {
    pub grounds: Vec<GroundLook>,
    pub turfs: Vec<TurfLook>,
    /// Farbe eines fernen Waldes und ab wo er die Bäume ersetzt
    pub wood: [f32; 3],
    pub wood_from: f32,
    /// Farbe fernen Wassers und ab wo es das richtige ersetzt
    pub water: [f32; 3],
    pub water_from: f32,
}
impl Default for LandLook {
    fn default() -> Self {
        Self {
            grounds: vec![],
            turfs: vec![],
            wood: [0.030, 0.042, 0.016],
            wood_from: 700.0,
            water: [0.012, 0.022, 0.026],
            water_from: 1000.0,
        }
    }
}

/// Gegenstück: `LandLook` in shaders/land_types.slang. Steht dort, wo andere Dinge ihre Materialliste haben, deshalb
/// beginnt es mit den Nummern der Materialien
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct LandGpu {
    ids: [u32; GROUNDS],
    /// Übergang, Nässe, von allen Seiten, mittlere Sichtweite des Grases darauf
    ground: [[f32; 4]; GROUNDS],
    wood: [f32; 3],
    wood_from: f32,
    water: [f32; 3],
    water_from: f32,
    /// Farbe des Grases je Boden, und wie viel Fläche seine Büschel auf einem Quadratmeter haben
    turf: [[f32; 4]; GROUNDS],
    /// Bis zu diesem Teil seiner Sichtweite steht in diesem Bild Gras
    turf_end: f32,
    pad: [f32; 3],
}
impl LandGpu {
    pub fn new(l: &LandLook, res: &Resources, growth: Option<&Growth>) -> Self {
        let mut g =
            Self { wood: l.wood, wood_from: l.wood_from, water: l.water, water_from: l.water_from, ..Self::zeroed() };
        for (k, s) in l.grounds.iter().take(GROUNDS).enumerate() {
            g.ids[k] = res.material_ids.get(&s.material).copied().unwrap_or(0);
            g.ground[k] = [s.blend.clamp(0.02, 1.0), s.wet, s.sides as u8 as f32, 0.0];
        }
        g.turf_end = growth.map_or(1.0, |w| w.limit[0].max(0.01));
        let amount = growth.map_or(1.0, |w| w.amount);
        let turfs: Vec<(&TurfLook, Tuft)> =
            l.turfs.iter().filter_map(|t| Some((t, Tuft::of(&t.models, res)?.grown(t, amount)))).collect();
        for k in 0..l.grounds.len().min(GROUNDS) {
            if let Some(t) = thickest(turfs.iter().filter(|t| t.0.grounds >> k & 1 != 0)) {
                g.turf[k] = [t.color[0], t.color[1], t.color[2], t.area];
                g.ground[k][3] = t.far;
            }
        }
        g
    }
}

/// Alle Büschel einer Lebensgemeinschaft auf einem Quadratmeter, oder ein einziges
#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct Tuft {
    color: [f32; 3],
    area: f32,
    far: f32,
}
impl Tuft {
    /// Mittel dieser Modelle. `None`: Keines ist da
    fn of(models: &[String], res: &Resources) -> Option<Self> {
        let (mut sum, mut n) = (Self::default(), 0.0);
        for m in models.iter().filter_map(|m| res.meshes.get(*res.mesh_ids.get(m)? as usize)) {
            let size = m.max - m.min;
            let wide = size.x.max(size.z);
            let color = |n: &String| Some(res.materials.get(*res.material_ids.get(n)? as usize)?.mean);
            let all: Vec<[f32; 3]> = m.material_names.iter().filter_map(color).collect();
            if all.is_empty() {
                continue;
            }
            // Zwischen den Halmen eines Büschels sieht man etwa zur Hälfte hindurch
            sum.area += 0.5 * wide * wide.max(size.y);
            for (i, c) in sum.color.iter_mut().enumerate() {
                *c += all.iter().map(|a| a[i]).sum::<f32>() / all.len() as f32;
            }
            n += 1.0;
        }
        (n > 0.0).then(|| Self { color: sum.color.map(|c| c / n), area: sum.area / n, far: 0.0 })
    }
    fn grown(self, t: &TurfLook, amount: f32) -> Self {
        Self {
            color: [0, 1, 2].map(|i| self.color[i] * t.tint[i]),
            area: self.area * t.per_m2 * t.scale * t.scale * amount,
            // Kein Halm steht genau bis dorthin, siehe `uneven` in `look`, shaders/fields.slang
            far: t.far.min(GRASS) * 0.85,
        }
    }
}
/// Die dichteste Lebensgemeinschaft. Ihre Arten mischen sich nach der Fläche, die sie bedecken
fn thickest<'a>(all: impl Iterator<Item = &'a (&'a TurfLook, Tuft)>) -> Option<Tuft> {
    let mut sums: Vec<(usize, Tuft)> = vec![];
    for (t, one) in all {
        let at = sums.iter().position(|s| s.0 == t.biome).unwrap_or_else(|| {
            sums.push((t.biome, Tuft::default()));
            sums.len() - 1
        });
        let s = &mut sums[at].1;
        s.area += one.area;
        s.far += one.far * one.area;
        s.color.iter_mut().zip(one.color).for_each(|(a, b)| *a += b * one.area);
    }
    let best = sums.into_iter().map(|s| s.1).max_by(|a, b| a.area.total_cmp(&b.area)).filter(|t| t.area > 1e-4)?;
    Some(Tuft { color: best.color.map(|c| c / best.area), area: best.area, far: best.far / best.area })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn turf(biome: usize) -> TurfLook {
        TurfLook { models: vec![], grounds: 1, biome, per_m2: 2.0, scale: 1.0, far: 60.0, tint: [0.5, 1.0, 1.0] }
    }
    #[test]
    fn a_meadow_has_the_colour_of_its_thickest_grass() {
        let (a, b) = (turf(0), turf(1));
        let one = Tuft { color: [1.0, 0.0, 0.0], area: 0.5, far: 0.0 };
        let grown = one.grown(&a, 0.5);
        assert_eq!(grown, Tuft { color: [0.5, 0.0, 0.0], area: 0.5, far: 60.0 * 0.85 });
        let thin = Tuft { color: [0.0, 1.0, 0.0], area: 0.1, far: 10.0 };
        // Zwei Arten derselben Wiese mischen sich, die andere Lebensgemeinschaft zählt nicht dazu
        let t = thickest([(&a, grown), (&a, Tuft { area: 0.5, ..thin }), (&b, thin)].iter()).unwrap();
        assert_eq!((t.color, t.area), ([0.25, 0.5, 0.0], 1.0));
        assert!((t.far - (51.0 + 10.0) * 0.5).abs() < 1e-3);
        assert_eq!(thickest([].iter()), None);
    }
}
