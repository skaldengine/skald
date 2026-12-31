use super::{Key, Plants, RINGS};
use glam::Vec2;
use skald_land::Paving;
use std::sync::Arc;

const STRAY: f32 = 2.2;

fn meets(k: Key, p: &Paving) -> bool {
    k.ring == 0 && p.meets(k.lo() - STRAY, k.lo() + RINGS[0].0 + STRAY)
}
impl Plants {
    pub(super) fn pave(&mut self, new: Option<&Arc<Paving>>) {
        if self.paving.as_ref().map(Arc::as_ptr) == new.map(Arc::as_ptr) {
            return;
        }
        let old = std::mem::replace(&mut self.paving, new.cloned());
        let mut soil = self.soil.lock().unwrap();
        for k in self.have.keys().filter(|k| old.iter().chain(&self.paving).any(|p| meets(**k, p))) {
            self.weed(&mut soil, *k);
        }
    }
    pub(super) fn is_paved(&self, k: Key) -> bool {
        self.paving.as_ref().is_some_and(|p| meets(k, p))
    }
    pub(super) fn is_bare(&self, p: [f32; 3]) -> bool {
        self.paving.as_ref().is_none_or(|t| !t.taken(Vec2::new(p[0], p[2])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_land::{Flora, Land, LandDesc, Sources};

    const MEADOW: &str = "[[grass]]\nmodels = [\"g\"]\n[[plant]]\nname = \"bush\"\nmodels = [\"b\"]\nfar = 80\n";
    fn road(z: f32) -> Arc<Paving> {
        let mut p = Paving::default();
        p.add([[-90.0, z], [90.0, z + 20.0], [90.0, z + 28.0], [-90.0, z + 8.0]].map(Vec2::from));
        Arc::new(p)
    }
    #[test]
    fn grass_leaves_a_track_free_and_comes_back_when_it_goes() {
        let text = "size = 256\nbase = 5\n[[ground]]\nname = \"meadow\"\nmaterial = {}\n[[biome]]\nfile = \"wood\"\n";
        let desc = LandDesc::parse(&[("lands/l.toml".into(), text.into())]).unwrap();
        let mut land = Land::new(desc, &Sources { read: &|_| anyhow::bail!("no files"), keep: None }).unwrap();
        let flora = Arc::new(Flora::new(&land, |_| Ok(MEADOW.into())).unwrap());
        land.plant(&flora);
        let land = Arc::new(land);
        let mut p = Plants::new(&land, &flora).unwrap().unwrap();
        p.soil.lock().unwrap().resize(p.sorts.iter().map(|_| Some(1.0)));
        let sower = super::super::Sower::new(land.clone(), flora.clone());
        let keys = |ring: u8, n: i32| (-n..n).flat_map(move |z| (-n..n).map(move |x| Key { ring, x, z }));
        let all: Vec<Key> = keys(0, 3).chain(keys(1, 2)).collect();
        let (late, early) = all.split_at(12);
        let right = |p: &Plants, now: Option<&Arc<Paving>>| {
            let soil = p.soil.lock().unwrap();
            let (mut gone, mut there) = (0, 0);
            for s in soil.beds().values().flat_map(|b| &b.seeds) {
                let on = now.is_some_and(|t| t.taken(Vec2::new(s.pos[0], s.pos[2])));
                let grass = p.sorts[s.kind as usize].grass;
                assert_eq!(s.scale > 0.0, !(on && grass), "{:?}", s.pos);
                (gone, there) = (gone + (on && grass) as usize, there + !on as usize);
            }
            (gone, there)
        };
        early.iter().for_each(|k| p.put(*k, sower.sow(*k), false));
        let (first, second) = (road(-14.0), road(10.0));
        p.pave(Some(&first));
        late.iter().for_each(|k| p.put(*k, sower.sow(*k), false));
        let (gone, there) = right(&p, Some(&first));
        assert!(gone > 1000 && there > gone, "{gone} of {there}");
        p.pave(Some(&second));
        assert!(right(&p, Some(&second)).0 > 1000, "some went and some came");
        p.pave(None);
        assert_eq!(right(&p, None).0, 0, "everything is back");
    }
}
