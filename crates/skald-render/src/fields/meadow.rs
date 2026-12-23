//! Bewuchs einer Landschaft: ein Feld, von dem ständig Stücke kommen und gehen. Alle liegen in einem Speicher auf der
//! Karte, und wie bei anderen Feldern sucht nur sie heraus, was im Bild ist. Die CPU trägt nach, was neu ist.
#[cfg(test)]
mod tests;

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
/// Ab dieser Sichtweite lichtet sich eine Art nach hinten allmählich: Sonst stünde ein ferner Wald so dicht wie ein
/// naher und kostete am meisten, wo man am wenigsten von ihm sieht. Gegenstück: `TALL` in shaders/fields.slang
const TALL: f32 = 1000.0;
/// Um welchen Anteil ihrer Sichtweite manche Pflanzen einer Art früher verschwinden als die letzte
pub(crate) fn uneven(far: f32) -> f32 {
    if far >= TALL { 0.6 } else { 0.3 }
}
/// So viel breiter ist eine Pflanze in `d` Metern, damit die übrigen ihre Lücken teils füllen. `far`: wie weit man ihre
/// Art sieht, `limit`: bis zu welchem Teil davon in diesem Bild etwas steht. Dasselbe in `look`, shaders/fields.slang
pub(crate) fn wider(far: f32, limit: f32, d: f32) -> f32 {
    if far >= TALL { 1.0 + 0.25 * ((d / (far * limit) - 0.4) / 0.6).clamp(0.0, 1.0) } else { 1.0 }
}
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
    /// Die Modelle sind anders groß, alle Kugeln stimmen nicht mehr. Die Pflanzen selbst bleiben, wie sie sind
    round: bool,
    /// Ändert sich mit jedem Stück, das kommt, geht oder anders wird
    age: u64,
    /// Sichtweite der Arten, beim Gras negativ
    fars: Vec<f32>,
    card: Option<Card>,
}
/// Was auf der Karte liegt, Platz für `room` Blöcke
struct Card {
    seeds: Buffer,
    /// Kugel um jeden Block
    balls: Buffer,
    /// Wie weit man etwas daraus sieht, siehe [`Soil::far`]
    fars: Buffer,
    room: u32,
}
impl Soil {
    pub fn new(sorts: &[Sort]) -> Self {
        Self { fars: sorts.iter().map(|s| if s.grass { -s.far } else { s.far }).collect(), ..Default::default() }
    }
    /// Weiter weg ist von diesen Kopien nichts zu sehen. Negativ: Es ist Gras, für das eine eigene Grenze gilt. In einem
    /// Stück steht nie beides
    fn far(&self, some: &[Seed]) -> f32 {
        let far = |s: &Seed| self.fars.get(s.kind as usize).copied().unwrap_or(f32::MAX);
        some.iter().map(far).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0)
    }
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
        self.beds.values_mut().for_each(|b| b.measure(&self.sizes));
        self.round = true;
    }
    /// Kugeln aller Plätze. Was noch unterwegs ist, bleibt bis dahin unsichtbar
    fn rounds(&self) -> Vec<[f32; 4]> {
        let mut all = vec![NOTHING; self.top as usize];
        for b in self.beds.values() {
            b.slots.iter().zip(&b.balls).for_each(|(s, ball)| all[*s as usize] = *ball);
        }
        self.open.keys().for_each(|s| all[*s as usize] = NOTHING);
        all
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
        if self.card.as_ref().is_none_or(|c| c.room < self.top) {
            let room = self.top.next_power_of_two().max(1024);
            let (seed, ball, far) = ((BLOCK * size_of::<Seed>()) as u64, size_of::<[f32; 4]>() as u64, 4);
            let seeds = gpu.gpu_buffer("plants", room as u64 * seed)?;
            let balls = gpu.gpu_buffer("plant blocks", room as u64 * ball)?;
            let fars = gpu.gpu_buffer("plant reaches", room as u64 * far)?;
            // Was schon da ist, zieht auf der Karte um. Auf allen anderen Plätzen steht nichts, bis etwas hinkommt
            cmd.barrier();
            let had = self.card.take().map_or(0, |c| {
                cmd.copy_buffer(&c.seeds, 0, &seeds, 0, c.room as u64 * seed);
                cmd.copy_buffer(&c.balls, 0, &balls, 0, c.room as u64 * ball);
                cmd.copy_buffer(&c.fars, 0, &fars, 0, c.room as u64 * far);
                c.room
            });
            cmd.upload(&balls, had as u64 * ball, &vec![NOTHING; (room - had) as usize]);
            self.card = Some(Card { seeds, balls, fars, room });
        }
        let Some(Card { seeds, balls, fars, .. }) = &self.card else { return Ok(()) };
        if self.open.is_empty() && !self.round {
            return Ok(());
        }
        cmd.barrier();
        if std::mem::take(&mut self.round) {
            cmd.upload(balls, 0, &self.rounds());
            cmd.barrier();
        }
        let mut run = Run::default();
        for _ in 0..PORTION {
            let Some((slot, what)) = self.open.pop_first() else { break };
            if run.first + run.balls.len() as u32 != slot {
                run.write(cmd, seeds, balls, fars);
                run.first = slot;
            }
            let bed = what.and_then(|(k, i)| Some((self.beds.get(&k)?, i as usize)));
            let some = bed.map_or(&[] as &[Seed], |(b, i)| &b.seeds[i * BLOCK..b.seeds.len().min((i + 1) * BLOCK)]);
            run.seeds.extend_from_slice(some);
            run.balls.push(bed.map_or(NOTHING, |(b, i)| b.balls[i]));
            run.fars.push(self.far(some));
            run.seeds.resize(run.balls.len() * BLOCK, Seed::zeroed());
        }
        run.write(cmd, seeds, balls, fars);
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
        let Some(card) = &soil.card else { return Ok(None) };
        let kinds: Vec<KindGpu> = self.sorts.iter().map(|s| self.kind(res, s)).collect();
        Ok(Some(FieldGpu {
            seeds: card.seeds.addr,
            blocks: card.balls.addr,
            reaches: card.fars.addr,
            limit: [self.limit[0], self.limit[1]],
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
