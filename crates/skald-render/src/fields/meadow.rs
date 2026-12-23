//! Bewuchs einer Landschaft: ein Feld, von dem ständig Stücke kommen und gehen. Alle liegen in einem Speicher auf der
//! Karte, und wie bei anderen Feldern sucht nur sie heraus, was im Bild ist. Die CPU trägt nach, was neu ist.
use super::{
    BLOCK, Seed, ball, largest, next,
    run::Run,
    store::{FieldGpu, KindGpu, bare, widest},
};
use crate::{I_WIND, View, res::Resources};
use anyhow::Result;
use bytemuck::Zeroable;
use glam::Vec3;
use skald_gpu::{Buffer, Cmd, Gpu};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard},
};

/// Blöcke, die ein Bild höchstens nachträgt: Sie gehen durch den Speicher für ein Bild
const PORTION: usize = 5000;
/// Halbmesser für Modelle, die noch nicht da sind
const UNKNOWN: f32 = 4.0;
/// Hier liegt nichts
const NOTHING: [f32; 4] = [0.0, 0.0, 0.0, -1e9];

/// Ein Modell einer Art: Worauf `Seed::kind` zeigt
#[derive(Clone, Debug)]
pub struct Sort {
    pub model: String,
    pub far: f32,
    pub detail: f32,
    pub wind: bool,
    pub rt: bool,
    /// Steht nach außen hin dünner, und `Growth::amount` gilt dafür
    pub grass: bool,
    /// So weit greift es um sich: So viel Abstand hält es zu Häusern
    pub reach: f32,
}
/// Pflanzen eines Stücks Land, nach Orten sortiert
pub struct Bed {
    pub seeds: Vec<Seed>,
    /// Kugel um je [`BLOCK`] davon, die größte darin und ihr Platz auf der Karte
    pub(super) balls: Vec<[f32; 4]>,
    pub(super) most: Vec<f32>,
    /// Welche Modelle hier vorkommen
    pub(super) kinds: Vec<u16>,
    slots: Vec<u32>,
    /// Kugel um alles
    pub mid: Vec3,
    pub radius: f32,
    /// Etwas davon wirft einen Schatten
    pub rt: bool,
    /// Eindeutig, so lange das Programm läuft
    pub version: u64,
}
impl Bed {
    fn measure(&mut self, sizes: &[f32]) {
        self.balls = self.seeds.chunks(BLOCK).map(|s| ball(s, sizes)).collect();
        self.most = self.seeds.chunks(BLOCK).map(largest).collect();
        let all = ball(&self.seeds, sizes);
        (self.mid, self.radius) = (Vec3::from_slice(&all), all[3]);
        self.version = next();
    }
}
#[derive(Default)]
pub struct Soil {
    beds: BTreeMap<u64, Bed>,
    /// Halbmesser der Modelle um ihren Ursprung
    sizes: Vec<f32>,
    /// Freie Plätze unterhalb von `top`
    free: Vec<u32>,
    top: u32,
    /// Plätze, die auf der Karte noch nicht stimmen, und was dort hingehört
    open: BTreeMap<u32, Option<(u64, u32)>>,
    /// Ändert sich mit jedem Stück, das kommt, geht oder anders wird
    age: u64,
    /// Kopien und Kugeln auf der Karte, Platz für so viele Blöcke
    card: Option<(Buffer, Buffer, u32)>,
}
impl Soil {
    pub fn beds(&self) -> &BTreeMap<u64, Bed> {
        &self.beds
    }
    pub(super) fn age(&self) -> u64 {
        self.age
    }
    pub fn count(&self) -> usize {
        self.beds.values().map(|b| b.seeds.len()).sum()
    }
    /// Halbmesser der Modelle um ihren Ursprung, `None`: noch nicht da
    pub fn resize(&mut self, sizes: impl Iterator<Item = Option<f32>>) {
        let new: Vec<f32> = sizes.map(|s| s.unwrap_or(UNKNOWN)).collect();
        if new == self.sizes {
            return;
        }
        (self.sizes, self.age) = (new, next());
        for (k, b) in &mut self.beds {
            b.measure(&self.sizes);
            self.open.extend(b.slots.iter().enumerate().map(|(i, s)| (*s, Some((*k, i as u32)))));
        }
    }
    /// Ein Stück kommt dazu. `seeds`: nach Orten sortiert
    pub fn put(&mut self, key: u64, seeds: Vec<Seed>, rt: bool) {
        self.take(key);
        if seeds.is_empty() {
            return;
        }
        let mut kinds: Vec<u16> = seeds.iter().map(|s| s.kind).collect();
        kinds.sort_unstable();
        kinds.dedup();
        let (balls, most, slots) = (vec![], vec![], vec![]);
        let mut b = Bed { seeds, balls, most, kinds, slots, mid: Vec3::ZERO, radius: 0.0, rt, version: 0 };
        b.measure(&self.sizes);
        for i in 0..b.balls.len() as u32 {
            let slot = self.free.pop().unwrap_or_else(|| {
                self.top += 1;
                self.top - 1
            });
            b.slots.push(slot);
            self.open.insert(slot, Some((key, i)));
        }
        self.beds.insert(key, b);
        self.age = next();
    }
    pub fn take(&mut self, key: u64) {
        let Some(b) = self.beds.remove(&key) else { return };
        self.open.extend(b.slots.iter().map(|s| (*s, None)));
        self.free.extend(b.slots);
        self.age = next();
    }
    /// In diesem Stück steht nur noch, wozu `grows` ja sagt. Verborgene haben eine negative Größe
    pub fn weed(&mut self, key: u64, grows: impl Fn(&Seed) -> bool) {
        let Some(b) = self.beds.get_mut(&key) else { return };
        let mut new = false;
        for (i, some) in b.seeds.chunks_mut(BLOCK).enumerate() {
            let mut other = false;
            for s in some {
                if grows(s) != (s.scale > 0.0) {
                    (s.scale, other) = (-s.scale, true);
                }
            }
            if other {
                self.open.insert(b.slots[i], Some((key, i as u32)));
                new = true;
            }
        }
        if new {
            b.version = next();
            self.age = b.version;
        }
    }
    /// Auf die Karte bringen, was sich geändert hat
    fn follow(&mut self, cmd: &Cmd, gpu: &Gpu) -> Result<()> {
        if self.card.as_ref().is_none_or(|c| c.2 < self.top) {
            let room = self.top.next_power_of_two().max(1024);
            let (seed, ball) = ((BLOCK * size_of::<Seed>()) as u64, size_of::<[f32; 4]>() as u64);
            let seeds = gpu.gpu_buffer("plants", room as u64 * seed)?;
            let balls = gpu.gpu_buffer("plant blocks", room as u64 * ball)?;
            // Was schon da ist, zieht auf der Karte um. Auf allen anderen Plätzen steht nichts, bis etwas hinkommt
            cmd.barrier();
            let had = self.card.take().map_or(0, |(s, b, had)| {
                cmd.copy_buffer(&s, 0, &seeds, 0, had as u64 * seed);
                cmd.copy_buffer(&b, 0, &balls, 0, had as u64 * ball);
                had
            });
            cmd.upload(&balls, had as u64 * ball, &vec![NOTHING; (room - had) as usize]);
            self.card = Some((seeds, balls, room));
        }
        let Some((seeds, balls, _)) = &self.card else { return Ok(()) };
        if self.open.is_empty() {
            return Ok(());
        }
        cmd.barrier();
        let mut run = Run::default();
        for _ in 0..PORTION {
            let Some((slot, what)) = self.open.pop_first() else { break };
            if run.first + run.balls.len() as u32 != slot {
                run.write(cmd, seeds, balls);
                run.first = slot;
            }
            let bed = what.and_then(|(k, i)| Some((self.beds.get(&k)?, i as usize)));
            let some = bed.map_or(&[] as &[Seed], |(b, i)| &b.seeds[i * BLOCK..b.seeds.len().min((i + 1) * BLOCK)]);
            run.seeds.extend_from_slice(some);
            run.balls.push(bed.map_or(NOTHING, |(b, i)| b.balls[i]));
            run.seeds.resize(run.balls.len() * BLOCK, Seed::zeroed());
        }
        run.write(cmd, seeds, balls);
        cmd.barrier();
        Ok(())
    }
}

/// Der Bewuchs, wie ihn eine Kamera sieht
#[derive(Clone)]
pub struct Growth {
    pub soil: Arc<Mutex<Soil>>,
    pub sorts: Arc<Vec<Sort>>,
    /// Bis zu welchem Teil ihrer Sichtweite etwas steht: Gras, alles andere, und alles andere für Strahlen
    pub limit: [f32; 3],
    pub snow: f32,
    /// Anteil des Grases
    pub amount: f32,
}
impl Growth {
    pub fn soil(&self) -> MutexGuard<'_, Soil> {
        self.soil.lock().unwrap()
    }
    /// Lässt etwas davon Licht durch?
    pub(crate) fn is_clear(&self, res: &Resources) -> bool {
        let mut known = self.sorts.iter().filter_map(|s| res.mesh_ids.get(&s.model));
        known.any(|i| res.meshes[*i as usize].clear.kinds != 0)
    }
    fn kind(&self, res: &Resources, s: &Sort) -> KindGpu {
        let k = bare(res, &s.model);
        // Dünne Blätter verschwinden in groben Stufen, und große Lappen statt Laub sieht man weit
        let cards = k.mesh != u32::MAX && res.meshes[k.mesh as usize].info.cards;
        KindGpu {
            flags: k.flags | if s.wind { I_WIND } else { 0 },
            lod_bias: s.detail * if cards { 1.5 } else { 1.0 },
            far: s.far,
            limit: self.limit[!s.grass as usize],
            amount: if s.grass { self.amount } else { -1.0 },
            ..k
        }
    }
    /// Das Feld für die Shader
    pub(super) fn field(&self, cmd: &Cmd, res: &Resources, v: &View) -> Result<Option<FieldGpu>> {
        let mut soil = self.soil();
        if soil.top == 0 {
            return Ok(None);
        }
        soil.follow(cmd, &res.gpu)?;
        let Some((seeds, balls, _)) = &soil.card else { return Ok(None) };
        let kinds: Vec<KindGpu> = self.sorts.iter().map(|s| self.kind(res, s)).collect();
        Ok(Some(FieldGpu {
            seeds: seeds.addr,
            blocks: balls.addr,
            kinds: cmd.data(&kinds),
            count: soil.top * BLOCK as u32,
            block_count: soil.top,
            snow: self.snow,
            least: v.snow_least,
            reach: widest(&kinds),
            ..Zeroable::zeroed()
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;
    fn seeds(n: usize) -> Vec<Seed> {
        (0..n).map(|i| Seed::new(Vec3::X * i as f32, Quat::IDENTITY, 1.0, 0, 0.5)).collect()
    }
    #[test]
    fn places_are_used_again() {
        let mut s = Soil::default();
        s.resize([Some(1.0)].into_iter());
        s.put(1, seeds(130), true);
        s.put(2, seeds(10), false);
        assert_eq!((s.top, s.count()), (4, 140));
        s.take(1);
        assert_eq!(s.open.values().filter(|o| o.is_none()).count(), 3);
        s.put(3, seeds(100), true);
        assert_eq!((s.top, s.free.len()), (4, 1));
        assert_eq!(s.open.values().filter(|o| o.is_some()).count(), 3);
    }
    #[test]
    fn a_felled_tree_leaves_and_comes_back() {
        let mut s = Soil::default();
        s.resize([None].into_iter());
        s.put(1, seeds(100), true);
        s.open.clear();
        let old = s.beds[&1].version;
        s.weed(1, |s| s.pos[0] != 70.0);
        assert_eq!(s.beds[&1].seeds[70].scale, -1.0);
        assert!(s.open.len() == 1 && s.beds[&1].version > old);
        s.weed(1, |_| true);
        assert_eq!(s.beds[&1].seeds[70].scale, 1.0);
    }
    #[test]
    fn a_house_hides_only_what_is_under_it() {
        let mut s = Soil::default();
        s.resize([None].into_iter());
        s.put(1, seeds(200), true);
        s.open.clear();
        let beside = |s: &Seed| !(70.0..80.0).contains(&s.pos[0]);
        s.weed(1, beside);
        assert_eq!(s.beds[&1].seeds.iter().filter(|s| s.scale < 0.0).count(), 10);
        assert_eq!(s.open.len(), 1, "the other blocks stay as they are");
        let old = s.beds[&1].version;
        s.weed(1, beside);
        assert_eq!(s.beds[&1].version, old, "nothing changed");
        s.weed(1, |_| true);
        assert!(s.beds[&1].seeds.iter().all(|s| s.scale == 1.0));
    }
}
