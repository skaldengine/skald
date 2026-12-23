//! Felder auf der Karte und was die Shader über sie wissen müssen.
use super::{
    BLOCK, Field,
    crowd::{self, Herd},
    laid::{GONE, Laid},
};
use crate::{I_WIND, View, frame::Rays, gpu_types::InstanceGpu, res::Resources};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu};
use std::collections::HashMap;

/// Gegenstück: `Kind` in shaders/fields.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct KindGpu {
    pub mesh: u32,
    pub flags: u32,
    pub lod_bias: f32,
    /// Eigene Sichtweite, 0 = die des Felds, und bis zu welchem Teil davon in diesem Bild etwas steht
    pub far: f32,
    pub limit: f32,
    /// Ab 0: Steht nach außen hin dünner, und nur dieser Anteil. Darunter: nicht
    pub amount: f32,
    /// So weit verschiebt ein Shader des Spiels die Ecken
    pub reach: f32,
    /// Eigene Materialien: Stelle in `FieldGpu::paints`, um 1 höher. 0 = die des Netzes
    pub paint: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FieldGpu {
    pub seeds: u64,
    pub blocks: u64,
    pub kinds: u64,
    pub count: u32,
    pub block_count: u32,
    pub snow: f32,
    pub far: f32,
    pub rt: u32,
    /// Echter Schnee liegt mindestens so hoch
    pub least: f32,
    /// Dieser Anteil fehlt auf schwachen Karten, nah bleibt alles stehen
    pub fewer: f32,
    /// So weit verschiebt ein Shader des Spiels die Ecken höchstens, bei allen Modellen
    pub reach: f32,
    /// Gehende statt fester Kopien, 0 = keine. Siehe `crowd.rs`
    pub walkers: u64,
    pub gaits: u64,
    pub part: f32,
    pub was: f32,
    pub time: f32,
    pub pad_w: u32,
    /// Nummern von Materialien, siehe `KindGpu::paint`
    pub paints: u64,
    /// Je Block eigene Sichtweite, bei Gras negativ, und seit wann er wächst. 0 = es gilt nur `far`. Dazu die Grenze
    /// dieses Bildes: für Gras und für alles andere
    pub marks: u64,
    pub limit: [f32; 2],
}
/// Platz für sichtbare Kopien: am Anfang und höchstens
const ROWS: u32 = 1 << 16;
const MOST_ROWS: u32 = 1 << 20;
/// Der Platz für die Dinge wächst in solchen Schritten, damit die nahen Kopien dahinter liegen bleiben können
const THINGS: u32 = 2048;
/// Der ganze Platz vor den sichtbaren Kopien wächst in solchen
const FRONT: u32 = 1 << 15;

struct Bed {
    buf: Buffer,
    /// Beginn der Blöcke
    blocks: u64,
    used: u64,
    /// Fassung des Felds, die auf der Karte liegt
    version: u64,
}
#[derive(Default)]
pub struct Fields {
    beds: HashMap<u64, Bed>,
    /// Bestellte Felder mit der Fassung, die unterwegs ist
    sown: HashMap<u64, u64>,
    /// Zeilen der Instanztabelle, wenn es Felder gibt: vorn die Dinge, dann die nahen Kopien, dahinter schreibt die Karte
    table: Option<Buffer>,
    rows: u32,
    herd: Option<Herd>,
    /// Hier beginnen die nahen Kopien, und wann der Platz davor zuletzt gebraucht wurde
    first: u32,
    tight: u64,
    laid: Laid,
    pub near: super::near::Near,
}
/// Die Felder eines Bildes
pub struct FieldSet {
    pub at: u64,
    /// Blöcke jedes Felds
    pub blocks: Vec<u32>,
    /// Eine der Kopien hat ein Material mit einem Shader des Spiels
    pub own: bool,
}

impl Fields {
    /// Fehlende anlegen. `wait`: jetzt gleich, sonst eins je Bild
    pub fn prepare(&mut self, res: &mut Resources, v: &View, n: u64, wait: bool) -> Result<()> {
        for f in &v.fields {
            if let Some(b) = self.beds.get_mut(&f.key) {
                b.used = n;
            } else if wait || !res.stream.sowing() {
                res.sow(f, !wait)?;
                self.sown.entry(f.key).or_insert(f.version);
            }
        }
        for (key, buf) in res.grown(n, wait)? {
            let version = self.sown.remove(&key).unwrap_or(0);
            if let Some(f) = v.fields.iter().find(|f| f.key == key) {
                self.beds.insert(key, Bed { buf, blocks: size_of_val(&f.seeds[..]) as u64, used: n, version });
            } else {
                res.gpu.destroy_buffer(buf);
            }
        }
        let old: Vec<u64> = self.beds.iter().filter(|b| b.1.used + 120 < n).map(|b| *b.0).collect();
        for k in old {
            res.gpu.destroy_buffer(self.beds.remove(&k).unwrap().buf);
        }
        Ok(())
    }
    /// Alles in eine Tabelle: die Dinge, die nahen Kopien samt ihren Einträgen für die Strahlen und Platz für die sichtbaren,
    /// von denen zuletzt `seen` im Bild waren. Von den nahen reist nur, was sich geändert hat. `now`: Nummer des Bildes.
    /// Rückgabe: Adresse, erste freie Zeile und wie viele
    pub fn lay(
        &mut self,
        gpu: &Gpu,
        cmd: &Cmd,
        things: &[InstanceGpu],
        rays: &mut Rays,
        seen: u32,
        now: u64,
    ) -> Result<(u64, [u32; 2])> {
        self.rows = self.rows.max(ROWS);
        while seen > self.rows / 4 * 3 && self.rows < MOST_ROWS {
            self.rows *= 2;
        }
        let n = things.len() as u32;
        if n + 2 * THINGS >= self.first {
            self.tight = now;
        }
        // Kürzer wird er erst nach einer Weile: Jede Kamera hat etwas andere Zeilen
        if n > self.first || now > self.tight + GONE {
            self.first = (n + THINGS / 2).next_multiple_of(THINGS);
            self.tight = now;
        }
        let who = self.near.id();
        let at = self.laid.take(self.first, who, self.near.end(), now);
        let free = self.laid.end();
        let need = (free.next_multiple_of(FRONT) + self.rows) as u64 * size_of::<InstanceGpu>() as u64;
        if self.table.as_ref().is_none_or(|b| b.size < need) {
            let new = gpu.gpu_buffer("instances", need)?;
            self.table.replace(new).into_iter().for_each(|b| gpu.destroy_buffer(b));
            self.laid.forget();
        }
        let table = self.table.as_ref().unwrap();
        cmd.barrier();
        cmd.upload(table, 0, things);
        self.near.upload(cmd, table, at, self.laid.fill(who));
        cmd.barrier();
        self.near.rays(at, rays);
        Ok((table.addr, [free, self.rows]))
    }
    /// Verborgene und wiedergekehrte Kopien nachtragen, blockweise
    fn update(&mut self, cmd: &Cmd, v: &View) {
        let old: Vec<_> =
            v.fields.iter().filter(|f| self.beds.get(&f.key).is_some_and(|b| b.version != f.version)).collect();
        if old.is_empty() {
            return;
        }
        cmd.barrier();
        for f in old {
            let Some(b) = self.beds.get_mut(&f.key) else { continue };
            for k in f.since(b.version).unwrap_or_else(|| (0..f.blocks.len() as u32).collect()) {
                let from = k as usize * BLOCK;
                let some = &f.seeds[from..f.seeds.len().min(from + BLOCK)];
                cmd.upload(&b.buf, (from * size_of::<super::Seed>()) as u64, some);
            }
            b.version = f.version;
        }
        cmd.barrier();
    }
    pub fn list(&mut self, cmd: &Cmd, res: &Resources, v: &View) -> Result<FieldSet> {
        self.update(cmd, v);
        let (mut all, mut blocks) = (vec![], vec![]);
        for f in &v.fields {
            let Some(b) = self.beds.get(&f.key) else { continue };
            let kinds: Vec<KindGpu> = f.looks.models.iter().map(|m| kind(res, m, f)).collect();
            all.push(FieldGpu {
                seeds: b.buf.addr,
                blocks: b.buf.addr + b.blocks,
                kinds: cmd.data(&kinds),
                count: f.seeds.len() as u32,
                block_count: f.blocks.len() as u32,
                snow: snow(f, v),
                far: f.looks.far,
                rt: f.looks.rt as u32,
                least: v.snow_least,
                fewer: if f.looks.rt || f.looks.far <= 0.0 { 0.0 } else { v.fewer },
                reach: widest(&kinds),
                ..Zeroable::zeroed()
            });
            blocks.push(f.blocks.len() as u32);
        }
        if let Some(f) = v.growth.as_ref().map(|g| g.field(cmd, res, v)).transpose()?.flatten() {
            all.push(f);
            blocks.push(f.block_count);
        }
        if let Some(f) = Herd::follow(&mut self.herd, cmd, res, v.crowd.as_ref())? {
            all.push(f);
            blocks.push(f.block_count);
        }
        let own = res.own.any() && has_own(res, v);
        Ok(FieldSet { at: if all.is_empty() { 0 } else { cmd.data(&all) }, blocks, own })
    }
}
/// Trägt eine der vielen Kopien ein Material mit einem Shader des Spiels?
fn has_own(res: &Resources, v: &View) -> bool {
    let fields = v.fields.iter().flat_map(|f| &f.looks.models);
    let plants = v.growth.iter().flat_map(|g| g.sorts.iter().map(|s| &s.model));
    let mut walkers = v.crowd.iter().flat_map(|c| c.dresses());
    fields.chain(plants).any(|m| bare(res, m).flags & crate::view::I_OWN != 0)
        || walkers.any(|d| crowd::owned(res, d).any)
}
fn kind(res: &Resources, model: &str, f: &Field) -> KindGpu {
    let mut k = bare(res, model);
    k.flags |= if f.looks.wind { I_WIND } else { 0 };
    k.lod_bias = lod_bias(res, Some(k.mesh).filter(|m| *m != u32::MAX), f);
    k
}
/// Blöcke am Rand des Bildes brauchen so viel Platz mehr
pub(super) fn widest(kinds: &[KindGpu]) -> f32 {
    kinds.iter().fold(0.0, |m, k| k.reach.max(m))
}
/// Fehlt das Netz noch, bleibt die Kopie unsichtbar
pub(super) fn bare(res: &Resources, model: &str) -> KindGpu {
    let id = res.mesh_ids.get(model).copied();
    let m = id.map(|i| &res.meshes[i as usize]);
    let clear = m.map_or(0, |m| crate::frame::see(m.clear));
    let own = m.map_or_else(Default::default, |m| res.owned(m.material_names.iter()));
    KindGpu {
        mesh: id.unwrap_or(u32::MAX),
        flags: if m.is_some_and(|m| m.cut) { crate::view::I_CUT } else { 0 } | clear | crate::own::flags(own),
        lod_bias: 1.0,
        far: 0.0,
        limit: 1.0,
        amount: -1.0,
        reach: own.reach,
        paint: 0,
    }
}
/// Laub verzeiht grobe Stufen, und es ist überall
pub(super) fn lod_bias(res: &Resources, id: Option<u32>, f: &Field) -> f32 {
    if f.looks.wind && id.is_some_and(|i| res.meshes[i as usize].info.cards) { 0.45 } else { 1.0 }
}
pub(super) fn snow(f: &Field, v: &View) -> f32 {
    if f.looks.snow < 0.0 { v.snow_cover } else { f.looks.snow }
}
