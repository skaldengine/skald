//! Fernsichten: Was eine Zone mit `stand_in = "auto"` von weitem zeigt, macht die Engine aus der Zone selbst. Der Name
//! enthält die Prüfsumme von allem, woraus sie entsteht: Gibt es die Datei, stimmt sie.
mod dress;

use super::{Assets, Needs, cooker::outlook_name};
use crate::{
    files,
    scene::{Height, SceneDesc, ZoneDesc},
};
use anyhow::{Context, Result, ensure};
use skald_asset::{
    MESH_VERSION, TEX_VERSION, apart,
    outlook::{Fine, OUTLOOK_VERSION, outlook},
};
use skald_render::{LayerDesc, MaterialDesc};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    hash::{DefaultHasher, Hash, Hasher},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Instant,
};

/// An so vielen Stellen je Kante wird der Boden unter zwei Zonen aus derselben Datei verglichen
const SPOTS: usize = 6;
/// Unterschiede darunter sieht aus der Ferne niemand, in Metern
const STEP: f32 = 0.25;
/// So viele entstehen zugleich: Jede hält die Rohnetze ihres Ortes im Speicher
const HANDS: usize = 2;
const TRIANGLES: usize = 30_000;
const EDGE: usize = 2048;

/// Sieht jemand hin? Ohne Grafikkarte wären Fernsichten verlorene Zeit
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Far {
    #[default]
    Never,
    /// Fehlende entstehen, bevor es weitergeht
    Now,
    /// Beim Entwickeln nach dem ersten Laden: Die vorige genügt, die neue entsteht nebenher für den nächsten Anfang
    Later,
}
/// Was nicht gelang, wird nicht in jedem neuen Lauf wieder versucht. Das Schloss hält auch, wer gerade eine macht
#[derive(Clone, Default)]
pub struct Outlooks {
    failed: Arc<Mutex<BTreeSet<String>>>,
    busy: Arc<AtomicBool>,
}

type Mats = BTreeMap<String, MaterialDesc>;

/// Der Fehler, den man aus dem Abstand `near` gerade nicht mehr sieht: etwa ein Bildpunkt
fn fine(near: f32) -> Fine {
    let error = (near * 0.0012).clamp(0.05, 1.0);
    Fine { error, triangles: TRIANGLES, texel: error * 0.8, edge: EDGE }
}
/// Die Form des Bodens unter einer Zone, gemessen ab ihrem Nullpunkt
fn under(z: &ZoneDesc, land: Option<&Height>) -> u32 {
    let mut h = DefaultHasher::new();
    for k in (0..SPOTS * SPOTS).filter(|_| land.is_some()) {
        let at = |k: usize, size: f32| (k as f32 / (SPOTS - 1) as f32 - 0.5) * size;
        let (x, z_) = (z.pos.x + at(k % SPOTS, z.size[0]), z.pos.z + at(k / SPOTS, z.size[1]));
        let y = land.map_or(0.0, |l| l.at(x, z_)) - z.pos.y;
        ((y / STEP).round() as i64).hash(&mut h);
    }
    h.finish() as u32
}

impl Assets {
    /// Boden, auf dem diese Szene steht. Ein Land wird dafür fertig gerechnet
    pub fn soil_of(&self, name: &str, scene: &SceneDesc) -> Result<Option<Arc<Height>>> {
        Ok(match (scene.height.as_deref(), &scene.land) {
            // Gelände gibt es nur in 3D
            _ if scene.is_flat() => None,
            (_, Some(n)) => Some(Arc::new(Height::of_land(self.land(n)?))),
            (Some(""), _) => None,
            (Some(n), _) => Some(self.height_map(n).with_context(|| format!("scenes/{name}.toml, height"))?),
            _ => self.height.clone(),
        })
    }
    /// Zu jeder Zone dieser Szene der Name ihrer Fernsicht. `None`: Sie will keine, oder niemand sieht hin. Fehlende
    /// entstehen jetzt, das dauert beim ersten Mal
    pub fn outlooks(&self, scene: &SceneDesc, land: Option<&Arc<Height>>) -> Vec<Option<String>> {
        let none = || vec![None; scene.zone.len()];
        if self.far == Far::Never || !scene.zone.iter().any(|z| z.is_auto()) {
            return none();
        }
        let ground = land.map(|l| &**l);
        let made = match self.far {
            // Die Quellen, aus denen sich der genaue Name ergibt, gibt es im fertigen Spiel nicht mehr
            _ if files::finished() => return self.old_outlooks(scene, ground),
            Far::Later => self.outlook_names(scene, ground, &self.mats_by_name()).map(|all| {
                let have = |n: &Option<String>| n.as_ref().is_none_or(|n| self.cook.has_outlook(n));
                if all.iter().all(have) {
                    return all;
                }
                self.make_later(scene, land);
                let old = self.old_outlooks(scene, ground).into_iter();
                all.into_iter().zip(old).map(|(new, old)| new.filter(|n| self.cook.has_outlook(n)).or(old)).collect()
            }),
            _ => self.make_outlooks(scene, ground),
        };
        made.unwrap_or_else(|e| {
            log::warn!("The zones have no far view: {e:#}");
            none()
        })
    }
    /// Die Fernsichten, die es gibt, auch wenn sie nicht ganz passen
    fn old_outlooks(&self, scene: &SceneDesc, land: Option<&Height>) -> Vec<Option<String>> {
        let one = |z: &ZoneDesc| {
            let first = outlook_name(&z.scene);
            let same = format!("{first}{:08x}-", under(z, land));
            let near = format!("{same}{}-", z.near.round() as u32);
            [near, same, first].iter().find_map(|n| self.cook.find_outlook(n))
        };
        scene.zone.iter().map(|z| z.is_auto().then(|| one(z)).flatten()).collect()
    }
    /// Eine nach der anderen neben allem anderen: Wer gerade an einer Zone baut, soll nicht nach jedem Handgriff warten
    fn make_later(&self, scene: &SceneDesc, land: Option<&Arc<Height>>) {
        if self.outlook.busy.swap(true, Relaxed) {
            return;
        }
        let (a, s, l) = (Self { far: Far::Now, ..self.clone() }, scene.clone(), land.cloned());
        let work = move || {
            if let Err(e) = a.make_outlooks(&s, l.as_deref()) {
                log::warn!("The zones have no new far view: {e:#}");
            }
            a.outlook.busy.store(false, Relaxed);
        };
        let begun = std::thread::Builder::new().name("far view".into()).stack_size(8 << 20).spawn(work);
        if begun.is_err() {
            self.outlook.busy.store(false, Relaxed);
        }
    }
    fn mats_by_name(&self) -> Mats {
        // Ein Fehler darin hält das Spiel ohnehin auf und wird dort gemeldet
        self.materials().unwrap_or_default().into_iter().collect()
    }
    /// Wie die Fernsichten heißen müssen, die jetzt stimmen
    fn outlook_names(&self, scene: &SceneDesc, land: Option<&Height>, mats: &Mats) -> Result<Vec<Option<String>>> {
        let mut keys: HashMap<&str, u32> = HashMap::new();
        let mut names = vec![];
        for z in &scene.zone {
            if !z.is_auto() {
                names.push(None);
                continue;
            }
            let key = match keys.get(&*z.scene) {
                Some(k) => *k,
                None => *keys.entry(&z.scene).or_insert(self.outlook_key(&z.scene, mats)?),
            };
            let near = z.near.round() as u32;
            names.push(Some(format!("{}{:08x}-{near}-{key:08x}", outlook_name(&z.scene), under(z, land))));
        }
        Ok(names)
    }
    fn make_outlooks(&self, scene: &SceneDesc, land: Option<&Height>) -> Result<Vec<Option<String>>> {
        let mats = self.mats_by_name();
        let names = self.outlook_names(scene, land, &mats)?;
        let mut failed = self.outlook.failed.lock().unwrap_or_else(PoisonError::into_inner);
        let mut todo: BTreeMap<&String, &ZoneDesc> = BTreeMap::new();
        for (n, z) in names.iter().zip(&scene.zone).filter_map(|(n, z)| Some((n.as_ref()?, z))) {
            if !failed.contains(n) && !todo.contains_key(n) && !self.cook.has_outlook(n) {
                todo.insert(n, z);
            }
        }
        let todo: Vec<_> = todo.into_iter().collect();
        for c in todo.chunks(HANDS) {
            let made = apart(c, |(n, z)| Ok(self.make_outlook(n, z, land, &mats)))?;
            for ((n, z), r) in c.iter().zip(made) {
                if let Err(e) = r {
                    log::warn!("The far view of zone '{}' could not be made: {e:#}", z.scene);
                    failed.insert((*n).clone());
                }
            }
        }
        if !todo.is_empty() {
            self.cook.tidy_outlooks();
        }
        let good = |n: &String| !failed.contains(n);
        Ok(names.iter().map(|n| n.clone().filter(good)).collect())
    }
    /// Prüfsumme von allem, woraus die Fernsicht dieser Zone entsteht
    fn outlook_key(&self, scene: &str, mats: &Mats) -> Result<u32> {
        let mut h = DefaultHasher::new();
        (OUTLOOK_VERSION, MESH_VERSION, TEX_VERSION).hash(&mut h);
        let (d, need) = (self.scene(scene)?, self.needs_of(scene)?);
        format!("{d:?}").hash(&mut h);
        let mut used: BTreeSet<String> = d.descs().flat_map(|e| e.paint.values().cloned()).collect();
        for m in &need.models {
            super::stamp(&self.cook.mesh_files(m).0).hash(&mut h);
            used.extend(match self.models.get(m) {
                Some(i) => i.materials.clone(),
                None => self.cook.mesh_info(m)?.materials,
            });
        }
        for (n, m) in used.iter().filter_map(|n| Some((n, mats.get(n)?))) {
            (n, serde_json::to_string(m)?).hash(&mut h);
        }
        for s in &need.sets {
            let base = files::place(&self.cook.set_files(s).0, &format!("{s}_base.png"));
            super::stamp(&base).hash(&mut h);
        }
        Ok(h.finish() as u32)
    }
    fn make_outlook(&self, name: &str, z: &ZoneDesc, land: Option<&Height>, mats: &Mats) -> Result<()> {
        let t = Instant::now();
        let mut a = Self { far: Far::Never, ..self.clone() };
        a.load_infos(&self.needs_of(&z.scene)?.models)?;
        let all = crate::world::stood(&a, z, land)?;
        let mut w = dress::Wardrobe::new(self, mats);
        let things = w.dress(&all)?;
        ensure!(!things.is_empty(), "there is nothing in scenes/{}.toml that can be seen from afar", z.scene);
        let o = outlook(name, &w.models, &w.cards, &things, &fine(z.near))?;
        log::info!(
            "Far view of '{}': {} things, {} triangles, {}×{}, ±{:.2} m, {:.1} s",
            z.scene,
            things.len(),
            o.mesh.tri_material.len(),
            o.sets[0].size[0],
            o.sets[0].size[1],
            o.error,
            t.elapsed().as_secs_f32()
        );
        self.cook.keep_outlook(name, o, &w.cut())
    }
    /// Was eine Fernsicht auf der Karte braucht: sich selbst, und die Texturen des Laubs, das sein Material behält
    pub fn outlook_needs(&self, name: &str) -> Result<Needs> {
        let used = self.cook.mesh_info(name)?.materials;
        let all = if used.len() > 1 { self.materials()? } else { vec![] };
        let shelf = self.shelf_for(&all);
        let kept = all.iter().filter(|m| used.contains(&m.0)).flat_map(|(_, m)| m.every_set(&shelf)).cloned();
        Ok(Needs { models: [name.to_string()].into(), sets: kept.chain([name.to_string()]).collect() })
    }
    /// Materialien aller Fernsichten unter diesen Modellen
    pub fn outlook_materials<'a>(&self, models: impl Iterator<Item = &'a String>) -> Vec<(String, MaterialDesc)> {
        let one = |n: &String| {
            let info = self.cook.outlook_info(n)?;
            let a = LayerDesc { set: n.clone(), size: 1.0, uv: true, detail: 0.0, ..Default::default() };
            let lit = info.glow.iter().any(|v| *v > 0.0);
            // Wie alt etwas aussieht, steht schon in der Textur. Leuchten hängt am Zufallswert der Ecken
            let glow_mask = if lit { -1.0 } else { 0.0 };
            let m =
                MaterialDesc { a, emissive: info.glow, glow_mask, two_sided: true, vary: 0.0, ..Default::default() };
            Some((n.clone(), MaterialDesc { contact: Some(0.0), wear: Some(0.0), ..m }))
        };
        models.filter(|n| super::is_outlook(n)).filter_map(one).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn the_same_ground_shares_a_far_view() {
        let z = |x: f32, y: f32| ZoneDesc {
            scene: "farm".into(),
            pos: Vec3::new(x, y, 0.0),
            size: [40.0; 2],
            near: 100.0,
            stand_in: "auto".into(),
        };
        // Links eben auf 0, rechts eben auf 8, dazwischen ein Hang
        let y = |i: usize| ((i / 101) as f32 - 45.0).clamp(0.0, 8.0);
        let land = Height::new(101, -200.0, 4.0, (0..101 * 101).map(y).collect());
        let of = |x, y| under(&z(x, y), Some(&land));
        assert_eq!(of(-150.0, 0.0), of(-100.0, 0.0));
        assert_eq!(of(-150.0, 0.0), of(150.0, 8.0), "what counts is the ground seen from the zone");
        assert_ne!(of(-150.0, 0.0), of(150.0, 0.0));
        assert_ne!(of(-150.0, 0.0), of(0.0, 0.0));
        assert_eq!(under(&z(0.0, 0.0), None), under(&z(90.0, 3.0), None));
    }
}
