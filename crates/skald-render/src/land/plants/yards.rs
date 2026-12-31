use super::{Key, Plants};
use crate::fields::Seed;
use glam::Vec2;
use skald_land::Yards;
use std::{collections::BTreeSet, sync::Arc};

impl Plants {
    pub(super) fn make_room(&mut self, yards: &Arc<Yards>) {
        let mut near = BTreeSet::new();
        for (lo, hi) in yards.changes(&self.yards) {
            for ring in (1..self.reach.len()).filter(|r| self.reach[*r] > 0.0) {
                let (a, b) = (Key::at(ring, lo - self.widest), Key::at(ring, hi + self.widest));
                let all = (a.z..=b.z).flat_map(|z| (a.x..=b.x).map(move |x| Key { ring: ring as u8, x, z }));
                near.extend(all.filter(|k| self.have.contains_key(k)));
            }
        }
        self.yards = yards.clone();
        let mut soil = self.soil.lock().unwrap();
        near.into_iter().for_each(|k| self.weed(&mut soil, k));
    }
    pub(super) fn is_built(&self, k: Key) -> bool {
        if k.ring > 0 { !self.yards.is_empty() } else { self.is_paved(k) }
    }
    pub(super) fn has_room(&self, s: &Seed) -> bool {
        let Some(k) = self.owners[s.kind as usize].filter(|_| !self.yards.is_empty()) else { return true };
        self.yards.free(Vec2::new(s.pos[0], s.pos[2]), self.flora.reach(k, s.scale.abs(), s.girth()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_land::{Flora, Land, LandDesc, Paving, Sources, Yard};
    use std::collections::HashSet;

    const WOOD: &str = r#"
[[plant]]
name = "fir"
models = ["a", "b"]
spacing = 5
girth = [0.7, 1.4]
tint = [0.5, 1, 0.5]
far = 2000
[[plant]]
name = "bush"
models = ["c"]
spacing = 3
far = 80
[[grass]]
models = ["g"]
"#;
    #[test]
    fn the_picture_shows_the_plants_that_have_room() {
        let text = "size = 256\nbase = 5\n[[ground]]\nname = \"meadow\"\nmaterial = {}\n[[biome]]\nfile = \"wood\"\n";
        let desc = LandDesc::parse(&[("lands/l.toml".into(), text.into())]).unwrap();
        let mut land = Land::new(desc, &Sources { read: &|_| anyhow::bail!("no files"), keep: None }).unwrap();
        let flora = Arc::new(Flora::new(&land, |_| Ok(WOOD.into())).unwrap());
        land.plant(&flora);
        let land = Arc::new(land);
        let mut p = Plants::new(&land, &flora).unwrap().unwrap();
        p.soil.lock().unwrap().resize(p.sorts.iter().map(|_| Some(1.0)));
        let sower = super::super::Sower::new(land.clone(), flora.clone());
        let yard = |k: i32| Yard {
            mid: Vec2::new((k * 37 % 200 - 100) as f32, (k * 53 % 190 - 95) as f32),
            right: Vec2::from_angle(k as f32 * 0.7),
            half: Vec2::new(5.0, 3.0 + (k % 3) as f32),
        };
        let edge = Vec2::splat(128.0);
        let all = flora.plants(&land, -edge, edge, 0.0, &HashSet::new());
        let bits = |v: [f32; 3]| [v[0].to_bits(), v[2].to_bits()];
        let shown = |p: &Plants| {
            let soil = p.soil.lock().unwrap();
            let seeds = soil.beds().values().flat_map(|b| &b.seeds).filter(|s| s.scale > 0.0);
            let here = |s: &&Seed| [s.pos[0], s.pos[2]].iter().all(|x| (-128.0..128.0).contains(x));
            seeds
                .filter(here)
                .filter(|s| p.owners[s.kind as usize].is_some())
                .map(|s| bits(s.pos))
                .collect::<BTreeSet<_>>()
        };
        let want = |y: &Yards| {
            let free = all.iter().filter(|q| y.free(Vec2::new(q.pos.x, q.pos.z), flora.crown(q)));
            free.map(|q| bits(q.pos.into())).collect::<BTreeSet<_>>()
        };
        let keys: Vec<Key> = [(0, 8), (1, 4), (4, 1)]
            .into_iter()
            .flat_map(|(ring, n)| (-n..n).flat_map(move |z| (-n..n).map(move |x| Key { ring, x, z })))
            .collect();
        let (late, early) = keys.split_at(keys.len() / 3);
        early.iter().for_each(|k| p.put(*k, sower.sow(*k), false));
        let town = Arc::new(Yards::new((0..60).map(yard).collect()));
        p.make_room(&town);
        late.iter().for_each(|k| p.put(*k, sower.sow(*k), false));
        assert_eq!(shown(&p), want(&town));
        assert!(all.len() > want(&town).len() + 200, "{} of {}", want(&town).len(), all.len());
        let mut road = Paving::default();
        road.add([[-128.0, -20.0], [128.0, 0.0], [128.0, 12.0], [-128.0, -8.0]].map(Vec2::from));
        let free = want(&Yards::new((20..80).map(yard).collect())).len();
        let other = Arc::new(Yards::new((20..80).map(yard).collect()).beside(Some(Arc::new(road))));
        p.make_room(&other);
        assert_eq!(shown(&p), want(&other), "some went and some came");
        assert!(want(&other).len() + 20 < free, "the road takes {} of {free}", free - want(&other).len());
        p.make_room(&Arc::default());
        assert_eq!(shown(&p).len(), all.len(), "everything is back");
    }
}
