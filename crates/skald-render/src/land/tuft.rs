use super::{look::TurfLook, plants::GRASS};
use crate::res::{Leaf, Resources};

const BUMPS: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(super) struct Tuft {
    pub color: [f32; 3],
    pub lies: f32,
    pub stands: f32,
    pub far: f32,
    pub sss: f32,
    pub ao: f32,
    pub vary: f32,
    pub paints: f32,
    high: f32,
}
impl Tuft {
    pub fn of(models: &[String], res: &Resources) -> Option<Self> {
        let of = |m: &String| {
            let m = res.meshes.get(*res.mesh_ids.get(m)? as usize)?;
            Some(Self::leafy(res.leaf_looks(m), m.max.y - m.min.y))
        };
        let all: Vec<Self> = models.iter().filter_map(of).filter(|t| t.size() > 0.0).collect();
        let n = all.len() as f32;
        let sum = Self::mixed(all.into_iter())?;
        Some(Self { lies: sum.lies / n, stands: sum.stands / n, ..sum })
    }
    fn leafy(all: impl Iterator<Item = Leaf>, high: f32) -> Self {
        let one = |l: Leaf| Self {
            color: l.color,
            lies: l.hides[0],
            stands: l.hides[1],
            far: 0.0,
            sss: l.sss,
            ao: l.ao,
            vary: l.vary,
            paints: 1.0,
            high,
        };
        Self::mixed(all.map(one)).unwrap_or_default()
    }
    fn size(&self) -> f32 {
        self.lies + self.stands
    }
    fn mixed(all: impl Iterator<Item = Self>) -> Option<Self> {
        let (mut sum, mut lies, mut stands) = ([0.0; 9], 0.0, 0.0);
        for t in all {
            let [r, g, b] = t.color;
            let row = [r, g, b, t.far, t.sss, t.ao, t.vary, t.paints, t.high];
            sum.iter_mut().zip(row).for_each(|(a, b)| *a += b * t.size());
            lies += t.lies;
            stands += t.stands;
        }
        let size = lies + stands;
        let [r, g, b, far, sss, ao, vary, paints, high] = sum.map(|s| s / f32::max(size, 1e-9));
        (size > 1e-4).then_some(Self { color: [r, g, b], lies, stands, far, sss, ao, vary, paints, high })
    }
    pub fn grown(self, t: &TurfLook, amount: f32) -> Self {
        let (many, high) = (t.per_m2 * t.scale * t.scale * amount, self.high * t.scale);
        Self {
            color: [0, 1, 2].map(|i| self.color[i] * t.tint[i]),
            lies: self.lies * many,
            stands: self.stands * many * high / (high + BUMPS),
            far: t.far.min(GRASS) * 0.85,
            paints: t.paints,
            high,
            ..self
        }
    }
}
pub(super) fn thickest<'a>(all: impl Iterator<Item = &'a (&'a TurfLook, Tuft)>) -> Option<Tuft> {
    let mut sorts: Vec<(usize, Vec<Tuft>)> = vec![];
    for (t, one) in all {
        match sorts.iter_mut().find(|s| s.0 == t.biome) {
            Some(s) => s.1.push(*one),
            None => sorts.push((t.biome, vec![*one])),
        }
    }
    let sums = sorts.into_iter().filter_map(|s| Tuft::mixed(s.1.into_iter()));
    sums.max_by(|a, b| a.size().total_cmp(&b.size()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn turf(biome: usize) -> TurfLook {
        let tint = [0.5, 1.0, 1.0];
        TurfLook { models: vec![], grounds: 1, biome, per_m2: 2.0, scale: 1.0, far: 60.0, tint, paints: 0.5 }
    }
    fn tuft(color: [f32; 3], lies: f32, stands: f32) -> Tuft {
        Tuft { color, lies, stands, far: 10.0, sss: 0.4, ao: 0.5, vary: 0.2, paints: 1.0, high: 0.45 }
    }
    #[test]
    fn a_meadow_has_the_colour_of_its_thickest_grass() {
        let (a, b) = (turf(0), turf(1));
        let grown = tuft([1.0, 0.0, 0.0], 0.1, 0.5).grown(&a, 0.5);
        assert_eq!((grown.color, grown.lies, grown.far), ([0.5, 0.0, 0.0], 0.1, 60.0 * 0.85));
        assert!((grown.stands - 0.45).abs() < 1e-5);
        let thin = tuft([0.0, 1.0, 0.0], 0.0, 0.1);
        let t = thickest([(&a, grown), (&a, tuft([0.0, 1.0, 0.0], 0.1, 0.45)), (&b, thin)].iter()).unwrap();
        assert!(t.color.iter().zip([0.25, 0.5, 0.0]).all(|(a, b)| (a - b).abs() < 1e-5), "{t:?}");
        assert!((t.lies - 0.2).abs() < 1e-5 && (t.stands - 0.9).abs() < 1e-5, "{t:?}");
        assert!((t.far - (51.0 + 10.0) * 0.5).abs() < 1e-3);
        assert!(grown.paints == 0.5 && (t.paints - 0.75).abs() < 1e-5, "{t:?}");
        assert_eq!(thickest([].iter()), None);
    }
    #[test]
    fn low_litter_hides_between_the_bumps_of_the_ground() {
        let one = tuft([1.0; 3], 0.2, 0.2);
        let (high, low) = (one.grown(&turf(0), 1.0), Tuft { high: 0.05, ..one }.grown(&turf(0), 1.0));
        assert_eq!(high.lies, low.lies);
        assert!((low.stands - 0.2).abs() < 1e-5 && high.stands > 0.35, "{low:?} {high:?}");
    }
    #[test]
    fn every_material_counts_by_the_area_of_its_leaves() {
        let leaf = |color, hides, sss| Leaf { color, hides, sss, ao: 1.0 - sss, vary: 0.5 };
        let all = [leaf([1.0, 0.0, 0.0], [0.25, 0.0], 0.0), leaf([0.0, 1.0, 0.0], [0.0, 0.75], 0.4)];
        let t = Tuft::leafy(all.into_iter(), 0.3);
        assert_eq!((t.color, t.lies, t.stands), ([0.25, 0.75, 0.0], 0.25, 0.75));
        assert!((t.sss - 0.3).abs() < 1e-5 && (t.ao - 0.7).abs() < 1e-5 && (t.vary - 0.5).abs() < 1e-5, "{t:?}");
        assert_eq!(Tuft::leafy([].into_iter(), 0.3), Tuft::default());
    }
}
