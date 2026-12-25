//! Häuser und andere große Dinge der Szene: Wo sie stehen, wächst nichts durch Wände und Dach.
use super::Scape;
use crate::{land::Country, world::World};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_land::flora::Kind;
use skald_work::gather;
use std::{collections::HashSet, sync::Arc};

/// Was eine kleinere halbe Kante hat, steht zwischen den Pflanzen, statt sie zu verdrängen
const LEAST: f32 = 0.7;
/// Größeres ist kein Haus, sondern Gelände
const MOST: f32 = 40.0;
/// So viele bekommen in einem Bild ihren Platz, wenn eine Zone kommt
const PORTION: usize = 2;

/// Grundfläche eines Dings
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct House {
    mid: Vec2,
    right: Vec2,
    half: Vec2,
}
/// Ein Haus und die Pflanzen, die ihm weichen
pub(super) struct Lot {
    house: House,
    plants: Vec<u64>,
    /// Das Rechteck, in dem sie standen
    lo: Vec2,
    hi: Vec2,
}
impl House {
    /// Gleich, solange es unverändert dasteht
    fn key(&self) -> [u32; 6] {
        let (m, r, h) = (self.mid, self.right, self.half);
        [m.x, m.y, r.x, r.y, h.x, h.y].map(f32::to_bits)
    }
    /// Abstand zu seiner Wand, innen 0
    fn away(&self, p: Vec2) -> f32 {
        let d = p - self.mid;
        let own = Vec2::new(d.dot(self.right), d.dot(self.right.perp()));
        (own.abs() - self.half).max(Vec2::ZERO).length()
    }
    /// Halbe Kanten des Rechtecks darum, das nach Norden zeigt
    fn reach(&self) -> Vec2 {
        self.right.abs() * self.half.x + self.right.perp().abs() * self.half.y
    }
}
impl Scape {
    /// Was nicht mehr da ist: gefällt, ein Haus steht an seiner Stelle, oder der Boden ist fort
    pub(super) fn count_gone(&mut self) {
        self.gone = if self.built.is_empty() && self.torn.is_empty() {
            self.felled.clone()
        } else {
            Arc::new([&self.felled, &self.built, &self.torn].into_iter().flat_map(|s| s.iter()).copied().collect())
        };
    }
}
impl World {
    fn houses(&self) -> Vec<House> {
        let one = |e: &crate::world::Entity| {
            let fixed = e.visible && e.char.is_none() && e.held.is_none() && !self.is_carried(e.id);
            let firm = e.body.as_ref().is_some_and(|b| b.on && b.mass <= 0.0);
            // Straßen, Mauern und Zäune des Landes räumen selbst
            if !fixed || !firm || e.tags.iter().any(|t| t == "land") {
                return None;
            }
            let m = self.models.get(&e.model).filter(|m| !m.ground)?;
            let half = (m.max - m.min) * 0.5 * e.scale.abs();
            let mid = e.pos + e.rot * ((m.max + m.min) * 0.5 * e.scale);
            if half.x.min(half.y).min(half.z) < LEAST || half.x.max(half.z) > MOST {
                return None;
            }
            // Nur was auf dem Boden steht oder in ihm steckt
            let y = self.ground(mid.x, mid.z);
            let stands = mid.y - half.y < y + 1.5 && mid.y + half.y > y + 0.5;
            let right = (e.rot * Vec3::X).xz().normalize_or(Vec2::X);
            stands.then_some(House { mid: mid.xz(), right, half: half.xz() })
        };
        self.entities.iter().filter_map(one).collect()
    }
    /// Platz machen für alles Große, was in der Szene steht. Was davon schon stand, kostet nichts. `now`: gleich für
    /// alles, sonst nach und nach mit [`Self::tend_room`]
    pub(crate) fn make_room(&mut self, now: bool) {
        if self.scape.as_ref().is_none_or(|s| s.country.flora.kinds.is_empty()) {
            return;
        }
        let houses = self.houses();
        let Some(s) = &mut self.scape else { return };
        let there: HashSet<_> = houses.iter().map(House::key).collect();
        let (stay, left): (Vec<Lot>, Vec<Lot>) =
            std::mem::take(&mut s.lots).into_iter().partition(|l| there.contains(&l.house.key()));
        let old: HashSet<_> = stay.iter().map(|l| l.house.key()).collect();
        s.lots = stay;
        s.wait = houses.into_iter().filter(|h| !old.contains(&h.key())).collect();
        self.move_lots(areas(&left));
        self.tend_room(now);
    }
    /// Einmal je Bild: für die nächsten, die noch keinen Platz haben
    pub(super) fn tend_room(&mut self, all: bool) {
        let Some(s) = self.scape.as_mut().filter(|s| !s.wait.is_empty()) else { return };
        let rest = if all { 0 } else { s.wait.len().saturating_sub(PORTION) };
        let next = s.wait.split_off(rest);
        let new = lots(&s.country, &next);
        let areas = areas(&new);
        s.lots.extend(new);
        self.move_lots(areas);
    }
    /// In diesen Rechtecken fehlen jetzt andere Pflanzen: Die Stämme dort entstehen neu, soweit sie noch dürfen
    fn move_lots(&mut self, areas: Vec<(Vec2, Vec2)>) {
        let Some(s) = self.scape.as_mut().filter(|_| !areas.is_empty()) else { return };
        s.built = Arc::new(s.lots.iter().flat_map(|l| &l.plants).copied().collect());
        s.count_gone();
        self.clear_trunks(&areas, true);
    }
}
fn areas(all: &[Lot]) -> Vec<(Vec2, Vec2)> {
    all.iter().filter(|l| !l.plants.is_empty()).map(|l| (l.lo, l.hi)).collect()
}
/// Welche Pflanzen diesen Häusern weichen
fn lots(c: &Country, all: &[House]) -> Vec<Lot> {
    let n = c.flora.kinds.len();
    let found: Vec<(usize, u64, Vec2)> = gather(all.len() * n, 1, |part, out| {
        for q in part {
            let (h, k) = (&all[q / n], q % n);
            let own = |o: &Kind| std::ptr::eq(o, &c.flora.kinds[k]);
            let r = h.reach() + c.flora.widest(k);
            let near = c.flora.some(&c.land, h.mid - r, h.mid + r, &own, &HashSet::new());
            let hit = near.iter().filter(|p| h.away(p.pos.xz()) < c.flora.crown(p));
            out.extend(hit.map(|p| (q / n, p.id, p.pos.xz())));
        }
    });
    let empty = |h: &House| Lot { house: *h, plants: vec![], lo: Vec2::MAX, hi: Vec2::MIN };
    let mut out: Vec<Lot> = all.iter().map(empty).collect();
    for (i, id, p) in found {
        let l = &mut out[i];
        l.plants.push(id);
        (l.lo, l.hi) = (l.lo.min(p), l.hi.max(p));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::{Assets, Height},
        scene::{ColliderDesc, EntityDesc, SceneDesc},
    };
    use skald_asset::MeshInfo;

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
            w.make_room(true);
            w.scape.as_ref().unwrap().built.clone()
        };
        let (top, inside, carried) = (missing(None), missing(Some(folder)), missing(Some(cart)));
        assert!(top.len() > 3, "{} plants make room", top.len());
        assert!(inside == top && carried.is_empty(), "{} and {} plants make room", inside.len(), carried.len());
        std::fs::remove_dir_all(dir).ok();
    }
    #[test]
    fn a_house_knows_its_walls() {
        // Um 90 Grad gedreht: lang von Nord nach Süd
        let h = House { mid: Vec2::new(10.0, 0.0), right: Vec2::Y, half: Vec2::new(5.0, 2.0) };
        assert_eq!(h.away(Vec2::new(11.0, 4.0)), 0.0);
        assert!((h.away(Vec2::new(10.0, 8.0)) - 3.0).abs() < 1e-5 && (h.away(Vec2::new(14.0, 0.0)) - 2.0).abs() < 1e-5);
        assert_eq!(h.reach(), Vec2::new(2.0, 5.0));
        assert_ne!(h.key(), House { mid: Vec2::new(10.0, 0.5), ..h }.key());
    }
}
