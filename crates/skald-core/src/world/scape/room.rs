use super::{Scape, foot::footprint, trunks::is_plant};
use crate::world::{Entity, World};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_land::{Plant, Yard, Yards};
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

const LEAST: f32 = 0.7;
const LARGE: f32 = 40.0;
const MOST: f32 = 250.0;
const REST: u32 = 20;

#[derive(Clone, PartialEq)]
pub(super) struct House {
    key: [u32; 8],
    yards: Vec<Yard>,
}
#[derive(Clone, Default)]
pub(super) struct Room {
    houses: Arc<BTreeMap<u32, House>>,
    stirred: BTreeMap<u32, u32>,
    pub yards: Arc<Yards>,
}

impl Scape {
    pub(super) fn count_gone(&mut self) {
        self.gone = if self.torn.is_empty() {
            self.felled.clone()
        } else {
            Arc::new(self.felled.union(&self.torn).copied().collect::<HashSet<_>>())
        };
    }
    pub fn yards(&self) -> &Arc<Yards> {
        &self.room.yards
    }
    pub fn has_room(&self, p: &Plant) -> bool {
        self.yards().free(p.pos.xz(), self.country.flora.crown(p))
    }
    pub fn grows(&self, p: &Plant) -> bool {
        !self.gone.contains(&p.id) && self.has_room(p)
    }
}
impl World {
    fn house(&self, e: &Entity, known: &BTreeMap<u32, House>) -> Option<House> {
        let fixed = e.visible && e.char.is_none() && e.held.is_none() && !self.is_carried(e.id);
        let stands =
            |mass: f32, on: bool| mass <= 0.0 && (on || self.wrecks.list.get(&e.id).is_some_and(|w| w.is_there()));
        let firm = e.body.as_ref().is_some_and(|b| stands(b.mass, b.on));
        if !fixed || !firm || e.tags.iter().any(|t| t == "land") {
            return None;
        }
        let m = self.models.get(&e.model).filter(|m| !m.ground)?;
        let half = (m.max - m.min) * 0.5 * e.scale.abs();
        let mid = e.pos + e.rot * ((m.max + m.min) * 0.5 * e.scale);
        if half.min_element() < LEAST || half.x.max(half.z) > MOST {
            return None;
        }
        let right = (e.rot * Vec3::X).xz().normalize_or(Vec2::X);
        let key = [mid.x, mid.y, mid.z, half.x, half.y, half.z, right.x, right.y].map(f32::to_bits);
        let old = known.get(&e.id).filter(|h| h.key == key).cloned();
        Some(old.unwrap_or_else(|| House { key, yards: self.yards_of(e.id, mid, half, right) }))
    }
    fn yards_of(&self, id: u32, mid: Vec3, half: Vec3, right: Vec2) -> Vec<Yard> {
        if half.x.max(half.z) > LARGE {
            let Some(rock) = self.phys.rock(id) else { return vec![] };
            let mut tris = vec![];
            rock.tris(rock.low, rock.high, &mut tris);
            return footprint(&tris, |p| self.ground(p.x, p.y));
        }
        let y = self.ground(mid.x, mid.z);
        let stands = mid.y - half.y < y + 1.5 && mid.y + half.y > y + 0.5;
        stands.then_some(Yard { mid: mid.xz(), right, half: half.xz() }).into_iter().collect()
    }
    fn room(&mut self) -> Option<&mut Room> {
        self.scape.as_mut().filter(|s| !s.country.flora.kinds.is_empty()).map(|s| &mut s.room)
    }
    pub(crate) fn has_new_track(&self) -> bool {
        let paving = self.garage.as_ref().and_then(|g| g.paving());
        self.scape.as_ref().is_some_and(|s| !s.country.flora.kinds.is_empty() && !s.yards().keeps_off(paving))
    }
    pub(crate) fn make_room(&mut self) {
        self.phys.stood.clear();
        let Some(r) = self.room() else { return };
        let known = r.houses.clone();
        let all = self.entities.iter().filter_map(|e| Some((e.id, self.house(e, &known)?))).collect();
        self.settle_room(&known, all);
    }
    pub(super) fn tend_room(&mut self) {
        let new = std::mem::take(&mut self.phys.stood);
        let faded: Vec<u32> = self.wrecks.list.iter().filter(|w| !w.1.is_there()).map(|w| *w.0).collect();
        let Some(r) = self.room() else { return };
        r.stirred.values_mut().for_each(|n| *n += 1);
        r.stirred.extend(new.into_iter().filter(|id| !is_plant(*id)).map(|id| (id, 0)));
        for id in faded.into_iter().filter(|id| r.houses.contains_key(id)) {
            r.stirred.entry(id).or_insert(0);
        }
        let calm: Vec<u32> = r.stirred.iter().filter(|s| *s.1 >= REST).map(|s| *s.0).collect();
        if calm.is_empty() {
            return;
        }
        r.stirred.retain(|_, n| *n < REST);
        let known = r.houses.clone();
        let now = |id: u32| self.get(id).and_then(|e| self.house(e, &known));
        let new: Vec<_> =
            calm.into_iter().map(|id| (id, now(id))).filter(|(id, h)| known.get(id) != h.as_ref()).collect();
        if new.is_empty() {
            return;
        }
        let mut all = (*known).clone();
        for (id, h) in new {
            match h {
                Some(h) => all.insert(id, h),
                None => all.remove(&id),
            };
        }
        self.settle_room(&known, all);
    }
    fn settle_room(&mut self, known: &BTreeMap<u32, House>, all: BTreeMap<u32, House>) {
        let paving = self.garage.as_ref().and_then(|g| g.paving()).cloned();
        let new = |s: &Scape| all != *known || !s.yards().keeps_off(paving.as_ref());
        let Some(s) = self.scape.as_mut().filter(|s| new(s)) else { return };
        let yards = Yards::new(all.values().flat_map(|h| &h.yards).copied().collect());
        let yards = Arc::new(yards.beside(paving));
        let flora = &s.country.flora;
        let hard = (0..flora.kinds.len()).filter(|k| flora.kinds[*k].desc.hard());
        let reach = hard.map(|k| flora.widest(k)).fold(0.0, f32::max);
        let areas: Vec<_> = yards.changes(&s.room.yards).iter().map(|a| (a.0 - reach, a.1 + reach)).collect();
        (s.room.yards, s.room.houses) = (yards, Arc::new(all));
        self.clear_trunks(&areas, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::{Assets, Height},
        scene::{ColliderDesc, EntityDesc, SceneDesc},
    };
    use skald_asset::MeshInfo;
    use std::collections::BTreeSet;

    #[test]
    fn a_house_in_a_folder_makes_room_and_one_on_a_cart_does_not() {
        let dir = std::env::temp_dir().join(format!("skald-clearing-{}", std::process::id()));
        let put = |f: &str, text: &str| {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), text).unwrap();
        };
        put("games/t/game.toml", "title = \"t\"\nstart = \"s\"\n");
        put("games/t/materials.toml", "");
        put("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#);
        let a = Assets::open(&crate::files::Workspace::flat(dir.clone()), "t").unwrap();
        let mut w = World::new(&a, "s", SceneDesc::default(), 7).unwrap();
        let land = "size = 64\nbase = 2\n[[ground]]\nname = \"meadow\"\nmaterial = {}\n[[biome]]\nfile = \"grove\"\n";
        put("games/t/lands/clearing.toml", land);
        let grove = "[[plant]]\nname = \"fir\"\nmodels = [\"fir\"]\nspacing = 3\nfar = 2000\n";
        put("games/t/biomes/grove.toml", grove);
        w.height = Some(Arc::new(Height::of_land(a.land("clearing").unwrap())));
        w.scape = Scape::new(w.height.as_ref());
        let info = MeshInfo { min: Vec3::new(-5.0, 0.0, -5.0), max: Vec3::new(5.0, 4.0, 5.0), ..Default::default() };
        w.models.insert("house".into(), Arc::new(info));
        let mut spawn = |model: &str, mass: f32| {
            let collider = Some(ColliderDesc { shape: "box".into(), size: vec![5.0; 3], ..Default::default() });
            w.spawn(&EntityDesc { model: model.into(), pos: Vec3::Y * 2.0, mass, collider, ..Default::default() })
        };
        let (house, cart) = (spawn("house", 0.0).unwrap(), spawn("", 50.0).unwrap());
        let folder = w.add("", "");
        let mut missing = |up: Option<u32>| {
            w.hang_in_place(house, up).unwrap();
            w.make_room();
            let s = w.scape.as_ref().unwrap();
            let all = s.country.flora.plants(&s.country.land, Vec2::splat(-32.0), Vec2::splat(32.0), 0.0, &s.gone);
            all.iter().filter(|p| !s.grows(p)).map(|p| p.id).collect::<BTreeSet<u64>>()
        };
        let (top, inside, carried) = (missing(None), missing(Some(folder)), missing(Some(cart)));
        assert!(top.len() > 3, "{} plants make room", top.len());
        assert!(inside == top && carried.is_empty(), "{} and {} plants make room", inside.len(), carried.len());
        std::fs::remove_dir_all(dir).ok();
    }
}
